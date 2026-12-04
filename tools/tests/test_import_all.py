import argparse
import json
import sqlite3
import subprocess
import tempfile
import unittest
from contextlib import closing
from pathlib import Path
from unittest.mock import patch

from tools import import_all


class ImportPipelineTests(unittest.TestCase):
    def test_anvisa_dcb_alias_keeps_source_mapping_and_language(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            database = root / "test.sqlite"
            with closing(sqlite3.connect(database)) as connection:
                connection.executescript("""
                    CREATE TABLE compounds (id TEXT PRIMARY KEY);
                    INSERT INTO compounds VALUES ('FIXTURE-COMPOUND');
                    CREATE TABLE source_snapshots (
                        id INTEGER PRIMARY KEY, source_name TEXT, source_version TEXT,
                        source_license TEXT, source_url TEXT,
                        UNIQUE(source_name, source_version)
                    );
                    CREATE TABLE import_runs (
                        id INTEGER PRIMARY KEY, snapshot_id INTEGER, status TEXT,
                        software_version TEXT, transform_version TEXT,
                        records_seen INTEGER, records_imported INTEGER
                    );
                    CREATE TABLE raw_source_records (
                        id INTEGER PRIMARY KEY, import_run_id INTEGER,
                        source_record_id TEXT, raw_payload TEXT, payload_sha256 TEXT,
                        UNIQUE(import_run_id, source_record_id)
                    );
                    CREATE TABLE compound_synonyms (
                        id INTEGER PRIMARY KEY, compound_id TEXT, synonym TEXT,
                        source TEXT, language TEXT,
                        UNIQUE(compound_id, synonym, source)
                    );
                """)
                connection.commit()
            mapping = root / "test-mapping.json"
            mapping.write_text(json.dumps({
                "source": "Synthetic DCB test fixture", "version": "test",
                "license_assessment": "Synthetic test data", "source_url": "https://example.invalid",
                "aliases": [{"compound_id": "FIXTURE-COMPOUND", "dcb_id": "fixture-1",
                             "name": "nome de teste", "language": "pt-BR"}],
            }), encoding="utf-8")
            import_all.import_anvisa_dcb_aliases(database, mapping)
            with closing(sqlite3.connect(database)) as connection:
                alias = connection.execute(
                    "SELECT compound_id,synonym,source,language FROM compound_synonyms"
                ).fetchone()
                record = connection.execute(
                    "SELECT source_record_id,raw_payload,payload_sha256 FROM raw_source_records"
                ).fetchone()
                self.assertEqual(alias, ("FIXTURE-COMPOUND", "nome de teste", "Anvisa DCB fixture-1", "pt-BR"))
                self.assertEqual(record[0], "DCB:fixture-1")
                self.assertEqual(json.loads(record[1])["name"], "nome de teste")
                self.assertEqual(import_all.hashlib.sha256(record[1].encode()).hexdigest(), record[2])

    def test_failure_mid_import_preserves_published_database(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            database = root / "openpharma.sqlite"
            with closing(sqlite3.connect(database)) as connection:
                connection.execute("PRAGMA journal_mode=DELETE")
                connection.execute("CREATE TABLE sentinel (value TEXT)")
                connection.execute("INSERT INTO sentinel VALUES ('published')")
                connection.commit()
            files = [root / name for name in ("chembl.json", "bindingdb.tsv", "evidence.json")]
            for path in files:
                path.write_text("fixture", encoding="utf-8")
            args = argparse.Namespace(
                skip_iuphar=True, iuphar_snapshot=None, chembl_snapshot=files[0],
                bindingdb_snapshot=files[1], evidence=files[2], database=database,
                manifest=root / "manifest.json", quality_report=root / "quality.md",
                reconciliation_report=root / "reconciliation.md", refresh=False,
                refresh_evidence=False,
            )

            calls = 0

            def fake_run(command, *, cwd=import_all.ROOT):
                nonlocal calls
                calls += 1
                if any("import-chembl" in part for part in command):
                    with closing(sqlite3.connect(str(database) + ".staging")) as connection:
                        connection.execute("CREATE TABLE staged (value TEXT)")
                        connection.commit()
                elif any("import_bindingdb.py" in part for part in command):
                    raise subprocess.CalledProcessError(2, command)

            with patch.object(import_all, "run", side_effect=fake_run):
                with self.assertRaises(subprocess.CalledProcessError):
                    import_all.build(args)

            with closing(sqlite3.connect(database)) as connection:
                self.assertEqual(connection.execute("SELECT value FROM sentinel").fetchone()[0], "published")
            self.assertFalse(Path(str(database) + ".staging").exists())
            self.assertFalse(args.manifest.exists())


if __name__ == "__main__":
    unittest.main()

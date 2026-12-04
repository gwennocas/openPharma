#!/usr/bin/env python3
"""Build a reproducible local database from the pinned source snapshots."""

from __future__ import annotations

import argparse
import csv
from contextlib import closing
import hashlib
import json
import os
import shutil
import sqlite3
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHEMBL = ROOT / "data/cache/chembl/37/openpharma_subset.json"
BINDINGDB = ROOT / "data/cache/bindingdb/202612/BindingDB_BindingDB_Articles.tsv"
EVIDENCE = ROOT / "data/cache/reconciliation/chembl37/evidence.json"
DEFAULT_DB = ROOT / "data/openpharma.sqlite"
DEFAULT_MANIFEST = ROOT / "data-manifest.json"
DEFAULT_QUALITY = ROOT / "docs/quality-report.md"
ANVISA_DCB_ALIASES = ROOT / "resources/anvisa-dcb-quetiapine.json"
RCSB_SNAPSHOT = ROOT / "resources/rcsb-pdb-structures.json"
RCSB_BINDING_SITES = ROOT / "resources/rcsb-binding-sites/6CM4-8NU.json"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def run(command: list[str], *, cwd: Path = ROOT) -> None:
    print("+", subprocess.list2cmdline(command))
    subprocess.run(command, cwd=cwd, check=True)


def canonical_database_hash(path: Path) -> str:
    """Hash table content while excluding import wall-clock timestamps."""
    excluded = {"started_at", "completed_at", "created_at"}
    digest = hashlib.sha256()
    with closing(sqlite3.connect(path)) as connection:
        tables = [row[0] for row in connection.execute(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' "
            "AND name NOT LIKE 'search_fts%' ORDER BY name"
        )]
        for table in tables:
            columns = [row[1] for row in connection.execute(f'PRAGMA table_info("{table}")')
                       if row[1] not in excluded]
            quoted = ",".join('"' + name.replace('"', '""') + '"' for name in columns)
            ordering = ",".join('"' + name.replace('"', '""') + '"' for name in columns)
            rows = connection.execute(f'SELECT {quoted} FROM "{table}" ORDER BY {ordering}').fetchall()
            digest.update(json.dumps([table, columns, rows], ensure_ascii=False, default=str,
                                     separators=(",", ":")).encode("utf-8"))
    return digest.hexdigest()


def database_counts(path: Path) -> dict[str, int]:
    with closing(sqlite3.connect(path)) as connection:
        names = ("compounds", "targets", "observations", "raw_source_records", "compound_relationships", "target_structures", "binding_site_calculations")
        return {name: connection.execute(f"SELECT COUNT(*) FROM {name}").fetchone()[0] for name in names}


def source_counts(path: Path) -> dict[str, dict[str, int]]:
    with closing(sqlite3.connect(path)) as connection:
        rows = connection.execute("""
            SELECT ss.source_name, COUNT(DISTINCT rs.id), COUNT(DISTINCT o.id)
            FROM source_snapshots ss LEFT JOIN import_runs ir ON ir.snapshot_id=ss.id
            LEFT JOIN raw_source_records rs ON rs.import_run_id=ir.id
            LEFT JOIN observations o ON o.source_record_id=rs.id
            GROUP BY ss.source_name ORDER BY ss.source_name
        """).fetchall()
    return {name: {"source_records": records, "observations": observations}
            for name, records, observations in rows}


def import_anvisa_dcb_aliases(database: Path, mapping_path: Path = ANVISA_DCB_ALIASES) -> None:
    """Import the reviewed DCB search alias with source and mapping provenance."""
    mapping = json.loads(mapping_path.read_text(encoding="utf-8"))
    source_name = mapping["source"]
    version = mapping["version"]
    with closing(sqlite3.connect(database)) as connection:
        connection.execute("PRAGMA foreign_keys=ON")
        connection.execute("BEGIN IMMEDIATE")
        connection.execute("""
            INSERT INTO source_snapshots (source_name,source_version,source_license,source_url)
            VALUES (?,?,?,?) ON CONFLICT(source_name,source_version) DO NOTHING
        """, (source_name, version, mapping["license_assessment"], mapping["source_url"]))
        snapshot_id = connection.execute(
            "SELECT id FROM source_snapshots WHERE source_name=? AND source_version=?", (source_name, version)
        ).fetchone()[0]
        connection.execute("""
            INSERT INTO import_runs (snapshot_id,status,software_version,transform_version,records_seen,records_imported)
            VALUES (?, 'completed', 'openpharma', 'curated-dcb-alias-v1', ?, ?)
        """, (snapshot_id, len(mapping["aliases"]), len(mapping["aliases"])))
        run_id = connection.execute("SELECT last_insert_rowid()").fetchone()[0]
        for alias in mapping["aliases"]:
            compound_id = alias["compound_id"]
            if connection.execute("SELECT 1 FROM compounds WHERE id=?", (compound_id,)).fetchone() is None:
                raise ValueError(f"DCB mapping references missing compound {compound_id}")
            source_record_id = f"DCB:{alias['dcb_id']}"
            payload = json.dumps(alias, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
            connection.execute("""
                INSERT INTO raw_source_records (import_run_id,source_record_id,raw_payload,payload_sha256)
                VALUES (?,?,?,?)
            """, (run_id, source_record_id, payload, hashlib.sha256(payload.encode("utf-8")).hexdigest()))
            connection.execute("""
                INSERT INTO compound_synonyms (compound_id,synonym,source,language)
                VALUES (?,?,?,?) ON CONFLICT(compound_id,synonym,source) DO NOTHING
            """, (compound_id, alias["name"], f"Anvisa DCB {alias['dcb_id']}", alias["language"]))
        connection.commit()


def snapshot_date(path: Path, key: str) -> str | None:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError):
        return None
    value = data.get(key)
    if isinstance(value, str):
        return value[:10]
    return None


def quality_report(database: Path, rejection_files: list[Path], skipped_iuphar: bool) -> str:
    with closing(sqlite3.connect(database)) as connection:
        by_source_metric = connection.execute("""
            SELECT ss.source_name, o.metric, o.target_id, COUNT(*)
            FROM observations o JOIN raw_source_records rs ON rs.id=o.source_record_id
            JOIN import_runs ir ON ir.id=rs.import_run_id JOIN source_snapshots ss ON ss.id=ir.snapshot_id
            GROUP BY ss.source_name,o.metric,o.target_id ORDER BY ss.source_name,o.metric,o.target_id
        """).fetchall()
        missing = connection.execute("""
            SELECT ss.source_name, COUNT(*),
              SUM(o.original_value IS NULL AND o.original_lower_bound IS NULL),
              SUM(o.original_unit IS NULL), SUM(o.assay_type IS NULL),
              SUM(o.species IS NULL), SUM(o.conditions IS NULL), SUM(o.reference_id IS NULL)
            FROM observations o JOIN raw_source_records rs ON rs.id=o.source_record_id
            JOIN import_runs ir ON ir.id=rs.import_run_id JOIN source_snapshots ss ON ss.id=ir.snapshot_id
            GROUP BY ss.source_name ORDER BY ss.source_name
        """).fetchall()
        doubtful = connection.execute("""
            SELECT ss.source_name, COUNT(*) FROM observations o
            JOIN raw_source_records rs ON rs.id=o.source_record_id JOIN import_runs ir ON ir.id=rs.import_run_id
            JOIN source_snapshots ss ON ss.id=ir.snapshot_id
            WHERE o.potential_duplicate=1 OR o.data_validity_comment IS NOT NULL
            GROUP BY ss.source_name ORDER BY ss.source_name
        """).fetchall()
        duplicate_links = connection.execute("""
            SELECT ob.compound_id,ob.target_id,ref.doi,ref.pmid,ob.id,oc.id
            FROM observation_relations rel JOIN observations ob ON ob.id=rel.subject_observation_id
            JOIN observations oc ON oc.id=rel.object_observation_id
            LEFT JOIN literature_references ref ON ref.id=ob.reference_id
            WHERE rel.relation_type='possible_same_measurement' ORDER BY ob.id,oc.id
        """).fetchall()

    lines = ["# Import quality report", "", "Generated from the completed staged database.", "",
             "## Observations by source, metric, and target", "",
             "| Source | Metric | Target ID | Observations |", "|---|---|---|---:|"]
    lines.extend(f"| {source} | {metric} | {target} | {count} |" for source, metric, target, count in by_source_metric)
    lines += ["", "## Missing observation fields by source", "",
              "| Source | Total | Value | Unit | Assay | Species | Conditions | Reference |",
              "|---|---:|---:|---:|---:|---:|---:|---:|"]
    lines.extend("| " + " | ".join(map(str, row)) + " |" for row in missing)
    lines += ["", "## Rejected records", ""]
    rejected_total = 0
    for path in rejection_files:
        if not path.exists():
            continue
        if path.suffix.lower() == ".csv":
            with path.open(encoding="utf-8-sig", newline="") as source:
                rows = list(csv.DictReader(source))
        else:
            rows = json.loads(path.read_text(encoding="utf-8"))
        rejected_total += len(rows)
        lines.append(f"- `{path.name}`: {len(rows)} rejected record(s).")
        for row in rows[:50]:
            lines.append(f"  - {str(row)[:500]}")
        if len(rows) > 50:
            lines.append(f"  - … {len(rows) - 50} additional record(s) in the rejection file.")
    if rejected_total == 0:
        lines.append("- None.")
    lines += ["", "## Doubtful observations", "", "| Source | Count |", "|---|---:|"]
    lines.extend(f"| {source} | {count} |" for source, count in doubtful)
    lines += ["", "## Possible cross-source duplicates", ""]
    if duplicate_links:
        lines += ["| Compound | Target | DOI | PMID | Observation IDs |", "|---|---|---|---|---|"]
        lines.extend(f"| {compound} | {target} | {doi or '—'} | {pmid or '—'} | {left}, {right} |"
                     for compound, target, doi, pmid, left, right in duplicate_links)
    else:
        lines.append("None identified by the implemented DOI/PMID and entity matching rules.")
    if skipped_iuphar:
        lines += ["", "## Source omission", "", "IUPHAR/BPS was explicitly omitted. No authenticated, version-consistent snapshot was supplied."]
    lines.append("")
    return "\n".join(lines)


def build(args: argparse.Namespace) -> dict:
    if not args.skip_iuphar and (not args.iuphar_snapshot or not args.iuphar_snapshot.is_file()):
        raise FileNotFoundError("Provide --iuphar-snapshot from an authenticated, version-consistent capture, or explicitly pass --skip-iuphar")

    run([sys.executable, str(ROOT / "tools/fetch_chembl_snapshot.py"), "--snapshot", str(args.chembl_snapshot),
         *( ["--refresh"] if args.refresh else [])])
    # The BindingDB wrapper validates, downloads and extracts the pinned release before importing.
    stage = args.database.with_name(args.database.name + ".staging")
    stage.parent.mkdir(parents=True, exist_ok=True)
    for suffix in ("", "-wal", "-shm"):
        Path(str(stage) + suffix).unlink(missing_ok=True)
    rejection_dir = args.database.parent / (args.database.name + ".rejections")
    rejection_dir.mkdir(parents=True, exist_ok=True)
    chembl_rejections = rejection_dir / "chembl.csv"
    bindingdb_rejections = rejection_dir / "bindingdb.json"
    iuphar_rejections = rejection_dir / "iuphar.json"
    reconciliation_rejections = rejection_dir / "reconciliation.json"
    evidence_report = args.database.parent / (args.database.name + ".reconciliation-report.md")
    try:
        run(["cargo", "run", "--manifest-path", str(ROOT / "crates/openpharma-core/Cargo.toml"),
             "--bin", "import-chembl", "--", "--snapshot", str(args.chembl_snapshot), "--database", str(stage),
             "--rejections", str(chembl_rejections)])
        run([sys.executable, str(ROOT / "tools/import_bindingdb.py"), "--database", str(stage),
             "--snapshot", str(args.bindingdb_snapshot), "--rejections", str(bindingdb_rejections),
             *( ["--refresh-snapshot"] if args.refresh else [])])
        if not args.skip_iuphar:
            run(["cargo", "run", "--manifest-path", str(ROOT / "crates/openpharma-core/Cargo.toml"),
                 "--bin", "import-iuphar", "--", "--snapshot", str(args.iuphar_snapshot), "--database", str(stage),
                 "--rejections", str(iuphar_rejections)])
        run([sys.executable, str(ROOT / "tools/reconcile_compounds.py"), "--database", str(stage),
             "--evidence", str(args.evidence), "--report", str(evidence_report),
             "--rejections", str(reconciliation_rejections),
             *( ["--refresh-evidence"] if args.refresh_evidence else [])])
        if args.anvisa_dcb_mapping:
            import_anvisa_dcb_aliases(stage, args.anvisa_dcb_mapping)
        if args.rcsb_snapshot:
            run([sys.executable, str(ROOT / "tools/import_rcsb_snapshot.py"), "--database", str(stage),
                 "--snapshot", str(args.rcsb_snapshot)])
        if args.binding_sites_snapshot:
            run([sys.executable, str(ROOT / "tools/import_binding_sites.py"), "--database", str(stage),
                 "--snapshot", str(args.binding_sites_snapshot)])
        with closing(sqlite3.connect(stage)) as connection:
            if connection.execute("PRAGMA foreign_key_check").fetchall():
                raise RuntimeError("Foreign key check failed; staged database was not published locally")
        input_specs = [
            ("ChEMBL", "37", args.chembl_snapshot, "CC BY-SA 3.0", snapshot_date(args.chembl_snapshot, "release_date")),
            ("BindingDB", "202612", args.bindingdb_snapshot, "CC BY 4.0", "2026-12"),
            ("ChEMBL/ChEBI/PubMed reconciliation", "pinned-evidence", args.evidence, "see source reviews", snapshot_date(args.evidence, "captured_at")),
        ]
        if args.anvisa_dcb_mapping:
            input_specs.append(("Anvisa DCB mapping", "2026-10 / IN 473/2026", args.anvisa_dcb_mapping,
                                "see docs/sources/anvisa-dcb.md", "2026-10"))
        if args.rcsb_snapshot:
            input_specs.append(("RCSB PDB", snapshot_date(args.rcsb_snapshot, "captured_at"), args.rcsb_snapshot,
                                "CC0-1.0", snapshot_date(args.rcsb_snapshot, "captured_at")))
        if args.binding_sites_snapshot:
            input_specs.append(("RCSB PDB derived binding-site calculation", "rcsb-coordinates/4.0A-v1",
                                args.binding_sites_snapshot, "CC0-1.0 derived from CC0 coordinates",
                                snapshot_date(args.binding_sites_snapshot, "calculated_at_utc")))
        sources = [{"name": name, "version": version, "sha256": sha256(path), "bytes": path.stat().st_size,
                    "license": license_name, "snapshot_date": date} for name, version, path, license_name, date in input_specs]
        if not args.skip_iuphar:
            sources.insert(2, {"name": "IUPHAR/BPS Guide to PHARMACOLOGY", "version": "snapshot-declared",
                               "sha256": sha256(args.iuphar_snapshot), "bytes": args.iuphar_snapshot.stat().st_size,
                               "license": "ODbL-1.0; CC BY-SA 4.0",
                               "snapshot_date": snapshot_date(args.iuphar_snapshot, "captured_at")})
        manifest = {"format_version": 1, "sources": sources,
                    "omitted_sources": ([{"name": "IUPHAR/BPS Guide to PHARMACOLOGY", "reason": "explicit --skip-iuphar; authenticated snapshot unavailable"}] if args.skip_iuphar else []),
                    "database_content_sha256": canonical_database_hash(stage), "counts": database_counts(stage),
                    "source_counts": source_counts(stage)}
        report = quality_report(stage, [chembl_rejections, bindingdb_rejections, iuphar_rejections, reconciliation_rejections], args.skip_iuphar)
        args.manifest.parent.mkdir(parents=True, exist_ok=True)
        args.quality_report.parent.mkdir(parents=True, exist_ok=True)
        args.database.parent.mkdir(parents=True, exist_ok=True)
        os.replace(stage, args.database)
        args.manifest.write_text(json.dumps(manifest, indent=2, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
        args.quality_report.write_text(report, encoding="utf-8")
        if evidence_report.exists():
            args.reconciliation_report.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(evidence_report, args.reconciliation_report)
        return manifest
    except Exception:
        for suffix in ("", "-wal", "-shm"):
            Path(str(stage) + suffix).unlink(missing_ok=True)
        raise


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, default=DEFAULT_DB)
    parser.add_argument("--manifest", type=Path, default=DEFAULT_MANIFEST)
    parser.add_argument("--quality-report", type=Path, default=DEFAULT_QUALITY)
    parser.add_argument("--reconciliation-report", type=Path, default=ROOT / "docs/reconciliation-report.md")
    parser.add_argument("--chembl-snapshot", type=Path, default=CHEMBL)
    parser.add_argument("--bindingdb-snapshot", type=Path, default=BINDINGDB)
    parser.add_argument("--iuphar-snapshot", type=Path)
    parser.add_argument("--evidence", type=Path, default=EVIDENCE)
    parser.add_argument("--anvisa-dcb-mapping", type=Path,
                        default=ANVISA_DCB_ALIASES if ANVISA_DCB_ALIASES.is_file() else None)
    parser.add_argument("--rcsb-snapshot", type=Path, default=RCSB_SNAPSHOT if RCSB_SNAPSHOT.exists() else None,
                        help="reproducible captured RCSB experimental-structure metadata")
    parser.add_argument("--binding-sites-snapshot", type=Path,
                        default=RCSB_BINDING_SITES if RCSB_BINDING_SITES.exists() else None,
                        help="application-calculated contact residues derived from pinned RCSB coordinates")
    parser.add_argument("--skip-iuphar", action="store_true", help="explicitly build without the unavailable authenticated IUPHAR snapshot")
    parser.add_argument("--refresh", action="store_true", help="refresh ChEMBL and BindingDB snapshots")
    parser.add_argument("--refresh-evidence", action="store_true")
    args = parser.parse_args()
    manifest = build(args)
    print(json.dumps({"database": str(args.database), "manifest_sha256": sha256(args.manifest),
                      "database_content_sha256": manifest["database_content_sha256"], "counts": manifest["counts"]}, indent=2))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, json.JSONDecodeError, sqlite3.Error, subprocess.CalledProcessError, RuntimeError) as error:
        print(f"Import failed: {error}", file=sys.stderr)
        raise SystemExit(getattr(error, "returncode", 1) or 1)

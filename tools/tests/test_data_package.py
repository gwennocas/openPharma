import hashlib
import unittest
import tempfile
from pathlib import Path

from tools.data_package import encode_package, redistribution_blockers, verify_package


class DataPackageFormatTests(unittest.TestCase):
    def test_writer_and_reader_roundtrip_the_shared_camel_case_header(self):
        manifest = {
            "dataset_version": "fixture-test-1",
            "schema_version": 11,
            "database_file_sha256": "fixture-sha256",
            "database_content_sha256": "fixture-content-sha256",
        }
        # This payload is deliberately isolated test data, not a scientific database.
        with tempfile.TemporaryDirectory() as directory:
            database = Path(directory) / "fixture.sqlite"
            database.write_bytes(b"isolated package-format fixture")
            manifest["database_file_sha256"] = hashlib.sha256(database.read_bytes()).hexdigest()
            package = Path(directory) / "fixture.opdata"
            package.write_bytes(encode_package(database, manifest))
            result = verify_package(package)
        self.assertEqual(result["data_version"], "fixture-test-1")
        self.assertEqual(result["database_bytes"], len(b"isolated package-format fixture"))


class RedistributionGateTests(unittest.TestCase):
    def test_allows_only_reviewed_source_statuses(self):
        manifest = {"sources": [
            {"name": "ChEMBL", "license": "CC BY-SA 3.0",
             "redistribution_status": "reviewed; CC BY-SA adaptation and attribution terms apply"},
            {"name": "RCSB PDB", "license": "CC0-1.0", "redistribution_status": "reviewed; CC0 metadata"},
        ]}
        self.assertEqual(redistribution_blockers(manifest), [])

    def test_blocks_unresolved_and_unrecognized_statuses(self):
        manifest = {"sources": [
            {"name": "IUPHAR", "license": "ODbL", "redistribution_status": "provider authorization pending"},
            {"name": "New source", "license": "CC0", "redistribution_status": "reviewed maybe"},
            {"name": "Europe PMC", "license": "No license returned",
             "redistribution_status": "record-level-rights-unverified"},
        ]}
        blockers = redistribution_blockers(manifest)
        self.assertEqual(len(blockers), 4)

    def test_blocks_openfda_record_exceptions(self):
        manifest = {"sources": [{
            "name": "openFDA drug labeling", "license": "CC0 subject to exceptions",
            "redistribution_status": "reviewed fact-only subset; check record exceptions",
        }]}
        blockers = redistribution_blockers(manifest)
        self.assertEqual(len(blockers), 2)
        self.assertTrue(any("record-level third-party exceptions" in item for item in blockers))


if __name__ == "__main__":
    unittest.main()

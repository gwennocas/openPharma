import unittest

from tools.fetch_rcsb_snapshot import parse_entry
from tools.import_rcsb_snapshot import validate_snapshot


class RcsbSnapshotTests(unittest.TestCase):
    def setUp(self):
        self.snapshot = {
            "source": "RCSB PDB", "license": "CC0-1.0", "captured_at": "2026-12-04T12:00:00+00:00",
            "targets": [{"target_id": "CHEMBL231", "uniprot_id": "P35367", "organism": "Homo sapiens"}],
            "entries": [{"pdb_id": "8X5X", "structure_type": "experimental", "experimental_method": "X-RAY DIFFRACTION",
                         "resolution_angstrom": 3.5, "release_year": 2024, "organisms": ["Homo sapiens"],
                         "uniprot_accessions": ["P35367"], "ligand_ids": ["LIG"]}],
            "target_structures": [{"target_id": "CHEMBL231", "uniprot_id": "P35367", "pdb_id": "8X5X"}],
        }

    def test_parses_experimental_metadata_and_preserves_structure_origin(self):
        entry = parse_entry({
            "rcsb_id": "8x5x", "rcsb_entry_info": {"experimental_method": "X-RAY DIFFRACTION", "resolution_combined": [3.5]},
            "exptl": [{"method": "X-RAY DIFFRACTION"}], "rcsb_accession_info": {"initial_release_date": "2024-01-01"},
            "struct": {"title": "Experimental receptor structure"},
            "polymer_entities": [{"rcsb_entity_source_organism": [{"ncbi_scientific_name": "Homo sapiens"}],
                "rcsb_polymer_entity_container_identifiers": {"reference_sequence_identifiers": [
                    {"database_name": "UniProt", "database_accession": "P35367"}]}}],
            "nonpolymer_entities": [{"rcsb_nonpolymer_entity_container_identifiers": {"nonpolymer_comp_id": "LIG"}}],
        })
        self.assertEqual(entry["pdb_id"], "8X5X")
        self.assertEqual(entry["structure_type"], "experimental")
        self.assertEqual(entry["experimental_method"], "X-RAY DIFFRACTION")
        self.assertEqual(entry["resolution_angstrom"], 3.5)
        self.assertEqual(entry["release_year"], 2024)
        self.assertEqual(entry["organisms"], ["Homo sapiens"])
        self.assertEqual(entry["ligand_ids"], ["LIG"])

    def test_accepts_exact_target_match_and_rejects_wrong_species(self):
        validate_snapshot(self.snapshot)
        self.snapshot["entries"][0]["organisms"] = ["Mus musculus"]
        with self.assertRaisesRegex(ValueError, "organism does not match"):
            validate_snapshot(self.snapshot)

    def test_rejects_computational_structure_as_experimental(self):
        self.snapshot["entries"][0]["structure_type"] = "computational"
        with self.assertRaisesRegex(ValueError, "only four-character experimental"):
            validate_snapshot(self.snapshot)


if __name__ == "__main__":
    unittest.main()

import unittest

from tools.calculate_pdb_contacts import parse_contacts


def atom(record, serial, name, residue, chain, seq, x, y, z, element):
    return f"{record:<6}{serial:>5} {name:<4} {residue:>3} {chain}{seq:>4}    {x:>8.3f}{y:>8.3f}{z:>8.3f}{1.0:>6.2f}{20.0:>6.2f}          {element:>2}  "


class PdbContactTests(unittest.TestCase):
    def test_reports_each_protein_residue_by_minimum_heavy_atom_distance(self):
        fixture = "\n".join([
            atom("HETATM", 1, "C1", "LIG", "L", 1, 0, 0, 0, "C"),
            atom("HETATM", 2, "H1", "LIG", "L", 1, 1, 0, 0, "H"),
            atom("ATOM", 3, "CA", "ASP", "A", 114, 2.69, 0, 0, "C"),
            atom("ATOM", 4, "N", "TRP", "A", 100, 4, 0, 0, "N"),
            atom("ATOM", 5, "CA", "ALA", "A", 200, 4.01, 0, 0, "C"),
            atom("ATOM", 6, "H", "H", "A", 201, 0.1, 0, 0, "H"),
            "END",
        ])
        self.assertEqual(parse_contacts(fixture, "LIG"), [
            {"chain": "A", "residue_name": "TRP", "residue_number": "100", "insertion_code": None, "minimum_distance_angstrom": 4.0},
            {"chain": "A", "residue_name": "ASP", "residue_number": "114", "insertion_code": None, "minimum_distance_angstrom": 2.69},
        ])

    def test_missing_ligand_is_an_error(self):
        with self.assertRaisesRegex(ValueError, "no heavy-atom coordinates"):
            parse_contacts("END", "LIG")

    def test_invalid_cutoff_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "cutoff must be finite"):
            parse_contacts("", "LIG", float("nan"))


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""Calculate protein residues within a documented heavy-atom cutoff of a PDB ligand."""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import sqlite3
import urllib.request
from datetime import datetime, timezone
from collections import defaultdict
from pathlib import Path

PDB_ID = re.compile(r"^[0-9A-Z]{4}$")
COMPONENT_ID = re.compile(r"^[A-Z0-9]{1,3}$")
CUTOFF_ANGSTROM = 4.0


def parse_contacts(pdb_text: str, ligand_id: str, cutoff: float = CUTOFF_ANGSTROM) -> list[dict]:
    """Return protein residues with any heavy atom at <= cutoff from any ligand atom."""
    if not COMPONENT_ID.fullmatch(ligand_id):
        raise ValueError("ligand component ID must be 1–3 uppercase letters or digits")
    if not math.isfinite(cutoff) or not 0 < cutoff <= 10:
        raise ValueError("cutoff must be finite and between 0 and 10 angstroms")
    ligands: list[tuple[float, float, float]] = []
    proteins: dict[tuple[str, str, str, str], list[tuple[float, float, float]]] = defaultdict(list)
    for line in pdb_text.splitlines():
        if line[:6].strip() not in {"ATOM", "HETATM"} or len(line) < 78:
            continue
        element = line[76:78].strip().upper()
        if element in {"H", "D"}:
            continue
        try:
            point = (float(line[30:38]), float(line[38:46]), float(line[46:54]))
        except ValueError:
            continue
        residue = line[17:20].strip().upper()
        chain = line[21].strip() or "_"
        sequence = line[22:26].strip()
        insertion = line[26].strip()
        if line.startswith("HETATM") and residue == ligand_id:
            ligands.append(point)
        elif line.startswith("ATOM"):
            proteins[(chain, sequence, insertion, residue)].append(point)
    if not ligands:
        raise ValueError(f"no heavy-atom coordinates found for ligand component {ligand_id}")
    cutoff_squared = cutoff * cutoff
    contacts = []
    for (chain, sequence, insertion, residue), atoms in proteins.items():
        minimum_squared = min(
            (ax - bx) ** 2 + (ay - by) ** 2 + (az - bz) ** 2
            for ax, ay, az in atoms for bx, by, bz in ligands
        )
        if minimum_squared <= cutoff_squared:
            contacts.append({
                "chain": chain,
                "residue_name": residue,
                "residue_number": sequence,
                "insertion_code": insertion or None,
                "minimum_distance_angstrom": round(math.sqrt(minimum_squared), 2),
            })
    return sorted(contacts, key=lambda item: (item["chain"], int(item["residue_number"]), item["insertion_code"] or "", item["residue_name"]))


def fetch_and_calculate(pdb_id: str, ligand_id: str, target_id: str, database: Path) -> dict:
    if not PDB_ID.fullmatch(pdb_id):
        raise ValueError("PDB ID must contain four uppercase letters/digits and start with a digit")
    request = urllib.request.Request(
        f"https://files.rcsb.org/download/{pdb_id}.pdb",
        headers={"User-Agent": "openPharma/0.1 (CC0 RCSB PDB coordinate processing)"},
    )
    with urllib.request.urlopen(request, timeout=45) as response:
        coordinates = response.read()
    structure = coordinates.decode("ascii", errors="replace")
    contacts = parse_contacts(structure, ligand_id)
    if not contacts:
        raise ValueError("no protein residues fall within the documented cutoff")
    component_request = urllib.request.Request(
        f"https://data.rcsb.org/rest/v1/core/chemcomp/{ligand_id}",
        headers={"User-Agent": "openPharma/0.1 (RCSB chemical component identifiers)"},
    )
    with urllib.request.urlopen(component_request, timeout=30) as response:
        component = json.loads(response.read())
    identifiers = component.get("rcsb_chem_comp_container_identifiers", {})
    external_identifiers = []
    if identifiers.get("drugbank_id"):
        external_identifiers.append({"namespace": "DrugBank", "identifier": identifiers["drugbank_id"]})
    if identifiers.get("pubchem_id"):
        external_identifiers.append({"namespace": "PubChem", "identifier": str(identifiers["pubchem_id"])})
    matched_compounds = set()
    with sqlite3.connect(database) as connection:
        for identifier in external_identifiers:
            rows = connection.execute(
                "SELECT compound_id FROM compound_identifiers WHERE lower(namespace)=lower(?) AND upper(identifier)=upper(?)",
                (identifier["namespace"], identifier["identifier"]),
            )
            matched_compounds.update(row[0] for row in rows)
    compound_mapping = next(iter(matched_compounds)) if len(matched_compounds) == 1 else None
    mapping_status = "matched_exact_identifier" if compound_mapping else "pending_identifier_reconciliation"
    return {
        "source": "RCSB PDB",
        "license": "CC0-1.0",
        "pdb_id": pdb_id,
        "target_id": target_id,
        "ligand_component_id": ligand_id,
        "ligand_name": component.get("chem_comp", {}).get("name"),
        "external_identifiers": external_identifiers,
        "calculation": "Minimum Euclidean distance between non-hydrogen ligand atoms and protein ATOM heavy atoms; residues at <= cutoff included.",
        "source_kind": "application_calculated",
        "cutoff_angstrom": CUTOFF_ANGSTROM,
        "coordinates_sha256": hashlib.sha256(coordinates).hexdigest(),
        "source_url": f"https://files.rcsb.org/download/{pdb_id}.pdb",
        "calculated_at_utc": datetime.now(timezone.utc).isoformat(),
        "contacts": contacts,
        "compound_mapping": compound_mapping,
        "mapping_status": mapping_status,
        "mapping_note": None if compound_mapping else "RCSB chemical component identifiers do not match a unique compound identifier currently stored in the local database.",
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pdb", required=True, help="RCSB PDB entry, for example 6CM4")
    parser.add_argument("--ligand", required=True, help="PDB chemical component ID, for example 8NU")
    parser.add_argument("--target", required=True, help="Local target ID matched to this PDB entry")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--database", type=Path, default=Path("data/openpharma.sqlite"))
    args = parser.parse_args()
    result = fetch_and_calculate(args.pdb.upper(), args.ligand.upper(), args.target, args.database)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"pdb_id": args.pdb.upper(), "ligand": args.ligand.upper(), "cutoff_angstrom": CUTOFF_ANGSTROM, "contact_residues": len(result["contacts"]), "output": str(args.output)}, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        raise SystemExit(f"PDB contact calculation failed: {error}")

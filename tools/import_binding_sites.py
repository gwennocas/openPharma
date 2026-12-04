#!/usr/bin/env python3
"""Import reproducible, application-calculated RCSB ligand-contact snapshots."""

from __future__ import annotations

import hashlib
import json
import re
import sqlite3
from datetime import datetime
from pathlib import Path

PDB_ID = re.compile(r"^[0-9A-Z]{4}$")
COMPONENT_ID = re.compile(r"^[A-Z0-9]{1,3}$")
SHA256 = re.compile(r"^[0-9a-f]{64}$")


def import_snapshot(database: Path, snapshot_path: Path) -> dict[str, int | str]:
    snapshot = json.loads(snapshot_path.read_text(encoding="utf-8"))
    if snapshot.get("source") != "RCSB PDB" or snapshot.get("license") != "CC0-1.0":
        raise ValueError("binding-site snapshot must cite the reviewed RCSB CC0 data")
    pdb_id, target_id, component_id = snapshot.get("pdb_id"), snapshot.get("target_id"), snapshot.get("ligand_component_id")
    if not isinstance(pdb_id, str) or not PDB_ID.fullmatch(pdb_id):
        raise ValueError("invalid PDB ID")
    if not isinstance(target_id, str) or not target_id:
        raise ValueError("target ID is required")
    if not isinstance(component_id, str) or not COMPONENT_ID.fullmatch(component_id):
        raise ValueError("invalid ligand component ID")
    if snapshot.get("source_kind") != "application_calculated":
        raise ValueError("contacts must remain labeled application-calculated")
    cutoff = snapshot.get("cutoff_angstrom")
    if not isinstance(cutoff, (int, float)) or not 0 < cutoff <= 10:
        raise ValueError("invalid contact cutoff")
    if not SHA256.fullmatch(snapshot.get("coordinates_sha256", "")):
        raise ValueError("coordinate SHA-256 is missing or invalid")
    if snapshot.get("source_url") != f"https://files.rcsb.org/download/{pdb_id}.pdb":
        raise ValueError("coordinate source URL does not match the PDB ID")
    datetime.fromisoformat(snapshot["calculated_at_utc"])
    contacts = snapshot.get("contacts")
    if not isinstance(contacts, list) or not contacts:
        raise ValueError("at least one contact residue is required")
    for item in contacts:
        if not isinstance(item, dict) or not item.get("chain") or not item.get("residue_name"):
            raise ValueError("contact residue is missing its chain or name")
        distance = item.get("minimum_distance_angstrom")
        if not isinstance(distance, (int, float)) or distance < 0 or distance > cutoff:
            raise ValueError("contact residue distance is outside the declared cutoff")

    connection = sqlite3.connect(database)
    try:
        connection.execute("PRAGMA foreign_keys=ON")
        if connection.execute("PRAGMA user_version").fetchone()[0] < 7:
            raise ValueError("database needs schema migration 7 before importing binding-site contacts")
        structure = connection.execute(
            "SELECT ligand_ids_json,structure_type FROM target_structures WHERE target_id=? AND pdb_id=?",
            (target_id, pdb_id),
        ).fetchone()
        if not structure or structure[1] != "experimental":
            raise ValueError("binding site must refer to a stored experimental target/PDB structure")
        if component_id not in json.loads(structure[0]):
            raise ValueError("ligand component ID is not listed in the stored PDB metadata")
        matched = set()
        external = snapshot.get("external_identifiers", [])
        for identifier in external:
            if not isinstance(identifier, dict) or not identifier.get("namespace") or not identifier.get("identifier"):
                raise ValueError("invalid external compound identifier")
            matched.update(row[0] for row in connection.execute(
                "SELECT compound_id FROM compound_identifiers WHERE lower(namespace)=lower(?) AND upper(identifier)=upper(?)",
                (identifier["namespace"], str(identifier["identifier"])),
            ))
        if len(matched) > 1:
            raise ValueError("PDB ligand identifiers resolve to multiple local compounds; leave mapping pending")
        compound_id = next(iter(matched), None)
        mapping_status = "matched_exact_identifier" if compound_id else "pending_identifier_reconciliation"
        mapping_note = None if compound_id else "RCSB identifiers do not resolve to one local compound; mapping remains pending."
        connection.execute("BEGIN IMMEDIATE")
        connection.execute("""
            INSERT INTO binding_site_calculations(target_id,pdb_id,ligand_component_id,ligand_name,cutoff_angstrom,
                calculation_method,coordinates_sha256,source_url,calculated_at_utc,contacts_json,mapping_status,
                compound_id,external_identifiers_json,mapping_note)
            VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)
            ON CONFLICT(target_id,pdb_id,ligand_component_id) DO UPDATE SET
                ligand_name=excluded.ligand_name,cutoff_angstrom=excluded.cutoff_angstrom,
                calculation_method=excluded.calculation_method,coordinates_sha256=excluded.coordinates_sha256,
                source_url=excluded.source_url,calculated_at_utc=excluded.calculated_at_utc,
                contacts_json=excluded.contacts_json,mapping_status=excluded.mapping_status,
                compound_id=excluded.compound_id,external_identifiers_json=excluded.external_identifiers_json,
                mapping_note=excluded.mapping_note
        """, (target_id, pdb_id, component_id, snapshot.get("ligand_name"), cutoff, snapshot.get("calculation"),
              snapshot["coordinates_sha256"], snapshot["source_url"], snapshot["calculated_at_utc"],
              json.dumps(contacts, separators=(",", ":")), mapping_status, compound_id,
              json.dumps(external, separators=(",", ":")), mapping_note))
        connection.commit()
        return {"pdb_id": pdb_id, "ligand_component_id": component_id, "contact_residues": len(contacts), "mapping_status": mapping_status}
    except Exception:
        connection.rollback()
        raise
    finally:
        connection.close()


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, required=True)
    parser.add_argument("--snapshot", type=Path, required=True)
    args = parser.parse_args()
    try:
        print(json.dumps(import_snapshot(args.database, args.snapshot), indent=2))
    except (OSError, ValueError, sqlite3.Error, KeyError) as error:
        raise SystemExit(f"Binding-site import failed: {error}")

#!/usr/bin/env python3
"""Import captured experimental PDB metadata, never coordinates or ligand assertions."""

from __future__ import annotations

import hashlib
import json
import re
import sqlite3
from datetime import datetime
from pathlib import Path

PDB_ID = re.compile(r"^[0-9][A-Z0-9]{3}$")
TRANSFORM_VERSION = "rcsb-metadata-v1"


def validate_snapshot(snapshot: dict) -> tuple[dict, dict, list]:
    if snapshot.get("source") != "RCSB PDB" or snapshot.get("license") != "CC0-1.0":
        raise ValueError("snapshot source or license is not the reviewed RCSB CC0 format")
    datetime.fromisoformat(snapshot["captured_at"].replace("Z", "+00:00"))
    targets = {item["target_id"]: item for item in snapshot.get("targets", [])}
    entries = {item["pdb_id"]: item for item in snapshot.get("entries", [])}
    links = snapshot.get("target_structures", [])
    for entry in entries.values():
        if not PDB_ID.fullmatch(entry.get("pdb_id", "")) or entry.get("structure_type") != "experimental":
            raise ValueError("only four-character experimental PDB entries are accepted")
        resolution = entry.get("resolution_angstrom")
        if resolution is not None and (not isinstance(resolution, (int, float)) or resolution <= 0):
            raise ValueError("invalid structure resolution")
    if any(link.get("target_id") not in targets or link.get("pdb_id") not in entries for link in links):
        raise ValueError("target structure link points outside the captured snapshot")
    if any(link.get("uniprot_id") not in entries[link["pdb_id"]].get("uniprot_accessions", []) for link in links):
        raise ValueError("target structure link is not supported by a matching UniProt accession")
    if len({(link["target_id"], link["pdb_id"]) for link in links}) != len(links):
        raise ValueError("snapshot contains duplicate target/PDB links")
    for link in links:
        target = targets[link["target_id"]]
        entry = entries[link["pdb_id"]]
        if target.get("uniprot_id") != link["uniprot_id"]:
            raise ValueError("target structure link does not match the target's UniProt identifier")
        if target.get("organism") and target["organism"] not in entry.get("organisms", []):
            raise ValueError("target structure link organism does not match the target")
    return targets, entries, links


def import_snapshot(database: Path, snapshot_path: Path) -> dict[str, int]:
    snapshot = json.loads(snapshot_path.read_text(encoding="utf-8"))
    _, entries, links = validate_snapshot(snapshot)
    captured_at = snapshot["captured_at"]

    source_version = captured_at[:10]
    digest = hashlib.sha256(snapshot_path.read_bytes()).hexdigest()
    imported = skipped = 0
    connection = sqlite3.connect(database)
    try:
        connection.execute("PRAGMA foreign_keys=ON")
        if connection.execute("PRAGMA user_version").fetchone()[0] < 6:
            raise ValueError("database needs schema migration 6 before RCSB metadata import")
        for link in links:
            target = connection.execute("SELECT organism FROM targets WHERE id=?", (link["target_id"],)).fetchone()
            accession = connection.execute("""
                SELECT 1 FROM target_identifiers
                WHERE target_id=? AND namespace='UniProt' AND identifier=?
            """, (link["target_id"], link["uniprot_id"])).fetchone()
            if not target or not accession:
                raise ValueError("target structure link does not match a target's stored UniProt identifier")
            organisms = entries[link["pdb_id"]].get("organisms", [])
            if target[0] and target[0] not in organisms:
                raise ValueError("target structure link organism does not match the target")
        connection.execute("BEGIN IMMEDIATE")
        connection.execute("""
            INSERT INTO source_snapshots(source_name,source_version,released_at,source_license,source_url)
            VALUES('RCSB PDB',?1,?2,'CC0-1.0','https://www.rcsb.org/')
            ON CONFLICT(source_name,source_version) DO NOTHING
        """, (source_version, captured_at))
        snapshot_id = connection.execute("SELECT id FROM source_snapshots WHERE source_name='RCSB PDB' AND source_version=?", (source_version,)).fetchone()[0]
        prior = connection.execute("SELECT id FROM import_runs WHERE snapshot_id=? AND transform_version=? AND status='completed'", (snapshot_id, TRANSFORM_VERSION)).fetchone()
        if prior:
            connection.rollback()
            return {"structures_imported": 0, "structures_skipped": len(links)}
        run_id = connection.execute("""
            INSERT INTO import_runs(snapshot_id,status,software_version,transform_version,records_seen)
            VALUES(?,'running','0.1.0',?,?)
        """, (snapshot_id, TRANSFORM_VERSION, len(links))).lastrowid
        for link in links:
            target_id, pdb_id = link["target_id"], link["pdb_id"]
            entry = entries[pdb_id]
            if not connection.execute("SELECT 1 FROM targets WHERE id=?", (target_id,)).fetchone():
                skipped += 1
                continue
            raw_key = f"{target_id}:{pdb_id}"
            payload = json.dumps({"link": link, "entry": entry}, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
            raw_id = connection.execute("""
                INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload,payload_sha256)
                VALUES(?,?,?,?) RETURNING id
            """, (run_id, raw_key, payload, hashlib.sha256(payload.encode()).hexdigest())).fetchone()[0]
            connection.execute("""
                INSERT INTO target_structures(target_id,pdb_id,structure_type,experimental_method,resolution_angstrom,
                    release_year,organism,ligand_ids_json,title,source_record_id)
                VALUES(?,?,'experimental',?,?,?,?,?,?,?)
            """, (target_id, pdb_id, entry.get("experimental_method"), entry.get("resolution_angstrom"),
                  entry.get("release_year"), "; ".join(entry.get("organisms", [])) or None,
                  json.dumps(entry.get("ligand_ids", []), separators=(",", ":")), entry.get("title"), raw_id))
            imported += 1
        connection.execute("UPDATE import_runs SET status='completed',completed_at=CURRENT_TIMESTAMP,records_imported=? WHERE id=?", (imported, run_id))
        connection.commit()
        return {"structures_imported": imported, "structures_skipped": skipped}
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
    arguments = parser.parse_args()
    try:
        print(json.dumps(import_snapshot(arguments.database, arguments.snapshot), indent=2))
    except (OSError, ValueError, sqlite3.Error, KeyError) as error:
        raise SystemExit(f"RCSB import failed: {error}")

#!/usr/bin/env python3
"""Capture experimental RCSB entries for the exact UniProt targets in a local database."""

from __future__ import annotations

import argparse
import json
import sqlite3
import time
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

SEARCH_URL = "https://search.rcsb.org/rcsbsearch/v2/query"
GRAPHQL_URL = "https://data.rcsb.org/graphql"


def post_json(url: str, payload: dict) -> dict:
    request = urllib.request.Request(
        url,
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json", "User-Agent": "openPharma/0.1 (research software)"},
    )
    with urllib.request.urlopen(request, timeout=45) as response:
        raw = response.read()
    if not raw and url == SEARCH_URL:
        return {"result_set": []}
    if not raw:
        raise ValueError(f"RCSB returned an empty response from {url}")
    body = json.loads(raw)
    if body.get("errors"):
        raise ValueError(f"RCSB API error: {body['errors']}")
    return body


def target_accessions(database: Path) -> list[dict[str, str]]:
    with sqlite3.connect(database) as connection:
        rows = connection.execute("""
            SELECT t.id, ti.identifier, t.organism
            FROM targets t JOIN target_identifiers ti ON ti.target_id=t.id
            WHERE ti.namespace='UniProt'
            ORDER BY t.id, ti.identifier
        """).fetchall()
    return [{"target_id": target, "uniprot_id": accession, "organism": organism}
            for target, accession, organism in rows]


def search_entries(accession: str) -> list[str]:
    clauses = [
        ("rcsb_polymer_entity_container_identifiers.reference_sequence_identifiers.database_accession", accession),
        ("rcsb_polymer_entity_container_identifiers.reference_sequence_identifiers.database_name", "UniProt"),
    ]
    query = {"query": {"type": "group", "logical_operator": "and", "nodes": [
        {"type": "terminal", "service": "text", "parameters": {
            "attribute": attribute, "operator": "exact_match", "value": value}}
        for attribute, value in clauses
    ]}, "return_type": "entry", "request_options": {
        "results_content_type": ["experimental"], "paginate": {"start": 0, "rows": 1000},
    }}
    result = post_json(SEARCH_URL, query)
    return sorted({item["identifier"].upper() for item in result.get("result_set", [])})


ENTRIES_QUERY = """query ($ids: [String!]!) {
  entries(entry_ids: $ids) {
    rcsb_id
    rcsb_entry_info { experimental_method resolution_combined }
    exptl { method }
    rcsb_accession_info { initial_release_date }
    struct { title }
    polymer_entities {
      rcsb_entity_source_organism { ncbi_scientific_name }
      rcsb_polymer_entity_container_identifiers {
        reference_sequence_identifiers { database_name database_accession }
      }
    }
    nonpolymer_entities {
      rcsb_nonpolymer_entity_container_identifiers { nonpolymer_comp_id }
      nonpolymer_comp { chem_comp { id name } }
    }
  }
}"""


def parse_entry(data: dict) -> dict:
    pdb_id = data["rcsb_id"].upper()
    info = data.get("rcsb_entry_info") or {}
    methods = data.get("exptl") or []
    accession = data.get("rcsb_accession_info") or {}
    resolution_values = info.get("resolution_combined") or []
    ligands = set()
    for entity in data.get("nonpolymer_entities") or []:
        identifiers = entity.get("rcsb_nonpolymer_entity_container_identifiers") or {}
        ligand_id = identifiers.get("nonpolymer_comp_id")
        if ligand_id:
            ligands.add(ligand_id)
    return {
        "pdb_id": pdb_id,
        "structure_type": "experimental",
        "experimental_method": "; ".join(sorted({item["method"] for item in methods if item.get("method")})) or info.get("experimental_method"),
        "resolution_angstrom": min(resolution_values) if resolution_values else None,
        "release_year": int(accession["initial_release_date"][:4]) if accession.get("initial_release_date") else None,
        "organisms": sorted({organism for entity in data.get("polymer_entities") or []
                              for item in entity.get("rcsb_entity_source_organism") or []
                              if (organism := item.get("ncbi_scientific_name"))}),
        "uniprot_accessions": sorted({ref.get("database_accession")
            for entity in data.get("polymer_entities") or []
            for ref in ((entity.get("rcsb_polymer_entity_container_identifiers") or {}).get("reference_sequence_identifiers") or [])
            if ref.get("database_name") == "UniProt" and ref.get("database_accession")}),
        "ligand_ids": sorted(ligands),
        "title": (data.get("struct") or {}).get("title"),
    }


def capture(database: Path) -> dict:
    targets = target_accessions(database)
    searched: dict[str, list[str]] = {}
    for target in targets:
        accession = target["uniprot_id"]
        if accession not in searched:
            searched[accession] = search_entries(accession)
            time.sleep(0.04)
    pdb_ids = sorted({pdb_id for found in searched.values() for pdb_id in found})
    entries: dict[str, dict] = {}
    for start in range(0, len(pdb_ids), 50):
        batch = pdb_ids[start:start + 50]
        response = post_json(GRAPHQL_URL, {"query": ENTRIES_QUERY, "variables": {"ids": batch}})
        for record in response.get("data", {}).get("entries", []) or []:
            entry = parse_entry(record)
            entries[entry["pdb_id"]] = entry
    links = []
    for target in targets:
        accession = target["uniprot_id"]
        for pdb_id in searched[accession]:
            metadata = entries.get(pdb_id)
            if not metadata:
                continue
            if accession not in metadata["uniprot_accessions"]:
                continue
            if target["organism"] and target["organism"] not in metadata["organisms"]:
                continue
            links.append({"target_id": target["target_id"], "uniprot_id": accession, "pdb_id": pdb_id})
    return {"source": "RCSB PDB", "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            "api": {"search": SEARCH_URL, "metadata": GRAPHQL_URL},
            "license": "CC0-1.0", "targets": targets,
            "entries": [entries[key] for key in sorted(entries)],
            "target_structures": sorted(links, key=lambda item: (item["target_id"], item["pdb_id"]))}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, default=Path("data/openpharma.sqlite"))
    parser.add_argument("--output", type=Path, default=Path("resources/rcsb-pdb-structures.json"))
    args = parser.parse_args()
    snapshot = capture(args.database)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(snapshot, indent=2, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps({"snapshot": str(args.output), "targets": len(snapshot["targets"]),
                      "entries": len(snapshot["entries"]), "target_links": len(snapshot["target_structures"])}, indent=2))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, sqlite3.Error, KeyError) as error:
        raise SystemExit(f"RCSB snapshot failed: {error}")

#!/usr/bin/env python3
"""Capture the openPharma seed subset from the version-checked ChEMBL REST API."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode, urljoin
from urllib.request import Request, urlopen

API_ROOT = "https://www.ebi.ac.uk/chembl/api/data/"
RELEASE_FILES = "https://ftp.ebi.ac.uk/pub/databases/chembl/ChEMBLdb/releases/chembl_37/"
RELEASE = "ChEMBL_37"
OUTPUT = Path("data/cache/chembl/37/openpharma_subset.json")

COMPOUND_NAMES = [
    "QUETIAPINE", "MIRTAZAPINE", "ESCITALOPRAM", "VORTIOXETINE", "FLUOXETINE",
    "SERTRALINE", "PROMETHAZINE", "HYDROXYZINE", "PROPRANOLOL", "METOPROLOL",
]
TARGET_NAMES = [
    "Histamine H1 receptor",
    "5-hydroxytryptamine receptor 2A",
    "5-hydroxytryptamine receptor 2C",
    "Alpha-1A adrenergic receptor",
    "Alpha-1B adrenergic receptor",
    "Alpha-1D adrenergic receptor",
    "D(2) dopamine receptor",
    "Muscarinic acetylcholine receptor M1",
    "Sodium-dependent serotonin transporter",
    "Sodium-dependent noradrenaline transporter",
    "Sodium-dependent dopamine transporter",
    "Beta-1 adrenergic receptor",
    "Cytochrome P450 3A4",
    "Cytochrome P450 2D6",
]


def get_json(url: str) -> dict:
    request = Request(url, headers={"User-Agent": "openPharma/0.1 ChEMBL snapshot importer"})
    for attempt in range(4):
        try:
            with urlopen(request, timeout=60) as response:
                if response.status != 200:
                    raise RuntimeError(f"ChEMBL returned HTTP {response.status}: {url}")
                payload = json.loads(response.read())
                if not isinstance(payload, dict):
                    raise RuntimeError(f"Malformed ChEMBL JSON object from {url}")
                return payload
        except (HTTPError, URLError, TimeoutError, json.JSONDecodeError) as error:
            if attempt == 3:
                raise RuntimeError(f"Failed to fetch {url}: {error}") from error
            time.sleep(2**attempt)
    raise RuntimeError(f"Failed to fetch {url}")


def query(endpoint: str, params: dict[str, str], key: str) -> list[dict]:
    url = API_ROOT + endpoint + ".json?" + urlencode({**params, "limit": "1000"})
    records: list[dict] = []
    while url:
        page = get_json(url)
        rows = page.get(key)
        if not isinstance(rows, list) or any(not isinstance(record, dict) for record in rows):
            raise RuntimeError(f"Malformed ChEMBL response: expected {key} array from {url}")
        records.extend(rows)
        next_url = page.get("page_meta", {}).get("next")
        url = urljoin("https://www.ebi.ac.uk", next_url) if next_url else ""
        if url:
            time.sleep(0.2)
    return records


def ensure_source_files(folder: Path) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    for name in ("LICENSE", "REQUIRED.ATTRIBUTION", "README"):
        source_path = folder / name
        if not source_path.exists():
            request = Request(RELEASE_FILES + name, headers={"User-Agent": "openPharma/0.1 source attribution"})
            with urlopen(request, timeout=30) as response:
                source_path.write_bytes(response.read())


def capture(path: Path) -> dict:
    status = get_json(API_ROOT + "status.json")
    if status.get("chembl_db_version") != RELEASE:
        raise RuntimeError(
            f"Expected {RELEASE}, but ChEMBL API currently serves "
            f"{status.get('chembl_db_version')!r}. Use an archived {RELEASE} snapshot."
        )

    name_list = ",".join(COMPOUND_NAMES)
    molecules = query("molecule", {"pref_name__in": name_list}, "molecules")
    found_compounds = {row.get("pref_name", "").upper() for row in molecules}
    missing_compounds = sorted(set(COMPOUND_NAMES) - found_compounds)
    if missing_compounds:
        raise RuntimeError(f"ChEMBL 37 is missing requested compounds: {', '.join(missing_compounds)}")
    target_names = ",".join(TARGET_NAMES)
    targets = query(
        "target",
        {
            "pref_name__in": target_names,
            "organism__exact": "Homo sapiens",
            "target_type__exact": "SINGLE PROTEIN",
        },
        "targets",
    )
    found_targets = {row.get("pref_name") for row in targets}
    missing_targets = sorted(set(TARGET_NAMES) - found_targets)
    if missing_targets:
        raise RuntimeError(f"ChEMBL 37 is missing requested human targets: {', '.join(missing_targets)}")
    molecule_ids = sorted({row["molecule_chembl_id"] for row in molecules if row.get("molecule_chembl_id")})
    target_ids = sorted({row["target_chembl_id"] for row in targets if row.get("target_chembl_id")})
    if not molecule_ids or not target_ids:
        raise RuntimeError("ChEMBL returned no seed molecules or human single-protein targets")

    activities: list[dict] = []
    for target_id in target_ids:
        activities.extend(
            query(
                "activity",
                {
                    "molecule_chembl_id__in": ",".join(molecule_ids),
                    "target_chembl_id__exact": target_id,
                },
                "activities",
            )
        )
        time.sleep(0.2)

    assay_ids = sorted({row["assay_chembl_id"] for row in activities if row.get("assay_chembl_id")})
    assays: list[dict] = []
    for offset in range(0, len(assay_ids), 50):
        assays.extend(
            query("assay", {"assay_chembl_id__in": ",".join(assay_ids[offset : offset + 50])}, "assays")
        )

    document_ids = sorted({row["document_chembl_id"] for row in activities if row.get("document_chembl_id")})
    documents: list[dict] = []
    for offset in range(0, len(document_ids), 50):
        documents.extend(
            query("document", {"document_chembl_id__in": ",".join(document_ids[offset : offset + 50])}, "documents")
        )

    synonyms = [
        {
            "molecule_chembl_id": molecule.get("molecule_chembl_id"),
            **synonym,
        }
        for molecule in molecules
        for synonym in molecule.get("molecule_synonyms", [])
        if isinstance(synonym, dict)
    ]
    # Retain fields needed for evidence/provenance; omit computed compound properties,
    # pChEMBL, and ligand-efficiency calculations from this licensed subset.
    molecule_fields = [
        "molecule_chembl_id", "pref_name", "molecule_type", "molecule_structures",
    ]
    molecules = [
        {
            **{field: molecule.get(field) for field in molecule_fields},
            "molecule_structures": {
                field: molecule.get("molecule_structures", {}).get(field)
                for field in ("standard_inchi_key", "canonical_smiles")
            } if isinstance(molecule.get("molecule_structures"), dict) else None,
            "molecule_synonyms": [
                {field: synonym.get(field) for field in ("molecule_synonym", "syn_type", "synonyms")}
                for synonym in molecule.get("molecule_synonyms", []) if isinstance(synonym, dict)
            ],
        }
        for molecule in molecules if isinstance(molecule, dict)
    ]
    targets = [
        {
            **{field: target.get(field) for field in ("target_chembl_id", "pref_name", "target_type", "organism")},
            "target_components": [
                {
                    "accession": component.get("accession"),
                    "target_component_synonyms": [
                        synonym for synonym in component.get("target_component_synonyms", [])
                        if synonym.get("syn_type") == "GENE_SYMBOL"
                    ],
                    "target_component_xrefs": [
                        xref for xref in component.get("target_component_xrefs", [])
                        if "iuphar" in str(xref.get("xref_src_db", "")).lower()
                        or "guide to pharmacology" in str(xref.get("xref_src_db", "")).lower()
                    ],
                }
                for component in target.get("target_components", []) if isinstance(component, dict)
            ],
        }
        for target in targets if isinstance(target, dict)
    ]
    activity_fields = [
        "activity_id", "molecule_chembl_id", "target_chembl_id", "assay_chembl_id",
        "document_chembl_id", "record_id", "type", "value", "units", "relation",
        "text_value", "upper_value", "assay_type", "assay_description", "target_organism",
        "assay_variant_accession", "assay_variant_mutation", "data_validity_comment",
        "potential_duplicate", "activity_comment", "standard_type", "standard_value",
        "standard_units", "standard_relation", "standard_upper_value", "standard_flag",
    ]
    activities = [
        {field: record.get(field) for field in activity_fields}
        for record in activities if isinstance(record, dict)
    ]
    assay_fields = [
        "assay_chembl_id", "assay_type", "assay_organism", "assay_tissue", "assay_cell_type",
        "assay_subcellular_fraction", "assay_description", "assay_strain", "bao_format",
        "bao_label", "assay_variant_accession", "assay_variant_mutation",
    ]
    assays = [{field: record.get(field) for field in assay_fields} for record in assays if isinstance(record, dict)]
    document_fields = ["document_chembl_id", "doi", "pubmed_id", "title", "year", "journal"]
    documents = [{field: record.get(field) for field in document_fields} for record in documents if isinstance(record, dict)]
    synonyms = [
        {
            "molecule_chembl_id": molecule.get("molecule_chembl_id"),
            **{field: synonym.get(field) for field in ("molecule_synonym", "syn_type", "synonyms")},
        }
        for molecule in molecules
        for synonym in molecule.get("molecule_synonyms", [])
        if isinstance(synonym, dict)
    ]
    snapshot = {
        "release": "37",
        "release_date": status.get("chembl_release_date"),
        "captured_at_utc": datetime.now(timezone.utc).isoformat(),
        "source_api": API_ROOT,
        "api_status": status,
        "molecules": molecules,
        "molecule_synonyms": synonyms,
        "targets": targets,
        "activities": activities,
        "assays": assays,
        "documents": documents,
    }
    final_status = get_json(API_ROOT + "status.json")
    if final_status.get("chembl_db_version") != RELEASE or final_status.get("chembl_release_date") != status.get("chembl_release_date"):
        raise RuntimeError("ChEMBL API release changed while the subset snapshot was being captured")
    ensure_source_files(path.parent)
    temp_path = path.with_suffix(path.suffix + ".tmp")
    encoded = json.dumps(snapshot, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    temp_path.write_bytes(encoded)
    os.replace(temp_path, path)
    path.with_suffix(path.suffix + ".sha256").write_text(
        hashlib.sha256(encoded).hexdigest() + "  " + path.name + "\n", encoding="ascii"
    )
    return snapshot


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", type=Path, default=OUTPUT)
    parser.add_argument("--refresh", action="store_true", help="fetch a fresh subset snapshot")
    args = parser.parse_args()
    if args.snapshot.exists() and not args.refresh:
        ensure_source_files(args.snapshot.parent)
        data = json.loads(args.snapshot.read_text(encoding="utf-8"))
        if not isinstance(data, dict):
            raise SystemExit(f"Cached snapshot is not a JSON object: {args.snapshot}")
        if data.get("release") != "37":
            raise SystemExit(f"Cached snapshot is not ChEMBL 37: {args.snapshot}")
        checksum_path = args.snapshot.with_suffix(args.snapshot.suffix + ".sha256")
        expected = checksum_path.read_text(encoding="ascii").split()[0] if checksum_path.exists() else ""
        actual = hashlib.sha256(args.snapshot.read_bytes()).hexdigest()
        if not expected or expected != actual:
            raise SystemExit(f"Snapshot checksum is missing or mismatched: {args.snapshot}; refresh it")
        snapshot = data
        print(f"Using cached ChEMBL 37 snapshot: {args.snapshot}")
    else:
        snapshot = capture(args.snapshot)
        print(f"Captured ChEMBL 37 snapshot: {args.snapshot}")
    print(
        "Records: "
        f"{len(snapshot.get('molecules', []))} compounds, "
        f"{len(snapshot.get('targets', []))} targets, "
        f"{len(snapshot.get('activities', []))} activities, "
        f"{len(snapshot.get('assays', []))} assays, "
        f"{len(snapshot.get('documents', []))} documents"
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, RuntimeError, KeyError) as error:
        print(f"Snapshot failed: {error}", file=sys.stderr)
        sys.exit(1)

#!/usr/bin/env python3
"""Capture pinned ChEMBL/ChEBI evidence and run compound reconciliation."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHEMBL = "https://www.ebi.ac.uk/chembl/api/data/"
CHEBI = "https://www.ebi.ac.uk/chebi/backend/api/public/compound/"
CACHE = ROOT / "data/cache/reconciliation/chembl37"
EVIDENCE = CACHE / "evidence.json"


def get_json(url: str) -> dict:
    request = urllib.request.Request(url, headers={"Accept": "application/json", "User-Agent": "openPharma/0.1 (scientific data capture)"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.load(response)


def capture() -> dict:
    status = get_json(CHEMBL + "status.json")
    release = status.get("chembl_db_version")
    if release != "ChEMBL_37":
        raise ValueError(f"Expected ChEMBL_37, provider reports {release!r}; refusing to mix releases")

    ids = ["CHEMBL549", "CHEMBL399730", "CHEMBL1508", "CHEMBL716", "CHEMBL3188993", "CHEMBL809"]
    records = {chembl_id: get_json(CHEMBL + f"molecule/{chembl_id}.json") for chembl_id in ids}
    sertraline_key = records["CHEMBL809"]["molecule_structures"]["standard_inchi_key"]
    block = sertraline_key.split("-", 1)[0]
    query = urllib.parse.urlencode({"molecule_structures__standard_inchi_key__startswith": block, "limit": 100})
    variants = get_json(CHEMBL + f"molecule.json?{query}")
    for molecule in variants.get("molecules", []):
        records[molecule["molecule_chembl_id"]] = molecule

    salt = records["CHEMBL3188993"]
    parent_id = (salt.get("molecule_hierarchy") or {}).get("parent_chembl_id")
    if parent_id != "CHEMBL716":
        raise ValueError(f"Quetiapine salt parent changed unexpectedly: {parent_id!r}")
    if records["CHEMBL399730"].get("pref_name") != "(R)-CITALOPRAM":
        raise ValueError("ChEMBL response no longer identifies the pinned R-citalopram record as expected")

    captured_at = dt.date.today().isoformat()
    chebi_record = get_json(CHEBI + "CHEBI:188278/")
    if chebi_record.get("name") != "Norquetiapine" or chebi_record.get("chebi_accession") != "CHEBI:188278":
        raise ValueError("Unexpected ChEBI response for Norquetiapine")

    compounds = []
    for chembl_id, record in sorted(records.items()):
        structure = record.get("molecule_structures") or {}
        compounds.append({
            "source": "ChEMBL", "source_id": chembl_id, "local_id": chembl_id,
            "name": record.get("pref_name"), "inchi_key": structure.get("standard_inchi_key"),
            "synonyms": [s.get("molecule_synonym", "") for s in record.get("molecule_synonyms", []) if s.get("molecule_synonym")],
            "record": record,
        })
    chebi_key = (chebi_record.get("default_structure") or {}).get("standard_inchi_key")
    compounds.append({"source":"ChEBI","source_id":"CHEBI:188278","local_id":"CHEBI:188278","name":chebi_record["name"],"inchi_key":chebi_key,"record":chebi_record})

    def ref(source_id: str, pmid: str, doi: str | None = None) -> dict:
        item = {"source":"PubMed","source_record_id":source_id,"record":{"pmid":pmid,"doi":doi,"source_url":f"https://pubmed.ncbi.nlm.nih.gov/{pmid}/","captured_at":captured_at},"reference":{"pmid":pmid}}
        if doi: item["reference"]["doi"] = doi
        return item

    relationships = []
    for object_id in ["CHEMBL1508", "CHEMBL399730"]:
        relationships.append({**ref("PMID:15160261","15160261","10.1007/s00213-004-1865-z"),"subject_source":"ChEMBL","subject_id":"CHEMBL549","object_source":"ChEMBL","object_id":object_id,"relationship_type":"racemate","direction":"subject_to_object"})
    relationships.append({**ref("PMID:15160261","15160261","10.1007/s00213-004-1865-z"),"subject_source":"ChEMBL","subject_id":"CHEMBL1508","object_source":"ChEMBL","object_id":"CHEMBL399730","relationship_type":"enantiomer","direction":"symmetric"})
    relationships.append({"source":"ChEMBL","source_record_id":"CHEMBL3188993:parent_chembl_id","subject_source":"ChEMBL","subject_id":"CHEMBL3188993","object_source":"ChEMBL","object_id":"CHEMBL716","relationship_type":"salt","direction":"subject_to_object","record":{"molecule_chembl_id":"CHEMBL3188993","parent_chembl_id":parent_id,"source_url":CHEMBL+"molecule/CHEMBL3188993.json"}})
    relationships.append({**ref("PMID:23739636","23739636"),"subject_source":"ChEMBL","subject_id":"CHEMBL716","object_source":"ChEBI","object_id":"CHEBI:188278","relationship_type":"metabolite","direction":"subject_to_object"})
    return {"captured_at":captured_at,"source_versions":{"ChEMBL":"37","ChEBI":chebi_record.get("modified_on") or captured_at,"PubMed":captured_at},"compounds":compounds,"relationships":relationships}


def main() -> int:
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database",type=Path,default=ROOT/"data/openpharma.sqlite")
    parser.add_argument("--evidence",type=Path,default=EVIDENCE)
    parser.add_argument("--report",type=Path,default=ROOT/"docs/reconciliation-report.md")
    parser.add_argument("--rejections",type=Path,default=ROOT/"data/cache/reconciliation/chembl37/rejections.json")
    parser.add_argument("--refresh-evidence",action="store_true")
    args=parser.parse_args()
    if args.evidence==EVIDENCE and (args.refresh_evidence or not EVIDENCE.exists()):
        CACHE.mkdir(parents=True,exist_ok=True)
        payload=capture()
        EVIDENCE.write_text(json.dumps(payload,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
        (CACHE/"ATTRIBUTION.txt").write_text("ChEMBL 37 molecule records: CC BY-SA 3.0; cite ChEMBL and identify changes.\nChEBI record CHEBI:188278: CC BY 4.0; attribute EMBL-EBI/ChEBI and identify changes.\nPubMed: identifiers and links only; no abstract or article text is included.\n",encoding="utf-8")
    if not args.evidence.is_file(): raise FileNotFoundError(args.evidence)
    command=["cargo","run","--manifest-path",str(ROOT/"crates/openpharma-core/Cargo.toml"),"--bin","reconcile-compounds","--","--evidence",str(args.evidence),"--database",str(args.database),"--report",str(args.report),"--rejections",str(args.rejections)]
    subprocess.run(command,cwd=ROOT,check=True)
    return 0


if __name__=="__main__":
    try: raise SystemExit(main())
    except (OSError,ValueError,subprocess.CalledProcessError) as error:
        print(error,file=sys.stderr);raise SystemExit(getattr(error,"returncode",1) or 1)

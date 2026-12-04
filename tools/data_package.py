"""Create and verify local openPharma SQLite data packages (OPDATA1)."""
from __future__ import annotations
import argparse
import hashlib
import json
import sqlite3
import struct
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
from tools.import_all import canonical_database_hash, source_counts
MAGIC = b"OPDATA1\n"
CURRENT_SCHEMA_VERSION = 11


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def database_manifest(database: Path) -> dict[str, Any]:
    with sqlite3.connect(database) as connection:
        integrity = connection.execute("PRAGMA integrity_check").fetchone()[0]
        if integrity != "ok":
            raise ValueError(f"SQLite integrity check failed: {integrity}")
        violations = connection.execute("PRAGMA foreign_key_check").fetchall()
        if violations:
            raise ValueError(f"SQLite has {len(violations)} foreign-key violation(s)")
        schema_version = connection.execute("PRAGMA user_version").fetchone()[0]
        if schema_version != CURRENT_SCHEMA_VERSION:
            raise ValueError(f"database schema {schema_version} != supported schema {CURRENT_SCHEMA_VERSION}")
        tables = {row[0] for row in connection.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        count_tables = {
            "compounds": "compounds", "targets": "targets", "observations": "observations",
            "raw_source_records": "raw_source_records", "compound_relationships": "compound_relationships",
            "target_structures": "target_structures", "binding_site_calculations": "binding_site_calculations",
            "drug_interaction_observations": "drug_interaction_observations",
            "pharmacokinetic_observations": "pharmacokinetic_observations",
            "literature_references": "literature_references", "signaling_pathways": "signaling_pathways",
            "signaling_edges": "signaling_edges",
        }
        counts = {label: connection.execute(f'SELECT COUNT(*) FROM "{table}"').fetchone()[0]
                  for label, table in count_tables.items() if table in tables}
        rows = connection.execute("""
            SELECT ss.source_name, ss.source_version, ss.source_license, ss.source_url,
                   COUNT(DISTINCT rs.id), COUNT(DISTINCT o.id)
            FROM source_snapshots ss
            LEFT JOIN import_runs ir ON ir.snapshot_id=ss.id
            LEFT JOIN raw_source_records rs ON rs.import_run_id=ir.id
            LEFT JOIN observations o ON o.source_record_id=rs.id
            GROUP BY ss.id ORDER BY ss.source_name,ss.source_version
        """).fetchall()
        sources = [{"name": name, "version": version, "license": license_name, "url": url,
                    "source_records": record_count, "observations": observation_count}
                   for name, version, license_name, url, record_count, observation_count in rows]
        literature_rows = connection.execute("""
            SELECT source_name,source_version,source_url,license,COUNT(*)
            FROM literature_reference_metadata
            GROUP BY source_name,source_version,source_url,license ORDER BY source_name,source_version
        """).fetchall() if "literature_reference_metadata" in tables else []
        sources.extend({"name": name, "version": version or "record-level metadata cache",
                        "license": license_name or "No license returned for the cached citation metadata",
                        "url": url, "metadata_records": record_count,
                        "redistribution_status": "record-level-rights-unverified"}
                       for name, version, url, license_name, record_count in literature_rows)
    review_status = {
        "ChEMBL": "reviewed; CC BY-SA adaptation and attribution terms apply",
        "BindingDB": "reviewed; staff-curated CC BY rows only; retain row provenance",
        "ChEBI": "reviewed; CC BY 4.0 attribution and change notice",
        "RCSB PDB": "reviewed; CC0 metadata",
        "Reactome": "reviewed; CC0 data; no artwork included",
        "openFDA drug labeling": "reviewed fact-only subset; check record exceptions",
        "IUPHAR/BPS Guide to PHARMACOLOGY": "provider registration/redistribution authorization pending",
        "Anvisa DCB": "narrow mapping assessment only; no express per-file license",
        "PubMed": "identifiers/citation metadata only; no abstract or full text",
    }
    for source in sources:
        source["redistribution_status"] = source.get("redistribution_status") or review_status.get(
            source["name"], "source-specific redistribution review required")
    content_hash = canonical_database_hash(database)
    file_hash = sha256_file(database)
    existing = json.loads((ROOT / "data-manifest.json").read_text(encoding="utf-8")) if (ROOT / "data-manifest.json").exists() else {}
    previous_source_files = {(source.get("name"), str(source.get("version"))): source
                             for source in existing.get("sources", []) if isinstance(source, dict)}
    for source in sources:
        previous = previous_source_files.get((source["name"], source["version"]))
        if previous and previous.get("sha256"):
            source["snapshot_sha256"] = previous["sha256"]
    return {
        "format_version": 2,
        "dataset_version": f"opd-{content_hash[:12]}",
        "schema_version": schema_version,
        "database_bytes": database.stat().st_size,
        "database_file_sha256": file_hash,
        "database_content_sha256": content_hash,
        "counts": counts,
        "source_counts": source_counts(database),
        "sources": sources,
        "omitted_sources": [],
    }


def encode_package(database: Path, manifest: dict[str, Any]) -> bytes:
    header = {
        "formatVersion": 1,
        "dataVersion": manifest["dataset_version"],
        "schemaVersion": manifest["schema_version"],
        "databaseFileSha256": manifest["database_file_sha256"],
        "databaseContentSha256": manifest["database_content_sha256"],
        "manifest": manifest,
    }
    header_bytes = json.dumps(header, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    return MAGIC + struct.pack("<I", len(header_bytes)) + header_bytes + database.read_bytes()


def verify_package(package: Path) -> dict[str, Any]:
    data = package.read_bytes()
    if len(data) < len(MAGIC) + 4 or data[:len(MAGIC)] != MAGIC:
        raise ValueError("invalid OPDATA1 package header")
    header_length = struct.unpack("<I", data[len(MAGIC):len(MAGIC)+4])[0]
    if not 0 < header_length <= 4 * 1024 * 1024:
        raise ValueError("invalid OPDATA1 manifest size")
    header_start = len(MAGIC) + 4
    header = json.loads(data[header_start:header_start+header_length])
    database_bytes = data[header_start+header_length:]
    if not database_bytes:
        raise ValueError("package does not contain a database")
    if header.get("formatVersion") != 1 or not str(header.get("dataVersion", "")).strip():
        raise ValueError("unsupported or incomplete OPDATA1 package header")
    file_hash = hashlib.sha256(database_bytes).hexdigest()
    if file_hash != header.get("databaseFileSha256"):
        raise ValueError("database file SHA-256 mismatch")
    manifest = header.get("manifest")
    if not isinstance(manifest, dict) or any((
        manifest.get("database_content_sha256") != header.get("databaseContentSha256"),
        manifest.get("database_file_sha256") != header.get("databaseFileSha256"),
        manifest.get("dataset_version") != header.get("dataVersion"),
        manifest.get("schema_version") != header.get("schemaVersion"),
    )):
        raise ValueError("manifest does not match package header")
    if header.get("schemaVersion") != CURRENT_SCHEMA_VERSION:
        raise ValueError("unsupported database schema version")
    return {"data_version": header["dataVersion"], "database_file_sha256": file_hash,
            "database_bytes": len(database_bytes), "manifest": manifest}


def create(database: Path, manifest_path: Path, output: Path, version: str | None = None) -> dict[str, Any]:
    manifest = database_manifest(database)
    if version:
        manifest["dataset_version"] = version
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    output.parent.mkdir(parents=True, exist_ok=True)
    temporary = output.with_suffix(output.suffix + ".staging")
    temporary.write_bytes(encode_package(database, manifest))
    verify_package(temporary)
    temporary.replace(output)
    return {"package": str(output), "data_version": manifest["dataset_version"],
            "bytes": output.stat().st_size, "database_file_sha256": manifest["database_file_sha256"]}


def redistribution_blockers(manifest: dict[str, Any]) -> list[str]:
    blockers = []
    cleared_statuses = {
        "reviewed; CC BY-SA adaptation and attribution terms apply",
        "reviewed; staff-curated CC BY rows only; retain row provenance",
        "reviewed; CC BY 4.0 attribution and change notice",
        "reviewed; CC0 metadata",
        "reviewed; CC0 data; no artwork included",
        "identifiers/citation metadata only; no abstract or full text",
    }
    for source in manifest.get("sources", []):
        status = source.get("redistribution_status", "")
        if not source.get("license") or str(source["license"]).startswith("see "):
            blockers.append(f"{source.get('name', 'A source')} has no explicit source license in the local snapshot metadata.")
        elif status not in cleared_statuses:
            blockers.append(f"{source.get('name', 'A source')} is not cleared for redistribution: {status or 'review status missing'}.")
        if source.get("name") == "openFDA drug labeling" and "record exceptions" in status:
            blockers.append("openFDA contains record-level third-party exceptions that have not been adjudicated.")
        elif status == "record-level-rights-unverified":
            blockers.append(f"{source.get('name', 'A source')} metadata has no record-level redistribution review.")
    return blockers


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subcommands = parser.add_subparsers(dest="command", required=True)
    create_parser = subcommands.add_parser("create")
    create_parser.add_argument("--database", type=Path, default=ROOT / "data/openpharma.sqlite")
    create_parser.add_argument("--manifest", type=Path, default=ROOT / "data-manifest.json")
    create_parser.add_argument("--output", type=Path, required=True)
    create_parser.add_argument("--version", help="explicit version label, useful for clearly marked local test packages")
    create_parser.add_argument("--redistributable", action="store_true",
                               help="refuse package creation when source redistribution rights are unresolved")
    verify_parser = subcommands.add_parser("verify")
    verify_parser.add_argument("package", type=Path)
    args = parser.parse_args()
    if args.command == "create":
        manifest = database_manifest(args.database)
        if args.redistributable:
            blockers = redistribution_blockers(manifest)
            if blockers:
                raise ValueError("redistribution is not cleared:\n- " + "\n- ".join(blockers))
        result = create(args.database, args.manifest, args.output, args.version)
    else:
        result = verify_package(args.package)
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, sqlite3.Error, json.JSONDecodeError) as error:
        raise SystemExit(f"Data package failed: {error}")

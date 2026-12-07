# Reproducible local data import

The unified importer builds a fresh staged SQLite database, checks foreign keys, then replaces the selected local database only after every requested stage succeeds. A failure removes the staging file and keeps the previously published local database intact.

## Build from cached snapshots

```powershell
python tools/import_all.py --skip-iuphar
```

`--skip-iuphar` is explicit because this checkout has no authenticated, version-consistent Guide to PHARMACOLOGY snapshot. The omission appears in both `data-manifest.json` and `docs/quality-report.md`. To include it, provide a normalized snapshot created from an authorized provider capture:

```powershell
python tools/import_all.py --iuphar-snapshot path/to/iuphar-normalized.json
```

The pipeline reuses the pinned ChEMBL 37, BindingDB 202612 staff-curated TSV, and compound reconciliation evidence snapshots in `data/cache/`. Missing snapshots are fetched or extracted. `--refresh` refreshes ChEMBL and BindingDB; `--refresh-evidence` refreshes reconciliation evidence. These options can change source snapshot hashes and resulting database content.

## Outputs and reproducibility

- `data/openpharma.sqlite`: completed local database.
- `data-manifest.json`: source/version/license, snapshot date when supplied, file SHA-256, byte size, source counts, deterministic canonical database content hash, and global counts.
- `docs/quality-report.md`: observation counts by source/metric/target, missing observation fields, rejection logs, data quality flags, and explicit possible-same-measurement links.
- `docs/reconciliation-report.md`: ambiguous structure candidates and typed source-backed compound relationships.

`database_content_sha256` hashes canonical table contents while excluding import start/completion and local row creation timestamps. This lets two fresh builds be compared despite wall-clock metadata. The physical SQLite file can differ because SQLite stores page-layout and runtime metadata.

Rejected records are retained as local JSON/CSV reports next to the selected database. They are not evidence that a source row is scientifically false; they mean the row did not satisfy this importer’s current validation or scope filters.

This pipeline is currently verified on Windows. The Arch Linux development app and Rust checks pass, but the source import pipeline has not been run on Linux.

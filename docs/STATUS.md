# Project Status
Updated: 2026-12-04

## Completed
- T01–T10: desktop shell, SQLite/provenance, units, source reviews, ChEMBL/BindingDB import and reconciliation, deterministic search.
- T11–T20: bilingual compound/target workspace, RDKit, evidence charts, comparisons, RCSB/Mol*, ligand contacts and typed Cytoscape graph; Windows verified.
- T21–T25: source-backed PK, interactions, H1 signaling, local literature, RDKit.js structure/property search and strict observation-level affinity; Windows verification recorded per feature.
- T26: local OPDATA installation with integrity checks and source credits. The installer includes an offline ChEMBL 37 starter (10 compounds, 14 targets, 590 observations) with CC BY-SA 3.0 notices. Two desktop tests cover starter setup and preservation of existing data.
- T27 audit: compared 30 original records (28 ChEMBL/14 targets, both BindingDB rows); fixed missing species fallback and nullable similarity display, reimported local data; mismatch count 0. Added audit/limitations docs and refreshed verified package manifest.
- Release UI: added first-use search guidance, fixed dark headings, and integrated window controls. Verified dark mode on the packaged Windows build, plus minimize, maximize, and restore in development.

## Run and verify
- Checks: Rust core 87, desktop 2, Python 12, UI 20. `pnpm check` passed with zero warnings. The production build emits known dependency warnings.
- Local Windows artifacts and checksums: `data/cache/release-0.1.0-windows/`. NSIS install/uninstall and MSI administrative extraction passed. Both included the verified starter package.
- Run: `cd app; pnpm install; pnpm tauri dev`; `cargo test --manifest-path crates/openpharma-core/Cargo.toml`; `python tools/import_all.py --skip-iuphar`.

## Pending
- T06: optional authenticated file download uses the user's own GtoPdb key. Live download and normalization of the versioned snapshot remain pending.
- T24 literature uses explicit per-reference metadata retrieval. Linux GPU/WebGL/WASM/installer checks await the LMDE VM; hosted CI and clean MSI install were not run.
- Only the ChEMBL starter passed the redistribution gate. The larger local dataset remains blocked by unresolved source rights.
- Release installers are unsigned. DailyMed Set IDs and openFDA document IDs remain separately preserved.
- Windows v0.1.0 release scope excludes the development data mix. Linux distribution awaits LMDE runtime verification.

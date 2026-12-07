# Project Status
Updated: 2026-12-07

## Completed
- T01–T10: desktop shell, SQLite/provenance, units, source reviews, ChEMBL/BindingDB import and reconciliation, deterministic search.
- T11–T25: bilingual compound/target workspace, RDKit, evidence charts, comparisons, RCSB/Mol*, contacts, graph, source-backed PK, interactions, signaling, literature and advanced search; Windows verified. Compare now saves named selections and exports CSV/JSON evidence bundles.
- T26: local OPDATA installation with integrity checks and credits. The bundled ChEMBL 37 starter has 10 compounds, 14 targets, 590 observations, and CC BY-SA 3.0 notices. Fresh-clone dev startup installs it on Arch Linux/Wayland; existing local databases remain preserved. Two desktop tests cover starter setup and preservation. Arch AppImage builds and runs in extraction mode.
- T27 audit: compared 30 original records (28 ChEMBL/14 targets, both BindingDB rows); fixed missing species fallback and nullable similarity display, reimported local data; mismatch count 0. Added audit/limitations docs and refreshed verified package manifest. Release UI: first-use search guidance, dark headings and window controls; dark mode/minimize/maximize/restore verified on Windows.

## Run and verify
- Checks: Rust core 87, desktop 2, Python 12, UI 25. On Arch, `pnpm check` had zero warnings; `pnpm test`, `pnpm build`, Rust core tests, desktop tests, and Tauri `cargo check` passed. The production build emits known dependency warnings.
- Local Windows artifacts and checksums: `data/cache/release-0.1.0-windows/`. NSIS install/uninstall and MSI administrative extraction passed. Both included the verified starter package.
- Run: `cd app; pnpm install; pnpm tauri dev`; `cargo test --manifest-path crates/openpharma-core/Cargo.toml`; `python tools/import_all.py --skip-iuphar`.

## Pending
- T06: optional authenticated file download uses the user's own GtoPdb key. Live download and normalization of the versioned snapshot remain pending.
- T24 literature uses explicit per-reference metadata retrieval. Direct AppImage FUSE mounting was denied; Debian install and GPU/WebGL/WASM checks remain pending. GTK titlebar warning is fixed by showing the window after database setup. Hosted CI and clean MSI install were not run.
- Only the ChEMBL starter passed the redistribution gate. The larger local dataset remains blocked by unresolved source rights.
- Release installers are unsigned; Windows v0.1.0 excludes development data. DailyMed Set IDs and openFDA document IDs remain separate.

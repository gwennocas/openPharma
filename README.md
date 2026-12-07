# openPharma

An open-source desktop application for exploring pharmacology from molecules to effects, with quantitative evidence and traceable sources. It is an educational and scientific tool, not individualized clinical guidance.

## Download for Windows

Get the Windows x64 installer from [openPharma 0.1.0](https://github.com/gwennocas/openPharma/releases/tag/v0.1.0). The app starts with offline data and needs no account.

## Current state

The repository contains a Windows-tested Tauri desktop application and reusable Rust/SQLite data core. The app has also been built and launched in development on Arch Linux with Wayland; an Arch AppImage built and launched through extraction mode. Its pharmacology comparison supports saved local selections and observation-level CSV/JSON exports with source context. Installers include a small ChEMBL 37 starter dataset cleared for redistribution under CC BY-SA 3.0; first launch installs it into the user's local app-data folder. ChEMBL and BindingDB importers, source-backed compound reconciliation, target structures, interactions, pharmacokinetics, signaling, literature, and advanced search are available. GtoPdb import accepts a normalized snapshot when authenticated source data are available. Other datasets stay local unless their source-specific redistribution rights are reviewed and cleared.

## Run the shell spike

See [app/README.md](app/README.md) for platform requirements and commands. From the repository root:

```powershell
cd app
pnpm install
pnpm tauri dev
```

## Install a local desktop build

From `app/`, run `pnpm tauri build` to create Windows MSI and NSIS installers under `src-tauri/target/release/bundle/`. The Windows installers are unsigned. A new installation opens with the bundled ChEMBL 37 starter subset, ready for local search. Existing local databases are preserved. On Arch Linux/Wayland, development startup and AppImage extraction-mode startup are verified. Direct AppImage mounting was blocked by this environment's FUSE permissions; GPU/WebAssembly behavior remains unmeasured.

## Rust core

The reusable data model and scientific unit code are in `crates/openpharma-core`:

```powershell
cargo test --manifest-path crates/openpharma-core/Cargo.toml
```

The crate builds SQLite with a bundled engine; end users do not need to install a database server or Rust toolchain.

## Build and verify data packages

Generate a versioned local package and manifest from an already built SQLite database:

```powershell
python tools/data_package.py create --database data/openpharma.sqlite --manifest data-manifest.json --output data/cache/packages/openpharma-local.opdata
python tools/data_package.py verify data/cache/packages/openpharma-local.opdata
```

The package format records source attribution, versions, row counts, schema, and SHA-256 hashes. Installation is available under **Credits & licenses** and activates after restarting the app. Do not distribute a package unless the source-specific rights are cleared; `--redistributable` applies a strict rights gate and fails for the larger mixed snapshot. The bundled ChEMBL-only starter passed that gate and includes its source attribution and license notice. A local demonstration package can carry an explicit label with `--version local-test-1`.

Software dependency license inventory is regenerated from the locked JavaScript and Rust graphs with `python tools/generate_dependency_licenses.py`. CI runs on Windows and Ubuntu and uploads unsigned installers as workflow artifacts; it does not publish a release.

Core details queries are in `openpharma_core::details`, and deterministic search is in `openpharma_core::search`. Contracts for TypeScript are generated into `app/src/lib/types/`. See [detail queries](docs/details.md) and [search behavior](docs/search.md).

## Import the ChEMBL seed subset

From the repository root, Python 3 and network access are needed on the first run. The command checks that the official API still serves ChEMBL 37, captures or reuses a checksummed local subset snapshot, and imports it into SQLite:

```powershell
python tools/import_chembl.py --database data/openpharma.sqlite
```

The snapshot and imported database are local files under ignored `data/`. The source license and attribution are stored next to the snapshot. ChEMBL data remain under CC BY-SA 3.0, separate from the Apache-2.0 project code.

## Import BindingDB staff-curated seed

The command fetches the pinned staff-curated-only BindingDB 202612 archive, extracts the TSV into ignored local cache, records attribution, and imports observations matching the ChEMBL compounds and UniProt targets already in the database:

```powershell
python tools/import_bindingdb.py --database data/openpharma.sqlite
```

Only BindingDB-staff-curated rows are imported under CC BY 4.0. Other rows and ChEMBL-derived BindingDB records are excluded. The snapshot remains local; see [the BindingDB source review](docs/sources/bindingdb.md).

## Import label-based pharmacokinetics

The PK importer accepts a locally prepared snapshot. Preserve each label Set ID, version, effective date, product and study context. See the format and reuse conditions in [the PK source review](docs/sources/pk.md).

```powershell
cargo run --manifest-path crates/openpharma-core/Cargo.toml --bin import-pk -- --snapshot data/cache/local-pk-snapshot.json --database data/openpharma.sqlite
```

## Reconcile compound identities and relationships

The command captures a pinned ChEMBL 37/ChEBI evidence bundle, imports source identifiers and explicit relations, and regenerates the human-review report:

```powershell
python tools/reconcile_compounds.py --database data/openpharma.sqlite
```

It preserves compound records separately. Exact full InChIKey matches may attach a source identifier to the same identity; connectivity-block matches with different stereochemical blocks remain review candidates. Relations are added only from the captured source hierarchy or a cited publication. The raw evidence bundle stays under ignored `data/`; the report is [docs/reconciliation-report.md](docs/reconciliation-report.md).

## Import IUPHAR/BPS Guide to PHARMACOLOGY

The desktop starter works offline without an account. For optional GtoPdb data, register with the provider, obtain your own API key, and use the official downloads page to select an authorized file. Run the following from the repository root, replacing RELEASE with its displayed version and FILENAME with the value of the download link's `file` parameter. The terminal prompts for the key and sends it directly to GtoPdb without saving it.

```powershell
python tools/download_gtopdb.py RELEASE FILENAME
```

The downloaded file stays under the local `data/cache/iuphar/` folder. Preparing the normalized, versioned snapshot from the source file is currently a manual step. The importer reconciles targets by UniProt. See the required fields and access conditions in [the IUPHAR source review](docs/sources/iuphar-guide-to-pharmacology.md).

```powershell
cargo run --manifest-path crates/openpharma-core/Cargo.toml --bin import-iuphar -- --snapshot data/cache/iuphar/<release>/openpharma_subset.json --database data/openpharma.sqlite
```

The spike loads experimental structure PDB 1M17 and the associated erlotinib ligand. Internet access is required for the structure file.

## Build the local database in one command

Once the source snapshots are available, the unified pipeline imports and reconciles them into a staged database and writes a version/hash manifest and quality report:

```powershell
python tools/import_all.py --skip-iuphar
```

IUPHAR is explicitly omitted because authenticated snapshot access is still pending. See [the import guide](docs/import.md) for adding a normalized snapshot, refreshing sources, and interpreting generated outputs.

## Core search

The Rust core provides deterministic prefix search across compound and target names, aliases, identifiers, and gene symbols. Its TypeScript DTOs are generated from Rust by `ts-rs`; tests regenerate files in `app/src/lib/types/`. See [search behavior and ordering](docs/search.md).

## Project notes

- [Project status](docs/STATUS.md)
- [Task plan](docs/PLANO.md)
- [Source license reviews](docs/sources/README.md)
- [Shell spike decision record](docs/adr/001-shell-spike.md)
- [Database decision](docs/adr/002-sqlite-local.md)
- [Data model](docs/data-model.md)
- [Known limitations](docs/limitations.md)
- [Scientific audit](docs/audit-2026-12.md)
- [Search behavior](docs/search.md)
- [Compound and target details](docs/details.md)
- [Data import and manifest](docs/import.md)
- [Advanced search performance](docs/advanced-search-performance.md)
- [Unit conversion rules](docs/units.md)

## Contribute

Contributions should keep application code and identifiers in English and preserve source-specific scientific provenance. Before adding or refreshing a data source, document its license, redistribution terms, attribution, access limits, versioning, identifiers, and format in `docs/sources/`; never treat public access as permission to redistribute. Do not invent values or citations, merge conflicting results, label predictions as experiments, or turn missing evidence into a safety claim. Keep synthetic data confined to clearly identified tests.

Before opening a change, run the checks relevant to the files you changed:

```powershell
cargo test --manifest-path crates/openpharma-core/Cargo.toml
cd app
pnpm check; pnpm test; pnpm build
cd ..
python -m unittest discover -s tools/tests
```

Describe the source snapshot and license when data behavior changes. Report untested Linux behavior explicitly; use the available Arch Linux/Wayland environment for local Linux validation. Keep additional sources out of the bundled starter until their redistribution rights are reviewed and cleared; locally installed packages can contain additional sources under their own terms.

## License

The openPharma project code is licensed under Apache-2.0; see [LICENSE](LICENSE). Scientific datasets retain their source-specific licenses and are not relicensed by this file.

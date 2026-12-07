# openPharma desktop app

The Tauri 2 + SvelteKit desktop shell provides light/dark themes, English and Brazilian Portuguese labels, keyboard-first navigation, and a component catalog. The T01 Mol* and RDKit.js/WebAssembly experiment remains available at `/dev/shell-spike`.

## Requirements

- Windows 10/11 with Microsoft Edge WebView2 Runtime, Rust stable for `x86_64-pc-windows-msvc`, and Microsoft C++ Build Tools with the Desktop development with C++ workload.
- Linux: a supported WebKitGTK 4.1 desktop environment and the Tauri system libraries listed in the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Development and AppImage extraction-mode startup were verified on Arch Linux/Wayland. Direct AppImage mounting was blocked by FUSE permissions in this environment; GPU/WebAssembly behavior remains unverified.
- Node.js 24 or newer and pnpm 11 or newer.

## Run

```powershell
cd app
pnpm install
pnpm tauri dev
```

The first run downloads and compiles Rust dependencies. An internet connection is required for the PDB download from RCSB. Mol* and RDKit.js are bundled with the app.

## Package installers

From this directory, run `pnpm tauri build`. Windows builds produce MSI and NSIS installers; Linux CI produces Debian and AppImage bundles. The Arch AppImage was built and launched using `--appimage-extract-and-run`; normal FUSE mounting and Debian installation were not checked. End users do not install a database server or development toolchain. CI artifacts are unsigned test builds, not a published release.

## Dataset updates and attribution

Open **Credits & licenses** to review the active dataset version, source records, and software dependency licenses. Choose a versioned `.opdata` package to install it locally; its database hash, schema, SQLite integrity, and foreign keys are validated before activation. Restart the app to use the installed dataset. Packages are not downloaded automatically. Review the source-specific redistribution status before sharing any dataset package; the current combined snapshot is not cleared for redistribution.

On a fresh profile the installer supplies a small, offline ChEMBL 37 dataset with 10 compounds, 14 targets, and 590 observations. It ships with its CC BY-SA 3.0 license and ChEMBL attribution. The larger local draft database remains outside the installer.

## Shell controls

- Use the theme button to switch between light and dark mode; the preference is saved locally.
- Use the language button to switch between English and Brazilian Portuguese.
- Press `Ctrl+K` to focus the global search field. Try searching for quetiapine or HRH1 in the starter dataset.
- On **Compare**, save named compound selections locally and export all selected source observations as CSV or a JSON research bundle. The JSON includes the active dataset manifest and the displayed matrix; saved selections store IDs and a dataset hash, not copies of the scientific data.
- Drag the empty area of the header to move the window. Window controls are at the right end of the header.
- Development builds expose the following tools in the sidebar.
- Open **Development → Component catalog** to inspect dense tables, provenance badges, qualifiers, missing values, references, and both theme palettes.
- Open **Development → Shell spike** to view the T01 molecular rendering test.

## Checks

```powershell
pnpm check
pnpm test
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
```

The shell spike reports PDB load time and RDKit.js WASM initialization time in its WebView. These are interactive spike measurements, not production benchmarks. The build currently emits dependency warnings because the bundled RDKit.js and Mol* packages reference Node-only modules in browser-targeted bundles; the Svelte check and build complete successfully. On Arch Linux, development startup installs the bundled starter dataset when no local dataset exists.

## CI

GitHub Actions checks the Rust core and Tauri shell, TypeScript, Python importer/package fixtures, and SQLite migrations on Windows and Ubuntu. It builds Windows MSI/NSIS and Linux Debian/AppImage artifacts. Arch Linux/Wayland development startup and WebKitGTK compilation passed locally; Linux installer behavior and GPU/WebAssembly performance have not been verified.

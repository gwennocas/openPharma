# Architecture

openPharma is a local-first desktop application for Windows and Linux. The current shell is Tauri, with a SvelteKit/TypeScript interface and a reusable Rust core. SQLite is embedded in the app; users do not install a database server.

```text
Tauri desktop shell
├── SvelteKit + TypeScript interface (bilingual, pt-BR / English)
│   ├── RDKit.js WebAssembly for 2D compound depictions
│   └── Mol* WebGL for experimental RCSB protein structures
├── Rust core (search, evidence details, conversions, graph queries, imports)
└── local SQLite database (versioned migrations and source provenance)
```

The Rust core is kept separate from the interface so it can support future tools without moving data logic into the WebView. Tauri commands expose typed operations and use one managed database connection. SQL migrations create the local schema, enforce foreign keys, and version source-backed records. The data model and relationship semantics are documented in [`data-model.md`](data-model.md) and [`graph-model.md`](graph-model.md).

The application does not require a network connection for local search or stored evidence. RCSB coordinates are currently streamed only when a user opens an experimental structure; this requires network access. PDB metadata is captured and imported reproducibly under the CC0 review in [`sources/rcsb-pdb.md`](sources/rcsb-pdb.md).

Windows MSI and NSIS bundles have been built locally. GitHub Actions defines Windows and Ubuntu 24.04 checks and Windows MSI/NSIS plus Linux Debian/AppImage build artifacts; hosted CI has not run because the repository has no remote. On Arch Linux/Wayland, the Tauri dev app and a locally built AppImage ran; first launch installed the starter dataset with valid SQLite integrity. Direct AppImage mounting was blocked by FUSE permissions, and Debian installation, WebGL/WebAssembly performance, and GPU fallback remain unverified. The production frontend still emits a large Mol* chunk and RDKit WebAssembly asset, and the build reports browser externalization warnings for optional Node modules in dependencies. These are known packaging/performance follow-ups, not verified runtime failures.

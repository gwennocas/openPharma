# ADR 001: Desktop shell spike

- **Status:** provisional decision based on Windows 10 validation; Linux validation remains open.
- **Date:** 2026-12-03.

## Decision

Use **Tauri 2 with SvelteKit in SPA/static-adapter mode** as the initial desktop shell. It built and ran on the available Windows 10 machine; Mol* rendered the experimental structure through WebGL and RDKit.js loaded its WASM module, drew the corresponding ligand, and calculated a molecular weight. No Tauri/WebGL/performance issue was observed that would justify an Electron comparison, so the conditional Electron spike was not run.

## Environment observed

- Windows 10 Pro 22H2, build 19045, x64.
- Rust/Cargo 1.100.1; Node.js 24.22.3; pnpm 11.25.0; Python 3.15.2. `npm` is not on PATH; pnpm is available.
- Microsoft Visual Studio 2022 C++ Build Tools and WebView2 Runtime 158.0.4370.61 are installed.
- Dedicated GPU observed: AMD Radeon RX 6600, driver 32.0.21045.29003.
- Spike versions: Tauri 2.13.0, SvelteKit 2.70.4, Mol* 5.13.1, RDKit.js 2026.9.3.

## Measurements and evidence

The app loaded the experimental [RCSB PDB 1M17 EGFR–erlotinib structure](https://www.rcsb.org/structure/1M17) (X-ray diffraction, 2.6 Å) and drew the matching AQ4 ligand using its [RCSB Chemical Component Dictionary SMILES](https://www.rcsb.org/ligand/AQ4). The displayed mass (393.44 g/mol) is calculated by RDKit.js from that SMILES.

| Measurement | Run 1 | Run 2 | Method |
| --- | ---: | ---: | --- |
| PDB load/parse/render via `Viewer.loadPdb` | 2.01 s | 1.36 s | `performance.now()` around `loadPdb("1m17")`; includes remote fetch and Mol* load, excludes Mol* viewer initialization |
| RDKit.js WASM initialization | 0.38 s | 0.46 s | `performance.now()` around `initRDKitModule()`; WASM is bundled locally |
| Rotation interaction | 165 FPS | — | `requestAnimationFrame` callbacks counted during a mouse drag |
| Zoom interaction | — | 163 FPS | `requestAnimationFrame` callbacks counted for 350 ms after wheel input |

The FPS figures are WebView animation-frame callback rates, not GPU draw-call/frame statistics. The viewer rotated and zoomed visibly in the interactive window; no frame drops were apparent in this short manual check. The measurements are single-session spike observations on the RX 6600, not repeatable benchmarks and not results for integrated graphics.

## Trade-offs and follow-up

- This confirms that Tauri/WebView2 can host the needed WebGL viewer and WASM chemistry module on the tested Windows setup. It does not confirm Linux WebKitGTK behavior or Windows GPU fallback behavior.
- Verify the same app on Linux, including WebGL2, WASM loading, PDB fetch, rotation/zoom, and a machine without a dedicated GPU. Revisit Electron only if those tests show a concrete Tauri limitation.
- Production build succeeds but emits browser externalization warnings for Node built-ins referenced by RDKit.js and a Mol* media dependency, plus a large JavaScript chunk (~5.30 MB; 1.50 MB gzip). WASM is ~7.49 MB (2.47 MB gzip). Runtime rendering passed; review those warnings and bundle cost before packaging.
- The development command is `cd app; pnpm install; pnpm tauri dev`. First Rust build compiles dependencies and the PDB fetch requires internet access.

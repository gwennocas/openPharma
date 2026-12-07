# Current limitations

openPharma is an educational and scientific evidence browser. It does not perform an individualized clinical assessment, recommend dose changes, or establish that a drug combination is safe. An absent result means only that no matching record was found in the imported sources and snapshot.

## Evidence coverage

- The installer contains a selected subset of 590 ChEMBL 37 activities across 14 human targets. The larger development database adds two matched BindingDB 202612 observations and other local sources. Coverage varies by compound, target, metric, species, assay, and source.
- Source records can omit assay conditions, species, methods, or a DOI/PMID. The interface shows these fields as not reported when absent. Some source activities are categorical text records; they remain source-faithful, unitless observations and are not quantitative affinity measurements.
- BindingDB and ChEMBL may report non-comparable experiments. Observations remain separate; the app does not calculate a universal affinity or potency ranking.
- The current interaction and pharmacokinetic snapshots are small, label-derived subsets. Label content is submitted by manufacturers, varies in detail, and is not validated by openFDA. No imported finding is not evidence of no interaction.
- The H1 pathway view combines source annotations with general Reactome signaling events; the downstream events are not individually established as H1-specific. It is a narrow educational slice, not a complete pathway model or a predicted clinical effect.
- Literature search uses locally cached citation metadata and external links. It does not cache abstracts or article text and does not infer study findings from citations.
- The comparison workspace exports source-level CSV and a JSON bundle with the active dataset manifest and matrix grouping. Saved comparisons retain compound IDs and a dataset hash in local webview storage, not historical database snapshots or annotations.

## Data and operations

- ChEMBL, BindingDB, IUPHAR/BPS, Europe PMC, openFDA, Anvisa, and other sources have distinct terms and coverage limits. Public access does not automatically grant redistribution rights. The current mixed dataset is blocked from redistribution; see [source reviews](sources/README.md) and `python tools/data_package.py create --redistributable`.
- IUPHAR/BPS snapshot retrieval needs authenticated access and permission. No unauthenticated workaround is used. Anvisa DCB reuse remains an operationally narrow assessment without a per-file license statement.
- The schema preserves source-native values and sparse metadata but does not provide a complete controlled vocabulary for all assay, tissue, species, and PK contexts. Source-reported terms such as pKi, Ki, IC50, and EC50 remain distinct.
- Structure contacts are geometric calculations over deposited coordinates, not proof of a biological interaction. A structure coordinate download requires network access.
- Windows has been built and visually exercised. On Arch Linux/Wayland, the Tauri development app and an AppImage extraction-mode launch succeeded; the starter installed with valid SQLite integrity. Direct FUSE mounting was denied by this environment. Debian installation, WebGL/WebAssembly performance, and GPU fallback remain unverified. Hosted CI and a clean-machine Windows installation are also pending.

## Out of scope for the current release candidate

The project plan's unimplemented ideas include a reusable public API/site, general database export beyond comparisons, BibTeX/RIS export, educational PK and receptor-occupancy simulations, pharmacogenomics, structure–activity exploration, full hypothesis notebooks, and self-hosted instances. They should be considered only after the Linux release checks and data-rights decisions.

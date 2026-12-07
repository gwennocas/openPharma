# Graph relationship model

The graph is a read-only SQL view over source-backed project records. Edges retain their subject, object, predicate, direction, evidence origin, source record, and linked observation or reference. The neighborhood API traverses either direction while preserving the stored direction and marks reverse traversal explicitly.

| Predicate | Subject → object | Meaning | Evidence |
|---|---|---|---|
| `has_observation_for` | compound → target | A source record contains an observation for this compound/target pair. It does not assert binding or effect by itself. | Observation and its source record; `source_kind` describes the observation. |
| `supported_by_reference` | compound/target → reference | An observation or curated compound relationship links to this literature reference. | Observation or relationship, source record when available, and reference ID. |
| `metabolite` and other stored compound relationship types | compound → compound | The source-backed relationship in `compound_relationships`; direction follows that row. | Relationship source record and optional reference. The predicate preserves the source's semantics. |
| `encoded_by` | target → gene | The target-to-gene mapping stored in `target_genes`. This is a curated mapping, not a causal claim. | Curated mapping row. |
| `associated_endogenous_ligand` or stored ligand relationship type | target → external ligand | The source-backed association stored in `target_endogenous_ligands`. Association does not mean agonism or causation. | Endogenous-ligand source record. |
| `has_experimental_structure` | target → PDB structure | An experimental PDB entry matched to the target's UniProt accession and recorded organism. | Captured RCSB metadata source record. |

Predicates are explicit labels, not inferred pharmacology. The current data model does not infer `binds`, `inhibits`, `activates`, `causes`, or clinical effects from an affinity measurement. An observation edge only means that the observation record is associated with that compound and target. No edge is created for missing evidence.

Node types currently exposed by neighborhood queries are `compound`, `target`, `gene`, `reference`, and `pdb_structure`. Endogenous ligands are external source identifiers or names and may be returned with their stored ID as the fallback label. Additional node types can be added when their source-backed data models exist.

Neighborhood queries accept depth 1–5, optional exact predicate filters, and a result cap of 1–500 edges. The core expands breadth-first with bounded incident-edge SQL lookups, avoids revisiting nodes, and reports when the cap truncates results. The graph is not a causal inference engine.

On the current Windows development machine and local snapshot, 11 depth-2 runs measured the following bounded neighborhoods:

| Root | Edge cap | Nodes returned | Edges returned | Median | 95th percentile | Maximum |
|---|---:|---:|---:|---:|---:|---:|
| Quetiapine (`CHEMBL716`) | 25 | 5 | 25 | 3.080 ms | 3.737 ms | 6.699 ms |
| Quetiapine (`CHEMBL716`) | 50 | 8 | 50 | 3.738 ms | 5.103 ms | 5.288 ms |
| Quetiapine (`CHEMBL716`) | 100 | 16 | 100 | 5.177 ms | 5.365 ms | 5.385 ms |
| Quetiapine (`CHEMBL716`) | 250 | 37 | 250 | 23.988 ms | 24.132 ms | 24.371 ms |
| Quetiapine (`CHEMBL716`) | 500 | 41 | 500 | 27.622 ms | 27.675 ms | 28.694 ms |
| Histamine H1 receptor (`CHEMBL231`) | 25 | 8 | 25 | 2.783 ms | 2.935 ms | 3.087 ms |
| Histamine H1 receptor (`CHEMBL231`) | 50 | 22 | 50 | 5.011 ms | 5.137 ms | 5.228 ms |
| Histamine H1 receptor (`CHEMBL231`) | 100 | 39 | 100 | 8.899 ms | 9.012 ms | 9.310 ms |
| Histamine H1 receptor (`CHEMBL231`) | 250 | 60 | 250 | 15.970 ms | 17.018 ms | 17.533 ms |
| Histamine H1 receptor (`CHEMBL231`) | 500 | 71 | 500 | 22.686 ms | 24.051 ms | 24.073 ms |

Every query hits its edge cap; these counts are truncated neighborhoods, not total graph sizes. Reproduce with `cargo run --manifest-path crates/openpharma-core/Cargo.toml --bin measure_graph`. The measurement is hardware- and database-dependent; Linux performance remains pending.

The interactive desktop view uses Cytoscape.js Canvas2D with a force-directed layout, compact node IDs, type/evidence colors, exact evidence records in the accessible list, and a 500-edge neighborhood cap. On Windows, the visible quetiapine graph (33 nodes, 173 edges) measured 75–114 ms for layout and render across inspected runs. See [ADR 003](adr/003-graph-rendering.md). Arch Linux/Wayland startup is verified; Linux graph timing and GPU/WebGL/WASM behavior remain pending.

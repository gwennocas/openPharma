# Advanced Search Performance and Validation

## Windows desktop measurement

The local development database contains 18 compound records, of which 10 have source-attributed SMILES. The query `c1ccccc1` was evaluated against those 10 structures with RDKit.js MinimalLib WebAssembly. Each timed run included parsing the query, parsing each candidate, calculating average molecular weight, Crippen logP, HBD and HBA, matching the benzene substructure, and deleting temporary molecule handles.

Thirty timed runs after initialization gave a median of 18.82 ms, a 95th percentile of 28.19 ms, a minimum of 17.68 ms, and a maximum of 28.43 ms on the Windows development host. The interactive app run displayed 10 matches and measured 24.3 ms. The 10 source SMILES were manually inspected: each contains an aromatic six-membered carbon ring; the result set included all 10 expected compounds. Similarity mode was separately checked with real RDKit.js Morgan fingerprints: the query structure ranks itself at Tanimoto 1.0. An independent RDKit.js check applied MW <= 300 g/mol to the same calculated descriptors and returned five structures: Metoprolol, Mirtazapine, Promethazine, Propranolol, and Vortioxetine. The UI exposes this same numeric filter.

This is a small catalog measurement, not a scaling claim. It does not justify a worker, fingerprint cache, database schema change, or native sidecar yet. Linux timing remains pending.

## Affinity filter cross-check

The local database was checked for target CHEMBL231 (Histamine H1 receptor), metric Ki, strictly below 10 nM. The five qualifying individual records were Hydroxyzine (= 2.0 nM), Mirtazapine (= 1.6 nM), Promethazine (= 0.000334 uM, converted only for comparison to 0.334 nM), and two Quetiapine records (= 8.7 nM and = 0.004599 uM / 4.599 nM). Each row remains separate and retains its original value and unit. Quetiapine records at 10.0 nM and 11.0 nmol/L were excluded by the strict threshold. The UI reports assay/species when present and source kind/source record ID for traceability.

Rust unit tests exercise `<`, exact, interval, `>`, approximate, zero/negative, unknown unit, and cutoff-boundary cases. Missing qualifiers or units are excluded rather than inferred.

## Limitations

- Structure matching and descriptors currently run on the UI thread. The measured catalog has only 10 structures; repeat performance checks as it grows.
- Search uses SMILES input; a graphical structure editor is not included.
- Calculated properties are local RDKit.js results and have not been compared to a reference suite in this task.
- Windows visual verification is complete. Arch Linux/Wayland development startup passes; Linux GPU/WebView behavior remains unverified.

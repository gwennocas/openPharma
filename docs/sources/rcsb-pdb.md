# RCSB Protein Data Bank

**Reviewed:** 2026-12-04. **Use in T17/T18:** experimental structure metadata and on-demand coordinate-derived ligand contact analysis for target accessions already linked to a source-backed UniProt identifier.

## Terms and reuse

- The wwPDB usage policy places archived PDB data files and data from RCSB programmatic APIs under **CC0 1.0**. The reviewed fields here are API data, not RCSB website prose or images.
- Attribution to structure authors and RCSB is encouraged. Structure records link to the RCSB entry and preserve its identifier, title, experimental method, resolution, release year, organisms, and non-polymer component IDs.
- RCSB API data has no warranty. A PDB entry can include engineered constructs, fusion partners, non-human components, or bound molecules; metadata is kept distinct from the target's identity.
- Captured metadata and derived contact results are stored; raw coordinate files are streamed for display and temporarily downloaded by the reproducible contact calculator, then discarded. Coordinate SHA-256 values identify the exact downloaded input. Raw coordinates are not bundled in this subset.
- T18 computes minimum Euclidean distance between non-hydrogen ligand atoms and protein `ATOM` heavy atoms. A residue is included when the minimum distance is ≤4.0 Å. This geometric screen does not classify hydrogen bonds, hydrophobic interactions, or experimental interaction evidence. It is labeled application-calculated throughout.
- PDB ligand links to local compounds are made only through a unique exact namespaced identifier present in the local compound table. The current 6CM4 component 8NU exposes DrugBank DB00734 but has no unique matching local compound, so its link stays pending.

## Access and reproducibility

- Target entries are discovered using RCSB Search API v2 exact matches on UniProt accession and reference database `UniProt`, with experimental structures requested.
- Metadata is fetched from the RCSB Data API GraphQL endpoint in batches. A candidate is linked only when its polymer entities include the exact UniProt accession and the target's recorded organism.
- The captured response is versioned as a dated JSON input under `resources/rcsb-pdb-structures.json`; its SHA-256 and license are added to `data-manifest.json`. Import software records each target/PDB link with the raw metadata payload.
- The search is reproducible for that captured response. RCSB may add or revise entries over time; regenerate the capture to refresh it. No published quota was found; requests are batched and throttled.
- Identifiers: PDB entry IDs and UniProt accessions. Structure files are available as PDBx/mmCIF, BinaryCIF, and legacy formats where applicable.
- The reproducible derived contact snapshot is `resources/rcsb-binding-sites/6CM4-8NU.json`; it records the coordinate digest, cutoff and calculation description. Recalculate with `python tools/calculate_pdb_contacts.py --pdb 6CM4 --ligand 8NU --target CHEMBL217 --output resources/rcsb-binding-sites/6CM4-8NU.json --database data/openpharma.sqlite`.

## Official references

- [RCSB PDB Usage Policies](https://www.rcsb.org/pages/usage-policy)
- [RCSB PDB Search API](https://search.rcsb.org/)
- [RCSB PDB Data API](https://data.rcsb.org/)
- [RCSB PDB file download service](https://www.rcsb.org/docs/programmatic-access/file-download-services)
- [RCSB PDB citation policies](https://www.rcsb.org/pages/policies)

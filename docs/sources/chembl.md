# ChEMBL source review

**Reviewed:** 2026-12-03. **Release reviewed:** ChEMBL 37, released May 2026 (DOI [10.6019/CHEMBL.database.37](https://doi.org/10.6019/CHEMBL.database.37)). This is the current full release listed by the [official download index](https://chembl.gitbook.io/chembl-interface-documentation/downloads).

## License and use

ChEMBL data is licensed under [Creative Commons Attribution-ShareAlike 3.0 Unported (CC BY-SA 3.0)](https://creativecommons.org/licenses/by-sa/3.0/). The license permits copying, redistribution, adaptation, and commercial use with attribution; adaptations of the licensed database/data must be offered under the same or a compatible license as defined by CC BY-SA 3.0. Keep the data license distinct from the openPharma code license. See the [ChEMBL licensing FAQ](https://chembl.gitbook.io/chembl-interface-documentation/frequently-asked-questions/general-questions) and its [official release attribution file](https://ftp.ebi.ac.uk/pub/databases/chembl/ChEMBLdb/37/REQUIRED.ATTRIBUTION).

The attribution file supplies the requested citation. Cite the chosen release DOI as well, and retain the source identifiers and a notice of changes in each snapshot. ChEMBL also warns that some calculated compound properties are derived using commercial software; those fields must not be extracted in isolation to train models that reproduce the commercial process. This restriction is separate from the database license and needs field-level handling.

**Share-alike:** yes. Redistributed adaptations of ChEMBL data must preserve CC BY-SA terms. A combined openPharma data release containing adapted ChEMBL data therefore needs an explicit compatible share-alike plan; it does not automatically relicense separately distributed application code.

## Access and files

- **Bulk URL:** [ChEMBL 37 FTP directory](https://ftp.ebi.ac.uk/pub/databases/chembl/ChEMBLdb/37/), also linked from the official [downloads page](https://chembl.gitbook.io/chembl-interface-documentation/downloads).
- **Available formats:** SQLite, MySQL, PostgreSQL, SDF, FASTA, release notes; ChEMBL-RDF is Turtle. The SQLite archive is about **5.4 GB compressed** in the official directory listing. The full SQL dumps contain activities alongside compounds; SDF is structures and identifiers.
- **Release cadence:** periodic full releases, not a guaranteed fixed interval. The current page lists ChEMBL 37 (May 2026), ChEMBL 36 (July 2025), and ChEMBL 35 (December 2024). New releases curate approximately the preceding 12–18 months of literature, with variable cutoffs.
- **Identifiers / formats:** ChEMBL entity identifiers such as `CHEMBL…` for molecules, targets, assays, documents, and activities; the schema documents relationships and source records. REST services return JSON or XML; the service reflects the current release, while versioned dumps are the reproducible option.
- **API limits:** the official pages reviewed do not publish a numeric request-rate quota. Bulk extraction should use versioned dumps. **Pending decision:** ask ChEMBL support for an applicable API quota before designing repeated automated queries.

## Risks and pending decisions

- Some individual fields have additional provenance or software-related restrictions. **Pending decision:** exclude commercially-derived property calculations from redistributed snapshots unless their conditions are confirmed.
- The desktop installer includes a ChEMBL-only starter adapted from the T05 subset. It ships with the CC BY-SA 3.0 license, release citation, and change notice in [the starter dataset folder](../../resources/chembl-starter/README.md).

## T05 subset capture

The T05 importer captures a small, version-labelled subset from the official REST API only after `/status` reports `ChEMBL_37`. It writes the selected source fields to a local JSON snapshot with SHA-256 and retains the release `LICENSE` and `REQUIRED.ATTRIBUTION` files beside it. The importer never silently switches to a later release. The captured subset excludes compound properties, pChEMBL, and ligand-efficiency calculations; the raw records kept by openPharma contain only the selected evidence/provenance fields. The full SQLite dump is not required for this subset.

The initial target seed resolves to 14 human single-protein ChEMBL targets: the requested α1-adrenoceptor group expands into its 1A, 1B, and 1D subtypes, and NET uses the source name “Sodium-dependent noradrenaline transporter.” These are kept as distinct source targets; no subtype equivalence is inferred.

This capture is a local snapshot, not a promise that the unversioned REST endpoint will serve release 37 indefinitely. Preserve the generated snapshot and checksum to repeat the same import later. The API quota is unpublished, so the script uses a small number of sequential filtered queries and backs off on transient failures.

## Official references

- [ChEMBL data licensing and citation](https://chembl.gitbook.io/chembl-interface-documentation/about)
- [ChEMBL FAQ: licensing, commercial calculations, releases, and versioned dumps](https://chembl.gitbook.io/chembl-interface-documentation/frequently-asked-questions/general-questions)
- [ChEMBL 37 release DOI and download formats](https://chembl.gitbook.io/chembl-interface-documentation/downloads)
- [ChEMBL 37 bulk files](https://ftp.ebi.ac.uk/pub/databases/chembl/ChEMBLdb/37/)
- [ChEMBL API reference](https://www.ebi.ac.uk/chembl/api/data/docs)

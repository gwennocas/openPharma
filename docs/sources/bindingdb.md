# BindingDB source review

**Reviewed:** 2026-12-03. **Snapshot reviewed:** the official download page's `202612` files, updated 2026-11-30 (measurements reported there are a dated snapshot, not a claim that those data have been imported).

## License and use

Data curated by BindingDB staff is distributed under [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/). It permits commercial reuse, redistribution, and adaptation when attribution is given and changes are indicated. The [official BindingDB information page](https://bindingdb.org/rwd/bind/info.jsp) states this for staff-curated data. The BindingDB authors' [2024 database paper](https://doi.org/10.1093/nar/gkae1075) clarifies that data curated by ChEMBL and included in BindingDB remains under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/); provenance labels are provided to support that distinction. Do not apply one license to every row merely because it was downloaded from BindingDB.

**Share-alike:** no for BindingDB-staff-curated data under CC BY 4.0. ChEMBL-derived rows do carry share-alike under CC BY-SA 3.0. Attribute BindingDB and name the source snapshot; identify and license ChEMBL-derived rows separately, and record changes.

## Access and files

- **Bulk URL:** [official downloads page](https://bindingdb.org/rwd/bind/chemsearch/marvin/Download.jsp). Dated archive copies are deposited [quarterly with the UC San Diego Library](https://library.ucsd.edu/dc/collection/bb03870458).
- **Snapshot sizes:** latest `202612` full TSV ZIP about **567.34 MB**; 2D SDF ZIP **1.49 GB**; 3D SDF ZIP **3.07 GB**; MySQL dump `202611` **248.74 MB**. TSV/SDF files are the most practical source formats; the whole-data download is updated when new data are added, usually monthly. Archive preservation is quarterly.
- **Formats and identifiers:** one TSV row per binding measurement with ligand SMILES and target/affinity fields; SDF variants include 2D/3D structures; FASTA holds target sequences; SQL dump is available. Reaction Set IDs in the primary TSV map through `BindingDB_rsid_eaids.tsv` to Entry ID + Assay ID, with descriptions in `BindingDB_Assays.tsv`. The site also maps compounds to PubChem CIDs/SIDs and cross-references targets, publications, PDB, and UniProt.
- **API:** RESTful services return XML or JSON according to the [official API page](https://www.bindingdb.org/rwd/bind/BindingDBRESTfulAPI.jsp). No numeric request limit was found on the official API/download pages reviewed. **Pending decision:** confirm the permitted automated request rate with BindingDB before polling its API.

## Risks and pending decisions

- A whole BindingDB download includes rows with different curation provenance and therefore different licensing conditions. Preserve per-record origin labels and do not redistribute source-derived ChEMBL material under CC BY alone.
- The data license does not establish that every linked or third-party record in the download has unrestricted redistribution rights. **Pending decision:** verify provenance and row-level license for each selected subset before redistribution.
- Whether openPharma will make commercial use, redistribute a snapshot, or rely on user-provided downloads is undecided; CC BY 4.0 itself permits commercial reuse, but the included ChEMBL subset has share-alike requirements.

## Import implementation

The `202612` staff-curated TSV was downloaded on 2026-12-04 to ignored local cache and filtered by existing ChEMBL ligand ID plus UniProt target ID. The importer accepts only rows labeled `Curated from the literature by BindingDB`, stores the full source row as a raw record, and stores each supported source measurement separately. The tested subset contains two matched records: metoprolol–ADRB1 (`Kd`, 55 nM; DOI `10.1038/sj.bjp.0706048`, PMID 15655528) and propranolol–ADRB1 (`Kd`, 6.9 nM; same DOI/PMID). Both retain pH and temperature metadata. Neither DOI nor PMID matches a ChEMBL observation for the same compound-target pair in the current seed, so the real snapshot has zero possible-same-measurement links. The importer and synthetic link tests do not invent such a match.

The local raw TSV and SQLite database are not committed or bundled. The fetch/import command pins snapshot `202612`; the accompanying local `ATTRIBUTION.txt` records CC BY 4.0 attribution and the source URL.

## Official references

- [BindingDB license and source information](https://bindingdb.org/rwd/bind/info.jsp)
- [BindingDB downloads, current sizes, update dates, and archive schedule](https://bindingdb.org/rwd/bind/chemsearch/marvin/Download.jsp)
- [BindingDB FAQ: whole database downloads and identifiers](https://www.bindingdb.org/rwd/bind/FAQ2.jsp)
- [BindingDB REST API](https://www.bindingdb.org/rwd/bind/BindingDBRESTfulAPI.jsp)
- [BindingDB 2024 paper: provenance-specific licensing](https://doi.org/10.1093/nar/gkae1075)
- [BindingDB TSV format guide](https://www.bindingdb.org/rwd/bind/chemsearch/marvin/BindingDB-TSV-Format.pdf)

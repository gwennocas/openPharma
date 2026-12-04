# IUPHAR/BPS Guide to PHARMACOLOGY source review

**Reviewed:** 2026-12-03. **Version reviewed:** the downloads page reports files from GtoPdb 2026.3. The page separately lists a full PostgreSQL archive 2026.2 (15 June 2026); this version mismatch is recorded below.

## License and use

GtoPdb applies two licenses: the database is under [Open Data Commons Open Database License 1.0 (ODbL)](https://opendatacommons.org/licenses/odbl/1-0/), and its contents are under [Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0)](https://creativecommons.org/licenses/by-sa/4.0/). Both licenses permit commercial use when their attribution, notice, and share-alike conditions are met. ODbL share-alike concerns a derived database; CC BY-SA applies to the licensed contents. Keep the database and contents obligations visible in any redistributed extraction or adaptation. The [official downloads page](https://www.guidetopharmacology.org/download.jsp) and [API licensing/citation page](https://www.guidetopharmacology.org/webServices.jsp) state the dual licensing and attribution requirements.

**Share-alike:** yes, under both licenses, for the corresponding database and content adaptations. Exact application to a particular openPharma merged database is fact-specific. **Pending decision:** whether openPharma will redistribute GtoPdb data and how to isolate source-specific datasets from the rest of the local database.

Access is separately controlled: since August 2026, users must register; API use requires an API key. Automated bulk downloads also require a key, and commercial organizations need permission and are charged a yearly access fee. The current access policy lists £500 (small), £1,000 (medium), and £2,000 (large) annual tiers. This commercial access regime must be resolved before any automated download or commercial deployment, even though the data licenses permit commercial reuse.

## Access and files

- **Bulk URL:** [downloads and login](https://www.guidetopharmacology.org/download.jsp); scripts use `https://www.guidetopharmacology.org/gtopdb-downloads?file=…` with a `GTP-API-Key` header. Unauthenticated direct file links now return 404.
- **Available formats and approximate sizes:** CSV/TSV targets and families 1.8 MB; ligands 6.6 MB; ligand ID mapping 2.5 MB; ligand SDF 51.1 MB; all ligand-target interactions 7.2 MB. The full PostgreSQL ZIP is listed as 49.9 MB for version 2026.2. RDF files are N3/Turtle. REST API returns JSON.
- **Release cadence:** data files are refreshed on database release cycles; the current page labels the downloadable files 2026.3. No fixed calendar release cadence was found. Older full SQL versions are archived to a limited extent.
- **Identifiers:** internal target, family, ligand, interaction, and reference IDs; mappings to HGNC IDs/symbols and UniProt accessions are provided. Ligands are also provided in SDF with SMILES; interaction/reference records connect ligand-target data to citations.
- **API limit:** approximately **60 requests per minute per user/API key**, as stated by the provider; an API key is required. Download automation must also use the key.

## Risks and pending decisions

- **Commercial authorization pending decision:** contact GtoPdb and obtain permission/API credentials before commercial use; determine whether the annual access fee covers only in-house use or permits distributing an app/data bundle. The access policy says the fee grants a non-exclusive, non-transferable, revocable license and describes in-house use, so redistribution scope is not assumed.
- **Version mismatch pending decision:** selected CSV/TSV files report 2026.3 while the published PostgreSQL dump is 2026.2; confirm a version-consistent snapshot before import.
- **Share-alike interoperability pending decision:** review ODbL 1.0 and CC BY-SA 4.0 against the intended combined database architecture and each separate source license before shipping a merged snapshot.
- Contacting the provider is recommended for technical integrations; automated access now requires registration and credentials.

## Import implementation

`import-iuphar` accepts an authenticated, version-pinned normalized JSON snapshot. Its top-level fields are `release`, optional `released_at`, and `targets`. Each target requires `iuphar_id`, `uniprot_id`, and official `name`; optional fields are `target_type`, `organism`, `family`, `subtype`, `gene_symbol`, `gene_id`, `hgnc_id`, `synonyms`, `endogenous_ligands`, and `affinities`. Endogenous ligand records carry `iuphar_id`, `name`, and optional `relationship_type`. Affinity records carry `source_id`, `compound_id`, `metric`, original `value`, `unit`, `qualifier`, reference identifiers, assay context, and optional interval bounds.

The importer reconciles target identity using UniProt and records source-specific naming and family details. `tools/download_gtopdb.py` can request one official download with the user's own key and save it to the ignored local cache. The release argument labels the file locally, so check the version listed by the provider before use. Preparing the normalized snapshot remains manual. **No GtoPdb data have been imported yet.** Keep keys and local downloads out of version control and release bundles.

## Official references

- [GtoPdb downloads, dual licenses, versions, formats, sizes, and authenticated endpoint](https://www.guidetopharmacology.org/download.jsp)
- [GtoPdb REST API, API key, rate limit, and required citation](https://www.guidetopharmacology.org/webServices.jsp)
- [GtoPdb registration, licensing, and commercial access policy](https://www.guidetopharmacology.org/gtopdbAccessPolicy.jsp)
- [Official notice about registration and download authentication](https://blog.guidetopharmacology.org/)
- [ODbL 1.0 text](https://opendatacommons.org/licenses/odbl/1-0/)
- [CC BY-SA 4.0 legal code](https://creativecommons.org/licenses/by-sa/4.0/legalcode)

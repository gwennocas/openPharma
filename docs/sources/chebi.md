# ChEBI source review

**Reviewed:** 2026-12-04. **Use in T08:** one Norquetiapine chemical-entity record, captured from the ChEBI REST API on 2026-12-04.

## License and use

ChEBI states its data are available under Creative Commons Attribution 4.0 (CC BY 4.0). Commercial reuse and adaptation are allowed with attribution, a license link, and notice of changes. ChEBI says each record is traceable to its source. This review covers the ChEBI record and data produced by ChEBI; it does not transfer rights to third-party sources referenced by the record.

## Access and files

- Public REST API: `https://www.ebi.ac.uk/chebi/backend/api/public/compound/{CHEBI_ID}/`; no authentication is required.
- Bulk download formats include ontology, tabular files, SDF, and database dump. Files are hosted by EMBL-EBI.
- The API exposes ChEBI accession, name, structure, database links, ontology relations, and modification metadata. The tested record was `CHEBI:188278` (Norquetiapine), including InChIKey `JLOAJISUHPIQOX-UHFFFAOYSA-N`.
- No numerical API quota was found in the reviewed official API documentation. The importer uses a small pinned record snapshot, not repeated live requests.

## Limitations

The ChEBI record inspected for Norquetiapine does not itself contain a relation to quetiapine. The compound relationship in T08 therefore uses a separate literature reference and remains distinct from ChEBI's chemical identity record. ChEBI's licensing terms do not establish rights to redistribute the referenced article.

## Official references

- [ChEBI licensing and data provenance](https://www.ebi.ac.uk/chebi/about)
- [ChEBI REST API tools](https://www.ebi.ac.uk/chebi/tools)
- [ChEBI 2.0 downloads](https://www.ebi.ac.uk/chebi/downloads)
- [ChEBI API documentation](https://www.ebi.ac.uk/chebi/backend/api/docs/)
- [ChEBI:188278 Norquetiapine](https://www.ebi.ac.uk/chebi/backend/api/public/compound/CHEBI:188278/)

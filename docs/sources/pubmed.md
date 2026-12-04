# PubMed source review

**Reviewed:** 2026-12-04. **Use in T08:** two publication identifiers supporting compound relationships; only PMID/DOI metadata are stored.

## License and use

PubMed is a discovery and citation service, not a blanket license for the journal content it indexes. NLM explicitly does not claim copyright on abstracts; publishers or authors may. Linked full text has its own terms. openPharma stores only PMID/DOI identifiers and source links for T08, not abstracts or full text. Commercial reuse of the linked article content is not assumed.

## Access and files

- Public records and bulk baseline files are available through PubMed and NCBI E-utilities.
- Use `https://eutils.ncbi.nlm.nih.gov/entrez/eutils/`; NCBI requests the `tool` and `email` parameters.
- Without an API key, stay at or below 3 requests per second. Larger retrievals have timing guidance; this project only uses two individual references.
- PubMed citation data may be updated. The stored PMID/DOI identifies the source record; source publication version and access date are retained in the import snapshot.

## Limitations

Publication identifiers establish a route to the evidence, not redistribution permission for abstracts or full text. Link users to PubMed and respect the license of any publisher or PMC copy independently.

## Official references

- [NCBI policies, copyright notice, and scripting guidelines](https://www.ncbi.nlm.nih.gov/home/about/policies/)
- [PubMed help and copyright explanation](https://pubmed.ncbi.nlm.nih.gov/help/)
- [NCBI E-utilities guidance](https://www.ncbi.nlm.nih.gov/books/NBK25499/)
- [PubMed data downloads](https://pubmed.ncbi.nlm.nih.gov/download/)

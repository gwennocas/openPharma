# Literature discovery sources

Reviewed 2026-12-04. This feature indexes only references already attached to local evidence and can explicitly request bibliographic metadata from a public API.

## PubMed via NCBI E-utilities

- **Access and format:** ESearch/ESummary/EFetch/ELink/ECitMatch provide citation search, summaries, structured PubMed XML/JSON, and linking. Use the documented `eutils.ncbi.nlm.nih.gov` endpoints, include the software `tool` and maintainer `email` parameters, and batch IDs instead of one request per item. NCBI asks software developers to register those values, and requires registration if a block has to be lifted after a policy violation.
- **Rate limit:** no more than 3 requests/second per IP without an API key; up to 10 requests/second by default with a key. NCBI recommends scheduling large jobs off peak and limiting jobs over 100 requests to weekends or 9 p.m.–5 a.m. Eastern on weekdays. The app should use a much lower per-user request rate, request one batch per explicit update, and cache results.
- **Reuse:** there is no signed license requirement for PubMed citation data. NLM requires clear attribution, no implied NLM endorsement, and a visible NCBI disclaimer/copyright notice. NLM states that abstracts are taken from published articles and may be protected by the publishers/authors; NLM does not provide legal advice. Keep identifiers and the existing local evidence relationship by default. Do not persist or redistribute an abstract unless its article-specific rights allow that reuse. This first version stores no abstract.
- **Versioning:** record fetch time and source endpoint/API version when metadata is fetched. NLM publishes annual baseline and daily updates; fetched rows are a cache, not a complete or current PubMed copy.
- **Attribution/notice:** “PubMed, National Library of Medicine (NLM), National Institutes of Health (NIH)” with a link to the official record, plus NCBI's disclaimer/copyright notice.

## Europe PMC REST API

- **Access and format:** public REST endpoints support publication search and article metadata, abstracts, and full-text XML for eligible records. Store the API response's record identifier and retrieved date. Search metadata can include PubMed content, so Europe PMC access does not change underlying copyright.
- **Rate limit:** the reviewed Europe PMC REST documentation does not state a numeric request-per-second quota. Batch requests, keep app traffic low, honor server throttling/retry responses, and check the current service guidance before any bulk job. Do not crawl product pages or use automated bulk retrieval of content outside the official REST/OAI/bulk services. The application only needs small batches of known IDs on an explicit user action.
- **Reuse:** Europe PMC says content comes from publishers/authors and is usually protected by copyright. OA full text has article-specific Creative Commons or similar terms, which are not uniform. Check each article's license before storing or redistributing an abstract/full text. This feature persists citation metadata only when its rights/source are documented and does not persist abstracts or full text.
- **Versioning and citation:** record source name, retrieval date, source record ID, official article URL, and any license value supplied for the record. Credit Europe PMC and the underlying publisher/author as required by the article license.

## Local feature policy

The existing database already carries DOI/PMID identifiers on some observations. The local literature index is built from those IDs and their evidence links; it never fabricates bibliographic fields. If a title, authors, date, journal, publication type, or abstract is missing, it remains missing until metadata is fetched from an official source. The explicit “Update metadata” action fetches only identifiers already in the local database and writes an attributed cache; opening a reference or searching the local index does not contact a remote service. No paywall is bypassed. Abstracts are not cached by this release.

## References

- NLM PubMed and download terms: <https://www.nlm.nih.gov/databases/download.html>.
- PubMed/E-utilities usage guidelines: <https://www.ncbi.nlm.nih.gov/books/NBK25497/> and <https://www.ncbi.nlm.nih.gov/books/NBK25501/>.
- PubMed help and citation exports: <https://pubmed.ncbi.nlm.nih.gov/help/>.
- Europe PMC developer services: <https://dev.europepmc.org/developers>.
- Europe PMC copyright: <https://dev.europepmc.org/Copyright>.
- Europe PMC Open Access subset licensing: <https://dev.europepmc.org/downloads/openaccess>.

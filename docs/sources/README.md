# Reviewed source register

Review date: 2026-12-04. This is an operational summary of the individual source reviews, not legal advice. Terms apply to data and databases separately from openPharma's software. Official license/access pages were rechecked for ChEMBL, BindingDB, GtoPdb, Reactome, RCSB PDB, openFDA, and Europe PMC on this date; per-record and third-party rights remain conditional where noted below.

| Source | Snapshot reviewed | License | Commercial use | Share-alike | Main access constraint |
| --- | --- | --- | --- | --- | --- |
| [ChEMBL](chembl.md) | CHEMBL37, May 2026 | CC BY-SA 3.0 | Permitted by license with attribution; some calculated properties have separate commercial-software caveats | Yes, adapted ChEMBL data under same/compatible terms | 5.4 GB compressed SQLite; API numeric quota not published |
| [BindingDB](bindingdb.md) | 202612, updated 2026-11-30 | CC BY 4.0 for BindingDB-curated data; ChEMBL-derived data remains CC BY-SA 3.0 | Permitted for CC BY 4.0 material; per-row provenance required | No for CC BY 4.0 rows; yes for ChEMBL-derived rows | ~567 MB TSV ZIP; usually monthly file refresh; API quota not published |
| [IUPHAR/BPS Guide to PHARMACOLOGY](iuphar-guide-to-pharmacology.md) | Flat files 2026.3; PostgreSQL dump 2026.2 | ODbL 1.0 database + CC BY-SA 4.0 contents | License permits it, but provider registration, commercial authorization, and annual fee are also required | Yes, database and content obligations apply separately | Registration/API key; ~60 API requests/minute; commercial download authorization |
| [Anvisa DCB](anvisa-dcb.md) | Consolidated list linked by Anvisa, October 2026 update; one reviewed alias | No per-file license statement found; narrow reuse assessment based on Law 14.129/2021, Art. 29 | Narrow public-information name mapping with attribution; full list not redistributed | Not established as a separate license | No API or bulk-access details documented |
| [RCSB PDB](rcsb-pdb.md) | Dated API capture of experimental PDB metadata; coordinate files are streamed separately | CC0 1.0 for PDB archive files and programmatic API data | Permitted; structure-author and RCSB attribution encouraged | No | Search API v2 + batched Data API GraphQL; no published quota |

Other implemented sources have individual reviews: [ChEBI](chebi.md) (CC BY 4.0 for its own data; cited third-party works keep their rights), [PubMed](pubmed.md) (identifiers and links only; article/abstract rights are not assumed), [Europe PMC](literature.md) (metadata may be used for discovery; article rights remain record-specific), [openFDA and DailyMed](pk.md) (openFDA CC0 generally, with third-party exceptions; no blanket DailyMed narrative license), [interaction sources](ddi.md), and [Reactome/IUPHAR signaling](signaling.md) (Reactome data CC0; IUPHAR dual license and authenticated access). Public access is not treated as permission to retain or redistribute every linked record.

## Recommendation

Keep the openPharma **software license separate** from all scientific datasets. **Decision:** the project owner selected Apache-2.0 for project code, for its explicit patent grant; that license does not cover bundled scientific data. For each source snapshot, keep its original license, attribution, version, and provenance attached to the rows/files; do not label a mixed collection with a single license that obscures ChEMBL-derived or GtoPdb material. Offer only source-compatible adapted datasets, and provide source download links where redistribution is not approved.

The software is Apache-2.0 and intended to remain free and open-source. Dataset redistribution remains blocked until the combined source obligations are resolved. ChEMBL-derived BindingDB rows remain separately identifiable. GtoPdb requires an account and API key; commercial access fees/permission apply to commercial organizations. The import/package implementation keeps source attribution and versions but does not by itself grant rights.

## Open questions for the project owner

1. Which source subset, if any, can be shipped as a redistributable data package after source-specific rights review?
2. Does a future public/package release require a paid or negotiated access arrangement for GtoPdb?
3. Are any future third-party visual assets added, and what are their licenses?

## Official sources consulted

- [ChEMBL license and FAQ](https://chembl.gitbook.io/chembl-interface-documentation/frequently-asked-questions/general-questions)
- [ChEMBL releases and formats](https://chembl.gitbook.io/chembl-interface-documentation/downloads)
- [BindingDB license information](https://bindingdb.org/rwd/bind/info.jsp)
- [BindingDB downloads and release sizes](https://bindingdb.org/rwd/bind/chemsearch/marvin/Download.jsp)
- [BindingDB 2024 paper on provenance-specific licensing](https://doi.org/10.1093/nar/gkae1075)
- [GtoPdb download licenses and data files](https://www.guidetopharmacology.org/download.jsp)
- [GtoPdb API and request limits](https://www.guidetopharmacology.org/webServices.jsp)
- [GtoPdb commercial access policy](https://www.guidetopharmacology.org/gtopdbAccessPolicy.jsp)
- [ChEBI license and data provenance](https://www.ebi.ac.uk/chebi/about)
- [ChEBI REST API](https://www.ebi.ac.uk/chebi/tools)
- [PubMed policies and copyright](https://www.ncbi.nlm.nih.gov/home/about/policies/)
- [PubMed E-utilities policy](https://www.ncbi.nlm.nih.gov/books/NBK25499/)
- [Reactome current license agreement](https://reactome.org/license/)
- [RCSB PDB usage policy](https://www.rcsb.org/pages/usage-policy)
- [openFDA terms and data rights](https://open.fda.gov/terms/)
- [Europe PMC copyright and reuse](https://dev.europepmc.org/Copyright)

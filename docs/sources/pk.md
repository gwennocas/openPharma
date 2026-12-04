# Pharmacokinetics source review

Reviewed: 2026-12-04

## Source comparison

| Source | License and redistribution | Format and access | PK coverage and quality | Decision |
|---|---|---|---|---|
| DailyMed / submitted Structured Product Labeling (SPL) | The DailyMed service exposes sponsor-submitted label content, but the pages reviewed do not give a blanket reuse license for every label. Label copyright and redistribution rights may belong to the submitter. | Versioned SPL as XML and PDF; REST API can resolve a label by Set ID and retrieve its history. Periodic and full-release downloads exist; full human prescription archives are split into multi-gigabyte files. | Product-specific label sections may report absorption, distribution, metabolism, elimination, and population context. Content is not uniform and NLM does not review SPL content before publication. | Use as a human-readable source link and for discovery. Do not redistribute raw label text absent a record-specific license. |
| openFDA drug product labeling | openFDA content is generally public domain / CC0, but its terms explicitly exclude certain third-party copyrighted works and say such exceptions are marked. Check the endpoint and record documentation before reuse. For this task, retain extracted facts and source identifiers, not the full label narrative. | JSON API and downloadable zipped JSON; labels are submitted as SPL, reformatted by FDA, and updated weekly. API limits are 1,000 requests/day and 240/minute without a key, and 120,000/day and 240/minute with a free key. Bulk snapshots are versioned by the publisher's update date; a complete refresh requires downloading all current files for the endpoint. | Broad label coverage, but sections, populations, products, and detail vary. openFDA says the label content is submitted by companies, reformatted but not verified, and may not match current approved or distributed labeling. | Preferred candidate source for a small, explicitly scoped snapshot when its applicable license has no third-party warning. Preserve `Set ID`, label version/effective date, product/formulation, and a direct label link. |
| ChEMBL | ChEMBL database is published under CC BY-SA 3.0 Unported; attribution and share-alike obligations apply to redistributed database material. | Versioned database downloads and web services; downloadable data is available in multiple formats. | Contains some ADME assay records, such as CYP inhibition or metabolism assays, but not a uniform label-style pharmacokinetic profile (e.g. half-life, Cmax, or clearance) for each drug. Assay conditions and coverage depend on the source study. | Keep as a supplementary source for source-backed ADME assay observations. Do not treat an assay result as clinical pharmacokinetics or combine it with label data. |
| Europe PMC | Abstracts and metadata have different reuse terms from full text. OA full text is still copyrighted and each article's license governs reuse; the OA subset contains varied licenses. | REST/SOAP/OAI services and documented bulk downloads. Automated retrieval must use those services; bulk downloading other content is prohibited. | Useful for discovering open literature and its bibliographic metadata. PK values must be curated from the individual article and inherit its population, formulation, dose, route, and study conditions. | Use for discovery and references. Import a full-text-derived value only when the article has a compatible explicit license; otherwise retain citation/metadata only. |

## Imported label records

The initial fact-only snapshot uses the following label records returned by the openFDA drug-label endpoint as of snapshot date `2026-12-03`:

| Compound | Set ID | Label version | Effective date | Labeler |
|---|---|---:|---|---|
| Citalopram | `31a18cdf-b0aa-18f5-e054-00144ff8d46c` | 31 | 2026-11-11 | PD-Rx Pharmaceuticals, Inc. |
| Escitalopram | `de803217-6d32-4ef8-afe7-02462f37bf0c` | 3 | 2026-11-12 | American Health Packaging |
| Sertraline hydrochloride | `687ebdc4-6946-454e-8d46-3207488ccf32` | 13 | 2026-11-05 | REMEDYREPACK INC. |
| Quetiapine fumarate | `8df82f5a-aa0e-4f8c-bae1-2f32ede3d7b6` | 20 | 2026-11-27 | Aurobindo Pharma Limited |

The table contains the stable SPL Set ID (`openfda.spl_set_id`); the snapshot also preserves each version-specific SPL document ID (`openfda.spl_id`) separately. DailyMed links use the stable Set ID.

The quetiapine record is product-specific and its reported contexts do not establish a universal profile for all quetiapine products or formulations. The snapshot contains curated facts and record metadata only; it does not retain or redistribute label narrative. The openFDA terms describe a public-domain/CC0 basis while requiring respect for third-party record-level exceptions. The importer does not independently adjudicate copyright; each snapshot refresh must review the endpoint record and applicable terms before reuse.

## References

- [DailyMed SPL resources](https://dailymed.nlm.nih.gov/dailymed/spl-resources.cfm), [DailyMed web services](https://dailymed.nlm.nih.gov/dailymed/app-support-web-services.cfm), and [DailyMed SPL downloads](https://dailymed.nlm.nih.gov/dailymed/spl-resources-all-drug-labels.cfm).
- [openFDA terms](https://open.fda.gov/terms/), [drug labeling endpoint](https://open.fda.gov/apis/drug/label/), [download documentation](https://open.fda.gov/apis/downloads/), and [drug label data license](https://open.fda.gov/data/spl/).
- [ChEMBL](https://www.ebi.ac.uk/chembl/) and [ChEMBL data access](https://www.ebi.ac.uk/training/online/courses/chembl-quick-tour/accessing-chembl-data/).
- [Europe PMC developer resources](https://dev.europepmc.org/developers), [copyright and reuse](https://dev.europepmc.org/Copyright), and [open access subset](https://dev.europepmc.org/downloads/openaccess).

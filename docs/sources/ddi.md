# Drug interaction source review

Reviewed: 2026-12-04

## Source comparison

| Source | License and redistribution | Format and methodology | Coverage and decision |
|---|---|---|---|
| openFDA drug product labeling | openFDA data is generally public domain / CC0. Its terms warn that third-party copyrighted content can be excluded and say those exceptions are marked in relevant dataset documentation. Check the current endpoint and record before every refresh. | Versioned JSON API and bulk snapshots derived from submitted Structured Product Labels (SPLs). FDA says labels are submitted by companies, are unvalidated, and change over time. The API returns sectioned label text and version metadata. | Primary evidence for exact label statements and named clinical coadministrations. Import only small, structured facts; do not retain label narrative. The first snapshot includes two named quetiapine coadministration studies from the 2026-12-03 Aurobindo label record. |
| DailyMed / SPL | DailyMed exposes sponsor-submitted labeling; its service pages do not grant a blanket license for every label narrative. | Versioned label pages, SPL XML, and PDFs, linked by stable SPL Set ID. | Use as a human-readable primary source link. Do not redistribute narrative absent a record-specific license. |
| FDA examples of drugs that interact with CYP enzymes and transporters | U.S. federal information; FDA provides the table on its public website. | FDA-compiled optional table of clinical CYP / transporter roles with definitions of strength based on measured exposure changes for index substrates. The table is explicitly non-comprehensive. | Use to explain source terminology and validate the mechanism label. It is not a pairwise interaction database, so the app does not combine two role rows to generate an interaction. |
| Europe PMC / open literature | Full-text reuse depends on each article's license. Abstract and metadata terms do not license article-derived numeric findings. | Searchable citations and open-access articles with varying licenses. | Retain links and citation metadata for discovery. Import study facts only after an article-level license and methods review; none are used in this first snapshot. |

## Imported observations

Both observations come from the same quetiapine label snapshot. They are directional: the coadministered substance affects quetiapine exposure or clearance. The label supplies dosing schedules and measured pharmacokinetic effects; the application does not calculate a severity category or a dose recommendation.

| Subject | Coadministered drug | Type / mechanism | Evidence | Source-reported result |
|---|---|---|---|---|
| Quetiapine | Ketoconazole | Pharmacokinetic / CYP3A4 inhibition | Clinical coadministration study | Oral clearance decreased 84%; quetiapine AUC increased 6.2-fold. Ketoconazole 200 mg once daily for 4 days; quetiapine 25 mg single dose. |
| Quetiapine | Phenytoin | Pharmacokinetic / CYP3A4 induction | Clinical coadministration study | Quetiapine oral clearance increased 5-fold. Phenytoin 100 mg three times daily; quetiapine 250 mg three times daily. |

The label calls ketoconazole a potent CYP3A4 inhibitor and phenytoin a CYP3A4 inducer. `source_severity` is absent for both observations because the label does not classify their severity. The FDA CYP examples table identifies quetiapine as a sensitive CYP3A substrate, ketoconazole as a strong CYP3A inhibitor, and phenytoin as a strong CYP3A inducer; these role classifications are displayed as source context only and are not used to infer additional pairs.

## Limits

- The first snapshot is deliberately narrow and product-specific. No record for a pair means only that this imported subset contains no match; it does not establish absence of an interaction.
- The imported evidence contains two pharmacokinetic interactions and no pharmacodynamic interaction observations. The model can represent pharmacodynamic effects, additive or antagonistic effects, transporters, pathway competition, theoretical evidence, and in-vitro evidence when an eligible source explicitly reports them.
- No application-generated severity scale, “safe” state, or dose-management instruction is stored or displayed.
- Every refresh must pin a new openFDA release, inspect record-level copyright exceptions, compare label version/effective date and source links, and preserve independent source observations.

## References

- [openFDA drug labeling API](https://open.fda.gov/apis/drug/label/), [SPL dataset](https://open.fda.gov/data/spl/), [openFDA terms](https://open.fda.gov/terms/).
- [DailyMed quetiapine fumarate label, SPL Set ID 8df82f5a-aa0e-4f8c-bae1-2f32ede3d7b6](https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=8df82f5a-aa0e-4f8c-bae1-2f32ede3d7b6).
- [FDA examples of drugs that interact with CYP enzymes and transporter systems](https://www.fda.gov/drugs/drug-interactions-labeling/healthcare-professionals-fdas-examples-drugs-interact-cyp-enzymes-and-transporter-systems).
- [FDA drug interaction labeling guidance](https://www.fda.gov/media/182893/download) (draft, nonbinding, not used as a source of interaction facts).
- [Europe PMC copyright and reuse](https://dev.europepmc.org/Copyright), [open access subset](https://dev.europepmc.org/downloads/openaccess).

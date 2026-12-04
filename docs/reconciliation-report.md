# Compound Reconciliation Report

Generated from the local SQLite database. Identifiers and provenance remain source-specific; no compound rows were automatically fused by a connectivity-block match.

- Distinct BindingDB compounds reconciled by exact ChEMBL ID and full InChIKey: **2**
- Ambiguous connectivity-block groups pending review: **1**

## Explicit source-backed relationships

| Type | Relations |
| --- | ---: |
| enantiomer | 1 |
| metabolite | 1 |
| racemate | 2 |
| salt | 1 |

## Ambiguous candidates

### Connectivity block `VGKDLMBJGBXTGI`

Different full InChIKeys share this connectivity block, but no source-backed relation is recorded. Keep the records separate pending review.

| Compound ID | Name | Full InChIKey |
| --- | --- | --- |
| CHEMBL5221702 | (no source name) | VGKDLMBJGBXTGI-PXAZEXFGSA-N |
| CHEMBL809 | SERTRALINE | VGKDLMBJGBXTGI-SJCJKPOMSA-N |
| CHEMBL252744 | (no source name) | VGKDLMBJGBXTGI-SJKOYZFVSA-N |
| CHEMBL190573 | (no source name) | VGKDLMBJGBXTGI-UHFFFAOYSA-N |
| CHEMBL284994 | (no source name) | VGKDLMBJGBXTGI-YVEFUNNKSA-N |

## Connectivity groups resolved with explicit relations

- `WSEQXVZVJXJVFP`: 3 records; explicit typed relation(s) retained in the database.

This report is a review aid. A shared InChIKey connectivity block is not proof of enantiomerism, salt status, or biological relationship.

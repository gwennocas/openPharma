# ChEMBL 37 starter dataset

`../openpharma-starter.opdata` is a selected adaptation of ChEMBL 37. It contains 590 activity records, 14 human single-protein targets, 10 compounds, 300 assays, and 106 source documents. Source identifiers and study context are retained where supplied by ChEMBL.

The subset was imported from the version-pinned `openpharma_subset.json` snapshot. The app excludes ChEMBL pChEMBL and calculated compound properties from this starter dataset. The resulting ChEMBL-derived data package is licensed under CC BY-SA 3.0. The openPharma application code remains under Apache-2.0.

Attribution requested by ChEMBL: Mendez et al., *Nucleic Acids Research* (2019), DOI [10.1093/nar/gky1075](https://doi.org/10.1093/nar/gky1075). Dataset release: ChEMBL 37, DOI [10.6019/CHEMBL.database.37](https://doi.org/10.6019/CHEMBL.database.37). Source identifiers, release number, and changes must be retained in any redistribution. See `REQUIRED.ATTRIBUTION` and `LICENSE.txt`.

Changes: selected source fields and records were imported into the openPharma schema; provenance was retained; no additional scientific values were inferred.

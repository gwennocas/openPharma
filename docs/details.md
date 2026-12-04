# Compound and target detail queries

`openpharma_core::details` exposes typed compound and target detail queries over the local SQLite database. A compound result includes names, identifiers, synonyms, typed compound relationships with direction and provenance, a paged observation list, and source-backed pharmacokinetic facts. A target result includes identifiers, source-backed aliases and annotations, and a paged list of compound observations.

Observation records retain the source value, bounds, unit, qualifier, metric, assay, species, tissue, conditions, detection method, source kind, normalized value/unit, source name and record ID, DOI/PMID, validity flags, and possible-same-measurement links. Optional values serialize as `null`; they are not filled with zeros.

Pharmacokinetic records retain the analyte, parameter, original value/unit/qualifier, reported context, source, label Set ID/version/effective date, and a direct label URL. The API returns an empty list when no facts were imported; UI gaps are described as not reported in the imported label snapshot, not as zero or evidence of absence.

Observation order is stable by compound name/ID, target name/ID, source name, metric, and observation ID. Page size must be 1–100; offset is zero-based. The response includes total matches, offset, and limit. Missing entity IDs and invalid pagination return typed errors.

Rust DTOs are exported to TypeScript with `ts-rs` into `app/src/lib/types/` when running the core test suite. Tauri commands expose these details to the desktop pages.

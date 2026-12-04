ALTER TABLE observations RENAME TO observations_v1;
DROP INDEX observations_compound_target_idx;
DROP INDEX observations_target_metric_idx;
DROP INDEX observations_reference_idx;
DROP INDEX observations_source_record_idx;

CREATE TABLE observations (
    id INTEGER PRIMARY KEY,
    compound_id TEXT NOT NULL REFERENCES compounds(id),
    target_id TEXT NOT NULL REFERENCES targets(id),
    original_value TEXT,
    original_lower_bound TEXT,
    original_upper_bound TEXT,
    original_unit TEXT,
    qualifier TEXT CHECK (qualifier IS NULL OR length(trim(qualifier)) > 0),
    metric TEXT NOT NULL CHECK (length(trim(metric)) > 0),
    assay_type TEXT,
    species TEXT,
    tissue TEXT,
    conditions TEXT,
    detection_method TEXT,
    source_kind TEXT NOT NULL CHECK (source_kind IN ('experimental', 'clinical', 'in_vitro', 'in_vivo', 'computational', 'predicted', 'regulatory', 'hypothesis', 'application_calculated')),
    normalized_value REAL,
    normalized_unit TEXT,
    reference_id INTEGER REFERENCES literature_references(id),
    source_record_id INTEGER REFERENCES raw_source_records(id),
    data_validity_comment TEXT,
    potential_duplicate INTEGER CHECK (potential_duplicate IS NULL OR potential_duplicate IN (0, 1)),
    activity_comment TEXT,
    source_standard_value TEXT,
    source_standard_units TEXT,
    source_standard_type TEXT,
    source_standard_relation TEXT,
    source_standard_flag INTEGER CHECK (source_standard_flag IS NULL OR source_standard_flag IN (0, 1)),
    CHECK (qualifier IS NULL OR qualifier <> 'interval' OR
        (original_lower_bound IS NOT NULL AND original_upper_bound IS NOT NULL)),
    CHECK ((normalized_value IS NULL AND normalized_unit IS NULL) OR (normalized_value IS NOT NULL AND normalized_unit IS NOT NULL))
) STRICT;

INSERT INTO observations (
    id, compound_id, target_id, original_value, original_lower_bound, original_upper_bound,
    original_unit, qualifier, metric, assay_type, species, tissue, conditions, detection_method,
    source_kind, normalized_value, normalized_unit, reference_id, source_record_id
)
SELECT id, compound_id, target_id, original_value, original_lower_bound, original_upper_bound,
    original_unit, qualifier, metric, assay_type, species, tissue, conditions, detection_method,
    source_kind, normalized_value, normalized_unit, reference_id, source_record_id
FROM observations_v1;

DROP TABLE observations_v1;
CREATE INDEX observations_compound_target_idx ON observations(compound_id, target_id);
CREATE INDEX observations_target_metric_idx ON observations(target_id, metric);
CREATE INDEX observations_reference_idx ON observations(reference_id);
CREATE INDEX observations_source_record_idx ON observations(source_record_id);

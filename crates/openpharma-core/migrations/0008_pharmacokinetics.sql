CREATE TABLE pharmacokinetic_observations (
    id INTEGER PRIMARY KEY,
    compound_id TEXT NOT NULL REFERENCES compounds(id) ON DELETE CASCADE,
    analyte_name TEXT NOT NULL,
    parameter TEXT NOT NULL,
    original_value TEXT NOT NULL,
    original_unit TEXT,
    qualifier TEXT CHECK (qualifier IS NULL OR qualifier IN ('<', '>', '~', '=', 'interval')),
    context_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(context_json)),
    source_record_id INTEGER NOT NULL REFERENCES raw_source_records(id),
    source_record_key TEXT NOT NULL UNIQUE
) STRICT;
CREATE INDEX pharmacokinetic_observations_compound_idx
    ON pharmacokinetic_observations(compound_id, parameter, analyte_name);

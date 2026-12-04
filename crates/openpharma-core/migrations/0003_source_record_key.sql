ALTER TABLE observations ADD COLUMN source_record_key TEXT;
CREATE UNIQUE INDEX observations_source_record_key_idx
    ON observations(source_record_key);

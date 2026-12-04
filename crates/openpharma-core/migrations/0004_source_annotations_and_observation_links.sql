CREATE TABLE target_source_annotations (
    id INTEGER PRIMARY KEY,
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    source_record_id INTEGER NOT NULL REFERENCES raw_source_records(id),
    official_name TEXT,
    family_name TEXT,
    subtype_name TEXT,
    UNIQUE (target_id, source_record_id)
) STRICT;
CREATE INDEX target_source_annotations_target_idx ON target_source_annotations(target_id);

CREATE TABLE target_synonyms (
    id INTEGER PRIMARY KEY,
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    synonym TEXT NOT NULL,
    source_record_id INTEGER REFERENCES raw_source_records(id),
    UNIQUE (target_id, synonym, source_record_id)
) STRICT;
CREATE INDEX target_synonyms_lookup_idx ON target_synonyms(synonym COLLATE NOCASE);

CREATE TABLE target_endogenous_ligands (
    id INTEGER PRIMARY KEY,
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    source_ligand_id TEXT,
    preferred_name TEXT NOT NULL,
    relationship_type TEXT,
    source_record_id INTEGER NOT NULL REFERENCES raw_source_records(id),
    UNIQUE (target_id, source_ligand_id, source_record_id)
) STRICT;

CREATE TABLE observation_relations (
    id INTEGER PRIMARY KEY,
    subject_observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    object_observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL CHECK (relation_type = 'possible_same_measurement'),
    created_by TEXT NOT NULL,
    CHECK (subject_observation_id <> object_observation_id),
    UNIQUE (subject_observation_id, object_observation_id, relation_type)
) STRICT;
CREATE INDEX observation_relations_subject_idx ON observation_relations(subject_observation_id);
CREATE INDEX observation_relations_object_idx ON observation_relations(object_observation_id);

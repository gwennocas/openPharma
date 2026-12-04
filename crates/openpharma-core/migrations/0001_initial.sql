CREATE TABLE compounds (
    id TEXT PRIMARY KEY NOT NULL,
    preferred_name TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
) STRICT;

CREATE TABLE compound_identifiers (
    id INTEGER PRIMARY KEY,
    compound_id TEXT NOT NULL REFERENCES compounds(id) ON DELETE CASCADE,
    namespace TEXT NOT NULL,
    identifier TEXT NOT NULL,
    is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
    UNIQUE (namespace, identifier)
) STRICT;
CREATE INDEX compound_identifiers_compound_idx ON compound_identifiers(compound_id);
CREATE INDEX compound_identifiers_lookup_idx ON compound_identifiers(namespace, identifier);

CREATE TABLE compound_synonyms (
    id INTEGER PRIMARY KEY,
    compound_id TEXT NOT NULL REFERENCES compounds(id) ON DELETE CASCADE,
    synonym TEXT NOT NULL,
    source TEXT,
    language TEXT,
    UNIQUE (compound_id, synonym, source)
) STRICT;
CREATE INDEX compound_synonyms_lookup_idx ON compound_synonyms(synonym COLLATE NOCASE);

CREATE TABLE targets (
    id TEXT PRIMARY KEY NOT NULL,
    preferred_name TEXT,
    target_type TEXT,
    organism TEXT
) STRICT;

CREATE TABLE target_identifiers (
    id INTEGER PRIMARY KEY,
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    namespace TEXT NOT NULL CHECK (namespace IN ('UniProt', 'IUPHAR', 'ChEMBL', 'other')),
    identifier TEXT NOT NULL,
    UNIQUE (namespace, identifier)
) STRICT;
CREATE INDEX target_identifiers_target_idx ON target_identifiers(target_id);

CREATE TABLE genes (
    id TEXT PRIMARY KEY NOT NULL,
    symbol TEXT,
    organism TEXT
) STRICT;

CREATE TABLE gene_identifiers (
    id INTEGER PRIMARY KEY,
    gene_id TEXT NOT NULL REFERENCES genes(id) ON DELETE CASCADE,
    namespace TEXT NOT NULL,
    identifier TEXT NOT NULL,
    UNIQUE (namespace, identifier)
) STRICT;

CREATE TABLE target_genes (
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    gene_id TEXT NOT NULL REFERENCES genes(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL DEFAULT 'encodes',
    PRIMARY KEY (target_id, gene_id, relation_type)
) STRICT;

CREATE TABLE literature_references (
    id INTEGER PRIMARY KEY,
    doi TEXT UNIQUE,
    pmid TEXT UNIQUE,
    title TEXT,
    CHECK (doi IS NOT NULL OR pmid IS NOT NULL)
) STRICT;

CREATE TABLE source_snapshots (
    id INTEGER PRIMARY KEY,
    source_name TEXT NOT NULL,
    source_version TEXT NOT NULL,
    released_at TEXT,
    source_license TEXT,
    source_url TEXT,
    UNIQUE (source_name, source_version)
) STRICT;

CREATE TABLE import_runs (
    id INTEGER PRIMARY KEY,
    snapshot_id INTEGER NOT NULL REFERENCES source_snapshots(id),
    started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at TEXT,
    status TEXT NOT NULL CHECK (status IN ('running', 'completed', 'failed', 'cancelled')),
    software_version TEXT,
    transform_version TEXT,
    records_seen INTEGER CHECK (records_seen IS NULL OR records_seen >= 0),
    records_imported INTEGER CHECK (records_imported IS NULL OR records_imported >= 0),
    error_summary TEXT
) STRICT;

CREATE TABLE raw_source_records (
    id INTEGER PRIMARY KEY,
    import_run_id INTEGER NOT NULL REFERENCES import_runs(id),
    source_record_id TEXT NOT NULL,
    raw_payload TEXT NOT NULL,
    payload_sha256 TEXT,
    UNIQUE (import_run_id, source_record_id)
) STRICT;
CREATE INDEX raw_source_records_run_idx ON raw_source_records(import_run_id);

CREATE TABLE compound_relationships (
    id INTEGER PRIMARY KEY,
    subject_compound_id TEXT NOT NULL REFERENCES compounds(id),
    object_compound_id TEXT NOT NULL REFERENCES compounds(id),
    relationship_type TEXT NOT NULL CHECK (relationship_type IN ('salt', 'parent_form', 'enantiomer', 'racemate', 'prodrug', 'metabolite')),
    direction TEXT NOT NULL DEFAULT 'subject_to_object' CHECK (direction IN ('subject_to_object', 'symmetric')),
    source_record_id INTEGER REFERENCES raw_source_records(id),
    reference_id INTEGER REFERENCES literature_references(id),
    CHECK (subject_compound_id <> object_compound_id),
    UNIQUE (subject_compound_id, object_compound_id, relationship_type, source_record_id)
) STRICT;
CREATE INDEX compound_relationships_subject_idx ON compound_relationships(subject_compound_id, relationship_type);
CREATE INDEX compound_relationships_object_idx ON compound_relationships(object_compound_id, relationship_type);

CREATE TABLE observations (
    id INTEGER PRIMARY KEY,
    compound_id TEXT NOT NULL REFERENCES compounds(id),
    target_id TEXT NOT NULL REFERENCES targets(id),
    original_value TEXT,
    original_lower_bound TEXT,
    original_upper_bound TEXT,
    original_unit TEXT,
    qualifier TEXT CHECK (qualifier IS NULL OR qualifier IN ('<', '>', '~', '=', 'interval')),
    metric TEXT NOT NULL CHECK (metric IN ('Ki', 'Kd', 'IC50', 'EC50', 'AC50', 'Emax', 'kon', 'koff')),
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
    CHECK ((qualifier = 'interval' AND original_lower_bound IS NOT NULL AND original_upper_bound IS NOT NULL)
        OR (qualifier <> 'interval' AND original_value IS NOT NULL)
        OR (qualifier IS NULL AND original_value IS NULL AND original_lower_bound IS NULL AND original_upper_bound IS NULL)),
    CHECK ((normalized_value IS NULL AND normalized_unit IS NULL) OR (normalized_value IS NOT NULL AND normalized_unit IS NOT NULL))
) STRICT;
CREATE INDEX observations_compound_target_idx ON observations(compound_id, target_id);
CREATE INDEX observations_target_metric_idx ON observations(target_id, metric);
CREATE INDEX observations_reference_idx ON observations(reference_id);
CREATE INDEX observations_source_record_idx ON observations(source_record_id);

CREATE TABLE literature_reference_metadata (
    reference_id INTEGER PRIMARY KEY REFERENCES literature_references(id) ON DELETE CASCADE,
    title TEXT,
    authors_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(authors_json) AND json_type(authors_json)='array'),
    publication_year INTEGER,
    journal TEXT,
    volume TEXT,
    issue TEXT,
    pages TEXT,
    publication_types_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(publication_types_json) AND json_type(publication_types_json)='array'),
    source_name TEXT NOT NULL CHECK (source_name='Europe PMC'),
    source_record_id TEXT NOT NULL,
    source_url TEXT NOT NULL,
    source_version TEXT,
    retrieved_at TEXT NOT NULL,
    license TEXT
) STRICT;

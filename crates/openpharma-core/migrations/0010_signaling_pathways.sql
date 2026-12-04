CREATE TABLE signaling_pathways (
    id INTEGER PRIMARY KEY,
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    pathway_key TEXT NOT NULL,
    pathway_name TEXT NOT NULL,
    ligand_name TEXT,
    organism TEXT NOT NULL,
    tissue TEXT,
    context_note TEXT,
    scope_note TEXT NOT NULL,
    source_snapshot_version TEXT NOT NULL,
    UNIQUE (target_id, pathway_key)
) STRICT;

CREATE TABLE signaling_edges (
    id INTEGER PRIMARY KEY,
    pathway_id INTEGER NOT NULL REFERENCES signaling_pathways(id) ON DELETE CASCADE,
    edge_key TEXT NOT NULL UNIQUE,
    ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
    branch TEXT NOT NULL,
    from_entity TEXT NOT NULL,
    to_entity TEXT NOT NULL,
    relation TEXT NOT NULL,
    evidence_type TEXT NOT NULL CHECK (evidence_type IN ('curated_target_annotation', 'curated_pathway_event')),
    tissue TEXT,
    context_note TEXT,
    reference_ids_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(reference_ids_json)),
    source_record_id INTEGER NOT NULL REFERENCES raw_source_records(id) ON DELETE RESTRICT,
    UNIQUE (pathway_id, ordinal, branch)
) STRICT;
CREATE INDEX signaling_edges_pathway_idx ON signaling_edges(pathway_id, ordinal, branch);

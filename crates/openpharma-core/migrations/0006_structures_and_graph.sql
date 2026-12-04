CREATE TABLE target_structures (
    target_id TEXT NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    pdb_id TEXT NOT NULL,
    structure_type TEXT NOT NULL CHECK (structure_type IN ('experimental', 'predicted', 'computational')),
    experimental_method TEXT,
    resolution_angstrom REAL CHECK (resolution_angstrom IS NULL OR resolution_angstrom > 0),
    release_year INTEGER CHECK (release_year IS NULL OR release_year BETWEEN 1900 AND 2200),
    organism TEXT,
    ligand_ids_json TEXT NOT NULL DEFAULT '[]',
    title TEXT,
    source_record_id INTEGER NOT NULL REFERENCES raw_source_records(id),
    PRIMARY KEY (target_id, pdb_id)
) STRICT;
CREATE INDEX target_structures_pdb_idx ON target_structures(pdb_id);

CREATE VIEW graph_edges AS
SELECT 'compound' AS subject_type, o.compound_id AS subject_id,
       'has_observation_for' AS predicate, 'subject_to_object' AS direction,
       'target' AS object_type, o.target_id AS object_id,
       o.source_kind AS source_kind, ss.source_name AS source_name,
       rs.source_record_id AS source_record_id, o.reference_id AS reference_id,
       o.id AS observation_id
FROM observations o
LEFT JOIN raw_source_records rs ON rs.id=o.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
UNION ALL
SELECT 'compound', r.subject_compound_id, r.relationship_type, r.direction,
       'compound', r.object_compound_id, 'curated', ss.source_name,
       rs.source_record_id, r.reference_id, NULL
FROM compound_relationships r
LEFT JOIN raw_source_records rs ON rs.id=r.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
UNION ALL
SELECT 'target', tg.target_id, 'encoded_by', 'subject_to_object',
       'gene', tg.gene_id, 'curated', NULL, NULL, NULL, NULL
FROM target_genes tg
UNION ALL
SELECT 'target', l.target_id, COALESCE(l.relationship_type, 'associated_endogenous_ligand'), 'subject_to_object',
       'external_ligand', COALESCE(l.source_ligand_id, l.preferred_name), 'curated', ss.source_name,
       rs.source_record_id, NULL, NULL
FROM target_endogenous_ligands l
JOIN raw_source_records rs ON rs.id=l.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
UNION ALL
SELECT 'target', s.target_id, 'has_experimental_structure', 'subject_to_object',
       'pdb_structure', s.pdb_id, 'experimental', ss.source_name, rs.source_record_id, NULL, NULL
FROM target_structures s
JOIN raw_source_records rs ON rs.id=s.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
UNION ALL
SELECT 'compound', o.compound_id, 'supported_by_reference', 'subject_to_object',
       'reference', CAST(o.reference_id AS TEXT), o.source_kind, ss.source_name, rs.source_record_id, o.reference_id, o.id
FROM observations o
JOIN literature_references ref ON ref.id=o.reference_id
LEFT JOIN raw_source_records rs ON rs.id=o.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
UNION ALL
SELECT 'target', o.target_id, 'supported_by_reference', 'subject_to_object',
       'reference', CAST(o.reference_id AS TEXT), o.source_kind, ss.source_name, rs.source_record_id, o.reference_id, o.id
FROM observations o
JOIN literature_references ref ON ref.id=o.reference_id
LEFT JOIN raw_source_records rs ON rs.id=o.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
UNION ALL
SELECT 'compound', r.subject_compound_id, 'supported_by_reference', 'subject_to_object',
       'reference', CAST(r.reference_id AS TEXT), 'curated', ss.source_name, rs.source_record_id, r.reference_id, NULL
FROM compound_relationships r
JOIN literature_references ref ON ref.id=r.reference_id
LEFT JOIN raw_source_records rs ON rs.id=r.source_record_id
LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id;

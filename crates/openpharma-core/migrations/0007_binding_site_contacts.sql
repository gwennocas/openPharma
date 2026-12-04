CREATE TABLE binding_site_calculations (
    target_id TEXT NOT NULL,
    pdb_id TEXT NOT NULL,
    ligand_component_id TEXT NOT NULL CHECK (length(ligand_component_id) BETWEEN 1 AND 3),
    ligand_name TEXT,
    cutoff_angstrom REAL NOT NULL CHECK (cutoff_angstrom > 0 AND cutoff_angstrom <= 10),
    calculation_method TEXT NOT NULL,
    coordinates_sha256 TEXT NOT NULL CHECK (length(coordinates_sha256) = 64),
    source_url TEXT NOT NULL,
    calculated_at_utc TEXT NOT NULL,
    contacts_json TEXT NOT NULL CHECK (json_valid(contacts_json)),
    mapping_status TEXT NOT NULL CHECK (mapping_status IN ('matched_exact_identifier', 'pending_identifier_reconciliation')),
    compound_id TEXT REFERENCES compounds(id),
    external_identifiers_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(external_identifiers_json)),
    mapping_note TEXT,
    PRIMARY KEY (target_id, pdb_id, ligand_component_id),
    FOREIGN KEY (target_id, pdb_id) REFERENCES target_structures(target_id, pdb_id) ON DELETE CASCADE,
    CHECK ((mapping_status = 'matched_exact_identifier' AND compound_id IS NOT NULL) OR
           (mapping_status = 'pending_identifier_reconciliation' AND compound_id IS NULL))
) STRICT;

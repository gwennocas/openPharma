CREATE TABLE drug_interaction_observations (
    id INTEGER PRIMARY KEY,
    compound_id TEXT NOT NULL REFERENCES compounds(id) ON DELETE CASCADE,
    interacting_agent_name TEXT NOT NULL,
    interacting_agent_type TEXT NOT NULL CHECK (interacting_agent_type IN ('drug','drug_class','food','other')),
    interaction_type TEXT NOT NULL CHECK (interaction_type IN ('pharmacokinetic','pharmacodynamic')),
    mechanism_type TEXT NOT NULL CHECK (mechanism_type IN ('enzyme_inhibition','enzyme_induction','pathway_competition','transporter','additive','antagonistic','other')),
    mechanism TEXT NOT NULL,
    evidence_type TEXT NOT NULL CHECK (evidence_type IN ('clinical','in_vitro','theoretical','regulatory_label')),
    source_classification TEXT,
    source_severity TEXT,
    observed_effects_json TEXT NOT NULL CHECK (json_valid(observed_effects_json)),
    context_json TEXT NOT NULL CHECK (json_valid(context_json)),
    label_section TEXT NOT NULL,
    source_record_id INTEGER NOT NULL REFERENCES raw_source_records(id) ON DELETE CASCADE,
    source_record_key TEXT NOT NULL UNIQUE
);

CREATE INDEX idx_drug_interactions_compound ON drug_interaction_observations(compound_id,interacting_agent_name);

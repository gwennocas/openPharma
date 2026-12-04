use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::database::Database;

const MAX_PAGE_SIZE: u32 = 100;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DetailError {
    #[error("{entity} not found: {id}")]
    NotFound { entity: &'static str, id: String },
    #[error("page size must be between 1 and {MAX_PAGE_SIZE}")]
    InvalidPageSize,
    #[error("page offset exceeds the supported range")]
    InvalidOffset,
    #[error("database detail query failed: {0}")]
    Database(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct IdentifierDetail {
    pub namespace: String,
    pub identifier: String,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct SynonymDetail {
    pub value: String,
    pub source: Option<String>,
    pub language: Option<String>,
    pub source_record_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct CompoundRelationshipDetail {
    pub related_compound_id: String,
    pub related_compound_name: Option<String>,
    pub is_subject: bool,
    pub relationship_type: String,
    pub direction: String,
    pub source: Option<String>,
    pub source_record_id: Option<String>,
    pub doi: Option<String>,
    pub pmid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct ObservationDetail {
    pub id: i64,
    pub compound_id: String,
    pub compound_name: Option<String>,
    pub target_id: String,
    pub target_name: Option<String>,
    pub original_value: Option<String>,
    pub original_lower_bound: Option<String>,
    pub original_upper_bound: Option<String>,
    pub original_unit: Option<String>,
    pub qualifier: Option<String>,
    pub metric: String,
    pub assay_type: Option<String>,
    pub species: Option<String>,
    pub tissue: Option<String>,
    pub conditions: Option<String>,
    pub detection_method: Option<String>,
    pub source_kind: String,
    pub normalized_value: Option<f64>,
    pub normalized_unit: Option<String>,
    pub source: Option<String>,
    pub source_record_id: Option<String>,
    pub doi: Option<String>,
    pub pmid: Option<String>,
    #[ts(type = "number | null")]
    pub reference_id: Option<i64>,
    pub data_validity_comment: Option<String>,
    pub potential_duplicate: Option<bool>,
    pub activity_comment: Option<String>,
    pub relations: Vec<ObservationRelationDetail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct ObservationRelationDetail {
    pub relation_type: String,
    pub related_observation_id: i64,
    pub related_source: Option<String>,
    pub related_source_record_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct ObservationPage {
    pub items: Vec<ObservationDetail>,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub offset: u64,
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct CompoundDetails {
    pub id: String,
    pub preferred_name: Option<String>,
    pub identifiers: Vec<IdentifierDetail>,
    pub synonyms: Vec<SynonymDetail>,
    pub relationships: Vec<CompoundRelationshipDetail>,
    pub observations: ObservationPage,
    pub pharmacokinetics: Vec<PharmacokineticDetail>,
    pub drug_interactions: Vec<crate::ddi::DrugInteractionDetail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct PharmacokineticDetail {
    pub analyte_name: String,
    pub parameter: String,
    pub original_value: String,
    pub original_unit: Option<String>,
    pub qualifier: Option<String>,
    pub context_json: String,
    pub source: String,
    pub source_record_id: String,
    pub source_url: String,
    pub source_snapshot_version: String,
    pub label_version: Option<String>,
    pub effective_date: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct TargetSourceAnnotationDetail {
    pub official_name: Option<String>,
    pub family_name: Option<String>,
    pub subtype_name: Option<String>,
    pub source: Option<String>,
    pub source_record_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct GeneDetail {
    pub id: String,
    pub symbol: Option<String>,
    pub organism: Option<String>,
    pub identifiers: Vec<IdentifierDetail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct EndogenousLigandDetail {
    pub source_ligand_id: Option<String>,
    pub preferred_name: String,
    pub relationship_type: Option<String>,
    pub source: Option<String>,
    pub source_record_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct TargetStructureDetail {
    pub pdb_id: String,
    pub structure_type: String,
    pub experimental_method: Option<String>,
    pub resolution_angstrom: Option<f64>,
    pub release_year: Option<i32>,
    pub organism: Option<String>,
    pub ligand_ids: Vec<String>,
    pub title: Option<String>,
    pub source_record_id: Option<String>,
    pub binding_sites: Vec<BindingSiteDetail>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct BindingSiteDetail {
    pub ligand_component_id: String,
    pub ligand_name: Option<String>,
    pub cutoff_angstrom: f64,
    pub calculation_method: String,
    pub coordinates_sha256: String,
    pub source_url: String,
    pub calculated_at_utc: String,
    pub contacts: Vec<BindingSiteContact>,
    pub mapping_status: String,
    pub compound_id: Option<String>,
    pub external_identifiers: Vec<ExternalIdentifierDetail>,
    pub mapping_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct ExternalIdentifierDetail {
    pub namespace: String,
    pub identifier: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct BindingSiteContact {
    pub chain: String,
    pub residue_name: String,
    pub residue_number: String,
    pub insertion_code: Option<String>,
    pub minimum_distance_angstrom: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct TargetDetails {
    pub id: String,
    pub preferred_name: Option<String>,
    pub target_type: Option<String>,
    pub organism: Option<String>,
    pub identifiers: Vec<IdentifierDetail>,
    pub synonyms: Vec<SynonymDetail>,
    pub annotations: Vec<TargetSourceAnnotationDetail>,
    pub genes: Vec<GeneDetail>,
    pub endogenous_ligands: Vec<EndogenousLigandDetail>,
    pub signaling_pathways: Vec<crate::signaling::SignalingPathwayDetail>,
    pub structures: Vec<TargetStructureDetail>,
    pub observations: ObservationPage,
}

pub fn get_compound_details(
    database: &Database,
    id: &str,
    offset: u64,
    limit: u32,
) -> Result<CompoundDetails, DetailError> {
    validate_limit(limit)?;
    validate_offset(offset)?;
    let connection = database.connection();
    let compound = connection
        .query_row(
            "SELECT id,preferred_name FROM compounds WHERE id=?1",
            [id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
        )
        .optional()
        .map_err(db_error)?
        .ok_or_else(|| DetailError::NotFound {
            entity: "compound",
            id: id.to_owned(),
        })?;

    let mut identifiers_stmt = connection.prepare("SELECT namespace,identifier,is_primary FROM compound_identifiers WHERE compound_id=?1 ORDER BY is_primary DESC,namespace,identifier").map_err(db_error)?;
    let identifiers = identifiers_stmt
        .query_map([id], |row| {
            Ok(IdentifierDetail {
                namespace: row.get(0)?,
                identifier: row.get(1)?,
                is_primary: row.get::<_, Option<i64>>(2)?.map(|value| value != 0),
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    let mut synonyms_stmt = connection.prepare("SELECT synonym,source,language,NULL FROM compound_synonyms WHERE compound_id=?1 ORDER BY lower(synonym),synonym,source").map_err(db_error)?;
    let synonyms = synonyms_stmt
        .query_map([id], |row| {
            Ok(SynonymDetail {
                value: row.get(0)?,
                source: row.get(1)?,
                language: row.get(2)?,
                source_record_id: row.get(3)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    let mut relationship_stmt = connection.prepare(r#"
        SELECT CASE WHEN r.subject_compound_id=?1 THEN r.object_compound_id ELSE r.subject_compound_id END,
          other.preferred_name,r.subject_compound_id=?1,r.relationship_type,r.direction,ss.source_name,rs.source_record_id,ref.doi,ref.pmid
        FROM compound_relationships r
        JOIN compounds other ON other.id=CASE WHEN r.subject_compound_id=?1 THEN r.object_compound_id ELSE r.subject_compound_id END
        LEFT JOIN raw_source_records rs ON rs.id=r.source_record_id
        LEFT JOIN import_runs ir ON ir.id=rs.import_run_id
        LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        LEFT JOIN literature_references ref ON ref.id=r.reference_id
        WHERE r.subject_compound_id=?1 OR r.object_compound_id=?1
        ORDER BY r.relationship_type,other.id,r.direction
    "#).map_err(db_error)?;
    let relationships = relationship_stmt
        .query_map([id], |row| {
            Ok(CompoundRelationshipDetail {
                related_compound_id: row.get(0)?,
                related_compound_name: row.get(1)?,
                is_subject: row.get(2)?,
                relationship_type: row.get(3)?,
                direction: row.get(4)?,
                source: row.get(5)?,
                source_record_id: row.get(6)?,
                doi: row.get(7)?,
                pmid: row.get(8)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    let mut pharmacokinetics_stmt = connection.prepare(r#"
        SELECT pk.analyte_name,pk.parameter,pk.original_value,pk.original_unit,pk.qualifier,pk.context_json,
            ss.source_name,rs.source_record_id,json_extract(rs.raw_payload,'$.sourceUrl'),ss.source_version,
            json_extract(rs.raw_payload,'$.labelVersion'),json_extract(rs.raw_payload,'$.effectiveDate')
        FROM pharmacokinetic_observations pk
        JOIN raw_source_records rs ON rs.id=pk.source_record_id
        JOIN import_runs ir ON ir.id=rs.import_run_id
        JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        WHERE pk.compound_id=?1
        ORDER BY pk.parameter,pk.analyte_name,rs.source_record_id,pk.source_record_key
    "#).map_err(db_error)?;
    let pharmacokinetics = pharmacokinetics_stmt
        .query_map([id], |row| {
            Ok(PharmacokineticDetail {
                analyte_name: row.get(0)?,
                parameter: row.get(1)?,
                original_value: row.get(2)?,
                original_unit: row.get(3)?,
                qualifier: row.get(4)?,
                context_json: row.get(5)?,
                source: row.get(6)?,
                source_record_id: row.get(7)?,
                source_url: row.get(8)?,
                source_snapshot_version: row.get(9)?,
                label_version: row.get(10)?,
                effective_date: row.get(11)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    Ok(CompoundDetails {
        id: compound.0.clone(),
        preferred_name: compound.1,
        identifiers,
        synonyms,
        relationships,
        observations: observation_page(database, "o.compound_id=?1", id, offset, limit)?,
        pharmacokinetics,
        drug_interactions: crate::ddi::get_compound_interactions(database, id).map_err(db_error)?,
    })
}

pub fn get_target_details(
    database: &Database,
    id: &str,
    offset: u64,
    limit: u32,
) -> Result<TargetDetails, DetailError> {
    validate_limit(limit)?;
    validate_offset(offset)?;
    let connection = database.connection();
    let target = connection
        .query_row(
            "SELECT id,preferred_name,target_type,organism FROM targets WHERE id=?1",
            [id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            },
        )
        .optional()
        .map_err(db_error)?
        .ok_or_else(|| DetailError::NotFound {
            entity: "target",
            id: id.to_owned(),
        })?;

    let mut identifiers_stmt = connection.prepare("SELECT namespace,identifier,NULL FROM target_identifiers WHERE target_id=?1 ORDER BY namespace,identifier").map_err(db_error)?;
    let identifiers = identifiers_stmt
        .query_map([id], |row| {
            Ok(IdentifierDetail {
                namespace: row.get(0)?,
                identifier: row.get(1)?,
                is_primary: row.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut synonyms_stmt = connection.prepare(r#"
        SELECT s.synonym,ss.source_name,NULL,rs.source_record_id
        FROM target_synonyms s LEFT JOIN raw_source_records rs ON rs.id=s.source_record_id
        LEFT JOIN import_runs ir ON ir.id=rs.import_run_id LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        WHERE s.target_id=?1 ORDER BY lower(s.synonym),s.synonym,ss.source_name
    "#).map_err(db_error)?;
    let synonyms = synonyms_stmt
        .query_map([id], |row| {
            Ok(SynonymDetail {
                value: row.get(0)?,
                source: row.get(1)?,
                language: row.get(2)?,
                source_record_id: row.get(3)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut annotations_stmt = connection.prepare(r#"
        SELECT a.official_name,a.family_name,a.subtype_name,ss.source_name,rs.source_record_id
        FROM target_source_annotations a LEFT JOIN raw_source_records rs ON rs.id=a.source_record_id
        LEFT JOIN import_runs ir ON ir.id=rs.import_run_id LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        WHERE a.target_id=?1 ORDER BY ss.source_name,rs.source_record_id
    "#).map_err(db_error)?;
    let annotations = annotations_stmt
        .query_map([id], |row| {
            Ok(TargetSourceAnnotationDetail {
                official_name: row.get(0)?,
                family_name: row.get(1)?,
                subtype_name: row.get(2)?,
                source: row.get(3)?,
                source_record_id: row.get(4)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    let mut genes_stmt = connection.prepare("SELECT g.id,g.symbol,g.organism FROM target_genes tg JOIN genes g ON g.id=tg.gene_id WHERE tg.target_id=?1 ORDER BY g.symbol,g.id").map_err(db_error)?;
    let gene_rows = genes_stmt
        .query_map([id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut genes = Vec::with_capacity(gene_rows.len());
    for (gene_id, symbol, organism) in gene_rows {
        let mut gene_identifiers_stmt = connection.prepare("SELECT namespace,identifier,NULL FROM gene_identifiers WHERE gene_id=?1 ORDER BY namespace,identifier").map_err(db_error)?;
        let identifiers = gene_identifiers_stmt
            .query_map([&gene_id], |row| {
                Ok(IdentifierDetail {
                    namespace: row.get(0)?,
                    identifier: row.get(1)?,
                    is_primary: row.get(2)?,
                })
            })
            .map_err(db_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_error)?;
        genes.push(GeneDetail {
            id: gene_id,
            symbol,
            organism,
            identifiers,
        });
    }
    let mut ligands_stmt = connection.prepare(r#"
        SELECT l.source_ligand_id,l.preferred_name,l.relationship_type,ss.source_name,rs.source_record_id
        FROM target_endogenous_ligands l JOIN raw_source_records rs ON rs.id=l.source_record_id
        LEFT JOIN import_runs ir ON ir.id=rs.import_run_id LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        WHERE l.target_id=?1 ORDER BY lower(l.preferred_name),l.preferred_name,l.source_ligand_id
    "#).map_err(db_error)?;
    let endogenous_ligands = ligands_stmt
        .query_map([id], |row| {
            Ok(EndogenousLigandDetail {
                source_ligand_id: row.get(0)?,
                preferred_name: row.get(1)?,
                relationship_type: row.get(2)?,
                source: row.get(3)?,
                source_record_id: row.get(4)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    let mut structures_stmt = connection.prepare(r#"
        SELECT s.pdb_id,s.structure_type,s.experimental_method,s.resolution_angstrom,s.release_year,s.organism,
               s.ligand_ids_json,s.title,rs.source_record_id
        FROM target_structures s LEFT JOIN raw_source_records rs ON rs.id=s.source_record_id
        WHERE s.target_id=?1 ORDER BY NOT EXISTS(
            SELECT 1 FROM binding_site_calculations b WHERE b.target_id=s.target_id AND b.pdb_id=s.pdb_id
        ),s.resolution_angstrom IS NULL,s.resolution_angstrom,s.release_year DESC,s.pdb_id
    "#).map_err(db_error)?;
    let structure_rows = structures_stmt
        .query_map([id], |row| {
            let ligands: String = row.get(6)?;
            Ok(TargetStructureDetail {
                pdb_id: row.get(0)?,
                structure_type: row.get(1)?,
                experimental_method: row.get(2)?,
                resolution_angstrom: row.get(3)?,
                release_year: row.get(4)?,
                organism: row.get(5)?,
                ligand_ids: serde_json::from_str(&ligands).unwrap_or_default(),
                title: row.get(7)?,
                source_record_id: row.get(8)?,
                binding_sites: Vec::new(),
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut structures = Vec::with_capacity(structure_rows.len());
    for mut structure in structure_rows {
        let mut sites_stmt = connection.prepare("SELECT ligand_component_id,ligand_name,cutoff_angstrom,calculation_method,coordinates_sha256,source_url,calculated_at_utc,contacts_json,mapping_status,compound_id,external_identifiers_json,mapping_note FROM binding_site_calculations WHERE target_id=?1 AND pdb_id=?2 ORDER BY ligand_component_id").map_err(db_error)?;
        structure.binding_sites = sites_stmt
            .query_map(rusqlite::params![id, &structure.pdb_id], |row| {
                let contacts: String = row.get(7)?;
                let external_identifiers: String = row.get(10)?;
                let contacts = parse_binding_site_contacts(&contacts).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        7,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?;
                let external_identifiers: Vec<ExternalIdentifierDetail> =
                    serde_json::from_str(&external_identifiers).map_err(|error| {
                        rusqlite::Error::FromSqlConversionFailure(
                            10,
                            rusqlite::types::Type::Text,
                            Box::new(error),
                        )
                    })?;
                Ok(BindingSiteDetail {
                    ligand_component_id: row.get(0)?,
                    ligand_name: row.get(1)?,
                    cutoff_angstrom: row.get(2)?,
                    calculation_method: row.get(3)?,
                    coordinates_sha256: row.get(4)?,
                    source_url: row.get(5)?,
                    calculated_at_utc: row.get(6)?,
                    contacts,
                    mapping_status: row.get(8)?,
                    compound_id: row.get(9)?,
                    external_identifiers,
                    mapping_note: row.get(11)?,
                })
            })
            .map_err(db_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_error)?;
        structures.push(structure);
    }

    Ok(TargetDetails {
        id: target.0.clone(),
        preferred_name: target.1,
        target_type: target.2,
        organism: target.3,
        identifiers,
        synonyms,
        annotations,
        genes,
        endogenous_ligands,
        structures,
        signaling_pathways: crate::signaling::get_target_signaling(database, id)
            .map_err(db_error)?,
        observations: observation_page(database, "o.target_id=?1", id, offset, limit)?,
    })
}

fn parse_binding_site_contacts(
    serialized: &str,
) -> Result<Vec<BindingSiteContact>, serde_json::Error> {
    let mut value: serde_json::Value = serde_json::from_str(serialized)?;
    if let Some(items) = value.as_array_mut() {
        for item in items {
            if let Some(object) = item.as_object_mut() {
                for (snake, camel) in [
                    ("residue_name", "residueName"),
                    ("residue_number", "residueNumber"),
                    ("insertion_code", "insertionCode"),
                    ("minimum_distance_angstrom", "minimumDistanceAngstrom"),
                ] {
                    if !object.contains_key(camel) {
                        if let Some(value) = object.remove(snake) {
                            object.insert(camel.to_owned(), value);
                        }
                    }
                }
            }
        }
    }
    serde_json::from_value(value)
}

/// Return every observation for a chart and its divergence table.
///
/// The detail pages remain paginated; this query is intentionally separate so a
/// chart never silently drops points that happen to be on another table page.
pub fn get_compound_observations(
    database: &Database,
    id: &str,
) -> Result<Vec<ObservationDetail>, DetailError> {
    ensure_entity(database, "compounds", id, "compound")?;
    all_observations(database, "o.compound_id=?1", id)
}

pub fn get_target_observations(
    database: &Database,
    id: &str,
) -> Result<Vec<ObservationDetail>, DetailError> {
    ensure_entity(database, "targets", id, "target")?;
    all_observations(database, "o.target_id=?1", id)
}

pub fn get_reference_observations(
    database: &Database,
    reference_id: i64,
) -> Result<Vec<ObservationDetail>, DetailError> {
    let exists: bool = database
        .connection()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM literature_references WHERE id=?1)",
            [reference_id],
            |row| row.get(0),
        )
        .map_err(db_error)?;
    if !exists {
        return Err(DetailError::NotFound {
            entity: "reference",
            id: reference_id.to_string(),
        });
    }
    observation_rows(
        database,
        "o.reference_id=?1",
        &reference_id.to_string(),
        None,
    )
}

fn ensure_entity(
    database: &Database,
    table: &str,
    id: &str,
    entity: &'static str,
) -> Result<(), DetailError> {
    let exists: bool = database
        .connection()
        .query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id=?1)"),
            [id],
            |row| row.get(0),
        )
        .map_err(db_error)?;
    if exists {
        Ok(())
    } else {
        Err(DetailError::NotFound {
            entity,
            id: id.to_owned(),
        })
    }
}

fn observation_page(
    database: &Database,
    predicate: &str,
    id: &str,
    offset: u64,
    limit: u32,
) -> Result<ObservationPage, DetailError> {
    let connection = database.connection();
    let count_sql = format!("SELECT COUNT(*) FROM observations o WHERE {predicate}");
    let total: u64 = connection
        .query_row(&count_sql, [id], |row| row.get(0))
        .map_err(db_error)?;
    let items = observation_rows(database, predicate, id, Some((limit, offset)))?;
    Ok(ObservationPage {
        items,
        total,
        offset,
        limit,
    })
}

fn all_observations(
    database: &Database,
    predicate: &str,
    id: &str,
) -> Result<Vec<ObservationDetail>, DetailError> {
    observation_rows(database, predicate, id, None)
}

fn observation_rows(
    database: &Database,
    predicate: &str,
    id: &str,
    pagination: Option<(u32, u64)>,
) -> Result<Vec<ObservationDetail>, DetailError> {
    use rusqlite::types::Value;
    let connection = database.connection();
    let list_sql = format!(
        r#"
        SELECT o.id,o.compound_id,c.preferred_name,o.target_id,t.preferred_name,
          o.original_value,o.original_lower_bound,o.original_upper_bound,o.original_unit,o.qualifier,o.metric,
          o.assay_type,o.species,o.tissue,o.conditions,o.detection_method,o.source_kind,o.normalized_value,o.normalized_unit,
          ss.source_name,rs.source_record_id,ref.doi,ref.pmid,o.data_validity_comment,o.potential_duplicate,o.activity_comment,o.reference_id
        FROM observations o JOIN compounds c ON c.id=o.compound_id JOIN targets t ON t.id=o.target_id
        LEFT JOIN raw_source_records rs ON rs.id=o.source_record_id
        LEFT JOIN import_runs ir ON ir.id=rs.import_run_id LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        LEFT JOIN literature_references ref ON ref.id=o.reference_id
        WHERE {predicate}
        ORDER BY lower(COALESCE(c.preferred_name,c.id)),c.id,lower(COALESCE(t.preferred_name,t.id)),t.id,
          ss.source_name,o.metric,o.id
        {limit_clause}
    "#,
        limit_clause = if pagination.is_some() {
            "LIMIT ?2 OFFSET ?3"
        } else {
            ""
        }
    );
    let mut statement = connection.prepare(&list_sql).map_err(db_error)?;
    let mut values = vec![Value::Text(id.to_owned())];
    if let Some((limit, offset)) = pagination {
        values.push(Value::Integer(i64::from(limit)));
        values.push(Value::Integer(offset as i64));
    }
    let rows = statement
        .query_map(rusqlite::params_from_iter(values), |row| {
            Ok(ObservationDetail {
                id: row.get(0)?,
                compound_id: row.get(1)?,
                compound_name: row.get(2)?,
                target_id: row.get(3)?,
                target_name: row.get(4)?,
                original_value: row.get(5)?,
                original_lower_bound: row.get(6)?,
                original_upper_bound: row.get(7)?,
                original_unit: row.get(8)?,
                qualifier: row.get(9)?,
                metric: row.get(10)?,
                assay_type: row.get(11)?,
                species: row.get(12)?,
                tissue: row.get(13)?,
                conditions: row.get(14)?,
                detection_method: row.get(15)?,
                source_kind: row.get(16)?,
                normalized_value: row.get(17)?,
                normalized_unit: row.get(18)?,
                source: row.get(19)?,
                source_record_id: row.get(20)?,
                doi: row.get(21)?,
                pmid: row.get(22)?,
                data_validity_comment: row.get(23)?,
                potential_duplicate: row.get::<_, Option<i64>>(24)?.map(|value| value != 0),
                activity_comment: row.get(25)?,
                reference_id: row.get(26)?,
                relations: Vec::new(),
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut items = rows;
    for item in &mut items {
        item.relations = observation_relations(database, item.id)?;
    }
    Ok(items)
}

fn observation_relations(
    database: &Database,
    observation_id: i64,
) -> Result<Vec<ObservationRelationDetail>, DetailError> {
    let mut statement = database.connection().prepare(r#"
        SELECT rel.relation_type,other.id,ss.source_name,rs.source_record_id
        FROM observation_relations rel
        JOIN observations other ON other.id=CASE WHEN rel.subject_observation_id=?1 THEN rel.object_observation_id ELSE rel.subject_observation_id END
        LEFT JOIN raw_source_records rs ON rs.id=other.source_record_id
        LEFT JOIN import_runs ir ON ir.id=rs.import_run_id LEFT JOIN source_snapshots ss ON ss.id=ir.snapshot_id
        WHERE rel.subject_observation_id=?1 OR rel.object_observation_id=?1 ORDER BY other.id
    "#).map_err(db_error)?;
    statement
        .query_map([observation_id], |row| {
            Ok(ObservationRelationDetail {
                relation_type: row.get(0)?,
                related_observation_id: row.get(1)?,
                related_source: row.get(2)?,
                related_source_record_id: row.get(3)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)
}

fn validate_limit(limit: u32) -> Result<(), DetailError> {
    if limit == 0 || limit > MAX_PAGE_SIZE {
        Err(DetailError::InvalidPageSize)
    } else {
        Ok(())
    }
}

fn validate_offset(offset: u64) -> Result<(), DetailError> {
    if offset > i64::MAX as u64 {
        Err(DetailError::InvalidOffset)
    } else {
        Ok(())
    }
}

fn db_error(error: rusqlite::Error) -> DetailError {
    DetailError::Database(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use rusqlite::params;

    fn base() -> Database {
        let mut db = Database::open_in_memory().unwrap();
        db.connection_mut()
            .execute(
                "INSERT INTO compounds(id,preferred_name) VALUES('C1','Quetiapine'),('C2','Other')",
                [],
            )
            .unwrap();
        db.connection_mut().execute("INSERT INTO targets(id,preferred_name) VALUES('T1','Histamine H1 receptor'),('T2','5-HT2A receptor')", []).unwrap();
        db
    }

    fn add_source_observation(
        db: &mut Database,
        source: &str,
        source_id: &str,
        compound: &str,
        target: &str,
        value: Option<&str>,
    ) -> i64 {
        let c = db.connection_mut();
        c.execute(
            "INSERT INTO source_snapshots(source_name,source_version) VALUES(?1,?2)",
            params![source, source_id],
        )
        .unwrap();
        let snapshot_id = c.last_insert_rowid();
        c.execute(
            "INSERT INTO import_runs(snapshot_id,status) VALUES(?1,'completed')",
            [snapshot_id],
        )
        .unwrap();
        let run_id = c.last_insert_rowid();
        c.execute("INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload) VALUES(?1,?2,'{}')", params![run_id,source_id]).unwrap();
        let record_id = c.last_insert_rowid();
        c.execute("INSERT INTO observations(compound_id,target_id,original_value,original_unit,qualifier,metric,source_kind,source_record_id) VALUES(?1,?2,?3,'nM','<','Ki','experimental',?4)", params![compound,target,value,record_id]).unwrap();
        c.last_insert_rowid()
    }

    fn add_structure(db: &mut Database, pdb_id: &str, resolution: f64, ligand_ids: &str) {
        let c = db.connection_mut();
        c.execute(
            "INSERT INTO source_snapshots(source_name,source_version) VALUES('RCSB PDB',?1)",
            [pdb_id],
        )
        .unwrap();
        let snapshot_id = c.last_insert_rowid();
        c.execute(
            "INSERT INTO import_runs(snapshot_id,status) VALUES(?1,'completed')",
            [snapshot_id],
        )
        .unwrap();
        let run_id = c.last_insert_rowid();
        c.execute("INSERT INTO raw_source_records(import_run_id,source_record_id,raw_payload) VALUES(?1,?2,'{}')", params![run_id,pdb_id]).unwrap();
        let record_id = c.last_insert_rowid();
        c.execute("INSERT INTO target_structures(target_id,pdb_id,structure_type,resolution_angstrom,organism,ligand_ids_json,source_record_id) VALUES('T1',?1,'experimental',?2,'Homo sapiens',?3,?4)", params![pdb_id,resolution,ligand_ids,record_id]).unwrap();
    }

    #[test]
    fn target_details_prioritize_analyzed_ligand_site_over_resolution_only() {
        let mut db = base();
        add_structure(&mut db, "1ABC", 2.0, "[\"CA\"]");
        add_structure(&mut db, "2DEF", 3.1, "[\"8NU\"]");
        db.connection_mut().execute("INSERT INTO binding_site_calculations(target_id,pdb_id,ligand_component_id,cutoff_angstrom,calculation_method,coordinates_sha256,source_url,calculated_at_utc,contacts_json,mapping_status) VALUES('T1','2DEF','8NU',4.0,'minimum heavy-atom distance','aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa','https://files.rcsb.org/download/2DEF.pdb','2026-12-04T00:00:00+00:00','[{\"chain\":\"A\",\"residue_name\":\"ASP\",\"residue_number\":\"114\",\"insertion_code\":null,\"minimum_distance_angstrom\":2.69}]','pending_identifier_reconciliation')", []).unwrap();
        let site_count: i64 = db.connection().query_row("SELECT COUNT(*) FROM binding_site_calculations WHERE target_id='T1' AND pdb_id='2DEF'", [], |row| row.get(0)).unwrap();
        assert_eq!(site_count, 1);
        let target = get_target_details(&db, "T1", 0, 20).unwrap();
        assert_eq!(target.structures[0].pdb_id, "2DEF");
        assert_eq!(
            target.structures[0].binding_sites[0].contacts[0].residue_name,
            "ASP"
        );
    }

    #[test]
    fn empty_compound_and_target_results_are_typed_and_absent_values_stay_null() {
        let mut db = base();
        let compound = get_compound_details(&db, "C1", 0, 20).unwrap();
        assert_eq!(compound.observations.total, 0);
        assert!(compound.observations.items.is_empty());
        let target = get_target_details(&db, "T2", 0, 20).unwrap();
        assert_eq!(target.observations.total, 0);
        assert_eq!(target.organism, None);
        let id = add_source_observation(&mut db, "ChEMBL", "CHEMBL_ACTIVITY:1", "C1", "T1", None);
        let result = get_compound_details(&db, "C1", 0, 20).unwrap();
        assert_eq!(result.observations.items[0].id, id);
        assert_eq!(result.observations.items[0].original_value, None);
        assert_eq!(
            result.observations.items[0].original_unit.as_deref(),
            Some("nM")
        );
        assert_eq!(
            result.observations.items[0].source_record_id.as_deref(),
            Some("CHEMBL_ACTIVITY:1")
        );
    }

    #[test]
    fn observations_retain_both_sources_relations_and_deterministic_pagination() {
        let mut db = base();
        let first = add_source_observation(&mut db, "ChEMBL", "activity-1", "C1", "T1", Some("12"));
        let second =
            add_source_observation(&mut db, "BindingDB", "article-2", "C1", "T1", Some("15"));
        db.connection_mut().execute("INSERT INTO observation_relations(subject_observation_id,object_observation_id,relation_type,created_by) VALUES(?1,?2,'possible_same_measurement','fixture')", params![first,second]).unwrap();
        add_source_observation(&mut db, "ChEMBL", "activity-3", "C1", "T1", Some("20"));
        let page = get_compound_details(&db, "C1", 0, 2).unwrap().observations;
        assert_eq!(page.total, 3);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].source.as_deref(), Some("BindingDB"));
        assert_eq!(page.items[1].source.as_deref(), Some("ChEMBL"));
        assert_eq!(
            page.items.iter().map(|item| item.id).collect::<Vec<_>>(),
            vec![second, first]
        );
        assert_eq!(page.items[0].relations[0].related_observation_id, first);
        let next = get_target_details(&db, "T1", 1, 1).unwrap().observations;
        assert_eq!(next.offset, 1);
        assert_eq!(next.items.len(), 1);
        assert_eq!(next.items[0].id, first);
    }

    #[test]
    fn details_validate_ids_and_page_size() {
        let db = base();
        assert!(matches!(
            get_compound_details(&db, "missing", 0, 10),
            Err(DetailError::NotFound { .. })
        ));
        assert_eq!(
            get_target_details(&db, "T1", 0, 0).unwrap_err(),
            DetailError::InvalidPageSize
        );
        assert_eq!(
            get_target_details(&db, "T1", u64::MAX, 1).unwrap_err(),
            DetailError::InvalidOffset
        );
    }

    #[test]
    fn chart_observations_include_all_pages_and_preserve_missing_values_and_qualifiers() {
        let mut db = base();
        for index in 0..105 {
            let value = if index == 104 { None } else { Some("10") };
            add_source_observation(&mut db, "ChEMBL", &format!("A{index}"), "C1", "T1", value);
        }
        let observations = get_compound_observations(&db, "C1").unwrap();
        assert_eq!(observations.len(), 105);
        assert_eq!(observations.last().unwrap().original_value, None);
        assert_eq!(observations[0].qualifier.as_deref(), Some("<"));
        assert_eq!(get_target_observations(&db, "T1").unwrap().len(), 105);
        assert!(matches!(
            get_compound_observations(&db, "missing"),
            Err(DetailError::NotFound {
                entity: "compound",
                ..
            })
        ));
    }

    #[test]
    fn compound_relationship_details_preserve_type_direction_and_linked_record() {
        let db = base();
        db.connection().execute("INSERT INTO compound_relationships(subject_compound_id,object_compound_id,relationship_type,direction) VALUES('C1','C2','salt','subject_to_object')", []).unwrap();
        let subject = get_compound_details(&db, "C1", 0, 10).unwrap();
        assert_eq!(subject.relationships[0].relationship_type, "salt");
        assert!(subject.relationships[0].is_subject);
        assert_eq!(subject.relationships[0].related_compound_id, "C2");
        assert_eq!(
            subject.relationships[0].related_compound_name.as_deref(),
            Some("Other")
        );
        let object = get_compound_details(&db, "C2", 0, 10).unwrap();
        assert!(!object.relationships[0].is_subject);
        assert_eq!(object.relationships[0].direction, "subject_to_object");
    }
}

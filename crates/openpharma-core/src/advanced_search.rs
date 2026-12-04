use std::str::FromStr;

use rusqlite::params;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{database::Database, units::ConcentrationUnit};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct StructureCandidate {
    pub compound_id: String,
    pub compound_name: Option<String>,
    pub smiles: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct AffinityTarget {
    pub id: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct AdvancedSearchCatalog {
    pub structures: Vec<StructureCandidate>,
    pub targets: Vec<AffinityTarget>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct AdvancedAffinityMatch {
    #[ts(type = "number")]
    pub observation_id: i64,
    pub compound_id: String,
    pub compound_name: Option<String>,
    pub target_id: String,
    pub target_name: Option<String>,
    pub metric: String,
    pub qualifier: Option<String>,
    pub original_value: Option<String>,
    pub lower_bound: Option<String>,
    pub upper_bound: Option<String>,
    pub original_unit: Option<String>,
    pub value_nanomolar: Option<f64>,
    pub assay_type: Option<String>,
    pub species: Option<String>,
    pub source_kind: String,
    #[ts(type = "number | null")]
    pub source_record_id: Option<i64>,
}

#[derive(Debug, Error, PartialEq)]
pub enum AdvancedSearchError {
    #[error("target not found: {0}")]
    TargetNotFound(String),
    #[error("cutoff must be a finite number greater than zero")]
    InvalidCutoff,
    #[error("metric must be Ki, Kd, IC50, EC50, or AC50")]
    InvalidMetric,
    #[error("advanced search query failed: {0}")]
    Database(String),
}

pub fn get_catalog(database: &Database) -> Result<AdvancedSearchCatalog, AdvancedSearchError> {
    let connection = database.connection();
    let mut structure_statement = connection
        .prepare("SELECT c.id,c.preferred_name,ci.identifier FROM compounds c JOIN compound_identifiers ci ON ci.compound_id=c.id WHERE lower(ci.namespace)='smiles' AND trim(ci.identifier)<>'' ORDER BY lower(COALESCE(c.preferred_name,c.id)),c.id,ci.identifier")
        .map_err(db_error)?;
    let structures = structure_statement
        .query_map([], |row| {
            Ok(StructureCandidate {
                compound_id: row.get(0)?,
                compound_name: row.get(1)?,
                smiles: row.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;

    let mut target_statement = connection
        .prepare("SELECT DISTINCT t.id,t.preferred_name FROM targets t JOIN observations o ON o.target_id=t.id ORDER BY lower(COALESCE(t.preferred_name,t.id)),t.id")
        .map_err(db_error)?;
    let targets = target_statement
        .query_map([], |row| {
            Ok(AffinityTarget {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    Ok(AdvancedSearchCatalog {
        structures,
        targets,
    })
}

/// Return evidence rows whose *individual reported observation* satisfies a strict below-cutoff rule.
/// Original values, units, and qualifiers are retained; unit conversion is used only to evaluate this query.
pub fn affinity_below_cutoff(
    database: &Database,
    target_id: &str,
    metric: &str,
    cutoff_nanomolar: f64,
) -> Result<Vec<AdvancedAffinityMatch>, AdvancedSearchError> {
    if !cutoff_nanomolar.is_finite() || cutoff_nanomolar <= 0.0 {
        return Err(AdvancedSearchError::InvalidCutoff);
    }
    if !matches!(metric, "Ki" | "Kd" | "IC50" | "EC50" | "AC50") {
        return Err(AdvancedSearchError::InvalidMetric);
    }
    let target_exists: bool = database
        .connection()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM targets WHERE id=?1)",
            [target_id],
            |row| row.get(0),
        )
        .map_err(db_error)?;
    if !target_exists {
        return Err(AdvancedSearchError::TargetNotFound(target_id.to_owned()));
    }

    let mut statement = database.connection().prepare(r#"
        SELECT o.id,o.compound_id,c.preferred_name,o.target_id,t.preferred_name,o.metric,o.qualifier,
               o.original_value,o.original_lower_bound,o.original_upper_bound,o.original_unit,o.assay_type,o.species,
               o.source_kind,o.source_record_id
        FROM observations o JOIN compounds c ON c.id=o.compound_id JOIN targets t ON t.id=o.target_id
        WHERE o.target_id=?1 AND o.metric=?2
        ORDER BY lower(COALESCE(c.preferred_name,c.id)),c.id,o.id
    "#).map_err(db_error)?;
    let rows = statement
        .query_map(params![target_id, metric], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, Option<String>>(9)?,
                row.get::<_, Option<String>>(10)?,
                row.get::<_, Option<String>>(11)?,
                row.get::<_, Option<String>>(12)?,
                row.get::<_, String>(13)?,
                row.get::<_, Option<i64>>(14)?,
            ))
        })
        .map_err(db_error)?;
    let mut matches = Vec::new();
    for row in rows {
        let (
            id,
            compound_id,
            compound_name,
            target_id,
            target_name,
            metric,
            qualifier,
            value,
            lower,
            upper,
            unit,
            assay_type,
            species,
            source_kind,
            source_record_id,
        ) = row.map_err(db_error)?;
        let value_nanomolar = below_cutoff_nanomolar(
            qualifier.as_deref(),
            value.as_deref(),
            lower.as_deref(),
            upper.as_deref(),
            unit.as_deref(),
            cutoff_nanomolar,
        );
        if let Some(value_nanomolar) = value_nanomolar {
            matches.push(AdvancedAffinityMatch {
                observation_id: id,
                compound_id,
                compound_name,
                target_id,
                target_name,
                metric,
                qualifier,
                original_value: value,
                lower_bound: lower,
                upper_bound: upper,
                original_unit: unit,
                value_nanomolar: Some(value_nanomolar),
                assay_type,
                species,
                source_kind,
                source_record_id,
            });
        }
    }
    Ok(matches)
}

fn below_cutoff_nanomolar(
    qualifier: Option<&str>,
    value: Option<&str>,
    lower: Option<&str>,
    upper: Option<&str>,
    unit: Option<&str>,
    cutoff: f64,
) -> Option<f64> {
    let qualifier = qualifier?;
    let unit = ConcentrationUnit::from_str(unit?).ok()?;
    let factor = match unit {
        ConcentrationUnit::Molar => 1e9,
        ConcentrationUnit::Millimolar => 1e6,
        ConcentrationUnit::Micromolar => 1e3,
        ConcentrationUnit::Nanomolar => 1.0,
        ConcentrationUnit::Picomolar => 1e-3,
        ConcentrationUnit::Femtomolar => 1e-6,
    };
    match qualifier {
        "<" => {
            let bound = value?.trim().parse::<f64>().ok()? * factor;
            (bound.is_finite() && bound > 0.0 && bound <= cutoff).then_some(bound)
        }
        "=" => {
            let exact_value = value?.trim().parse::<f64>().ok()? * factor;
            (exact_value.is_finite() && exact_value > 0.0 && exact_value < cutoff)
                .then_some(exact_value)
        }
        "interval" => {
            let low = lower?.trim().parse::<f64>().ok()? * factor;
            let high = upper?.trim().parse::<f64>().ok()? * factor;
            (low.is_finite() && high.is_finite() && low > 0.0 && low <= high && high < cutoff)
                .then_some(high)
        }
        // Greater-than results cannot establish a value below the cutoff. Approximate and unqualified
        // values are not treated as strict bounds.
        ">" | "~" => None,
        _ => None,
    }
}

fn db_error(error: rusqlite::Error) -> AdvancedSearchError {
    AdvancedSearchError::Database(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    fn fixture() -> Database {
        let mut db = Database::open_in_memory().unwrap();
        let c = db.connection_mut();
        c.execute("INSERT INTO compounds(id,preferred_name) VALUES('C1','Query Drug'),('C2','Other Drug')",[]).unwrap();
        c.execute("INSERT INTO compound_identifiers(compound_id,namespace,identifier) VALUES('C1','SMILES','CCO'),('C2','SMILES','c1ccccc1')",[]).unwrap();
        c.execute(
            "INSERT INTO targets(id,preferred_name) VALUES('T1','Histamine H1 receptor')",
            [],
        )
        .unwrap();
        let cases = [
            ("<", Some("10"), None, None, Some("nM")),
            ("<", Some("10.01"), None, None, Some("nM")),
            ("=", Some("9.9"), None, None, Some("nM")),
            ("=", Some("10"), None, None, Some("nM")),
            ("=", Some("0"), None, None, Some("nM")),
            ("=", Some("-1"), None, None, Some("nM")),
            (">", Some("1"), None, None, Some("nM")),
            ("~", Some("2"), None, None, Some("nM")),
            ("interval", None, Some("1"), Some("9.9"), Some("nM")),
            ("interval", None, Some("1"), Some("10"), Some("nM")),
            ("=", Some("0.02"), None, None, Some("uM")),
            ("=", Some("1"), None, None, Some("unknown")),
        ];
        for (qualifier, value, lower, upper, unit) in cases {
            c.execute("INSERT INTO observations(compound_id,target_id,metric,source_kind,qualifier,original_value,original_lower_bound,original_upper_bound,original_unit) VALUES('C1','T1','Ki','experimental',?1,?2,?3,?4,?5)",params![qualifier,value,lower,upper,unit]).unwrap();
        }
        db
    }

    #[test]
    fn structure_library_contains_only_sourced_smiles_and_target_catalog_is_deterministic() {
        let db = fixture();
        let catalog = get_catalog(&db).unwrap();
        assert_eq!(catalog.structures.len(), 2);
        assert_eq!(catalog.structures[0].smiles, "c1ccccc1");
        assert_eq!(catalog.structures[1].smiles, "CCO");
        assert_eq!(
            catalog.targets[0].name.as_deref(),
            Some("Histamine H1 receptor")
        );
    }

    #[test]
    fn affinity_filter_respects_each_qualifier_and_only_uses_supported_units() {
        let db = fixture();
        let found = affinity_below_cutoff(&db, "T1", "Ki", 10.0).unwrap();
        assert_eq!(found.len(), 3);
        assert_eq!(
            found
                .iter()
                .map(|row| row.qualifier.as_deref().unwrap())
                .collect::<Vec<_>>(),
            vec!["<", "=", "interval"]
        );
        assert_eq!(found[0].value_nanomolar, Some(10.0));
        assert_eq!(found[1].value_nanomolar, Some(9.9));
        assert_eq!(found[2].value_nanomolar, Some(9.9));
        assert_eq!(found[0].source_kind, "experimental");
        assert_eq!(found[0].source_record_id, None);
        assert!(matches!(
            affinity_below_cutoff(&db, "T1", "Emax", 10.0),
            Err(AdvancedSearchError::InvalidMetric)
        ));
        assert!(matches!(
            affinity_below_cutoff(&db, "T1", "Ki", 0.0),
            Err(AdvancedSearchError::InvalidCutoff)
        ));
        assert!(matches!(
            affinity_below_cutoff(&db, "missing", "Ki", 10.0),
            Err(AdvancedSearchError::TargetNotFound(_))
        ));
    }
}

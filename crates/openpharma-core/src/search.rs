use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::database::Database;

const MAX_QUERY_CHARS: usize = 200;
const MAX_RESULTS: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchEntityType {
    Compound,
    Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchField {
    PreferredName,
    Synonym,
    Identifier,
    GeneSymbol,
    GeneIdentifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchMatchKind {
    ExactIdentifier,
    ExactGeneIdentifier,
    ExactGeneSymbol,
    ExactPreferredName,
    ExactSynonym,
    PrefixIdentifier,
    PrefixGeneIdentifier,
    PrefixGeneSymbol,
    PrefixPreferredName,
    PrefixSynonym,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchResult {
    pub entity_type: SearchEntityType,
    pub id: String,
    pub name: String,
    pub matched_field: SearchField,
    pub matched_text: String,
    pub match_kind: SearchMatchKind,
    pub sort_rank: u8,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SearchError {
    #[error("search query is empty")]
    EmptyQuery,
    #[error("search query exceeds {MAX_QUERY_CHARS} characters")]
    TooLong,
    #[error("search query contains a control character")]
    ControlCharacter,
    #[error("search query must contain at least one searchable character")]
    NoSearchableCharacters,
    #[error("database search failed: {0}")]
    Database(String),
}

/// Searches indexed names, synonyms, external identifiers and gene names.
/// Exact matches precede prefixes; within a rank, normalized display name,
/// entity type, and source identifier provide stable tie-breaks.
pub fn search(database: &Database, query: &str) -> Result<Vec<SearchResult>, SearchError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(SearchError::EmptyQuery);
    }
    if query.chars().count() > MAX_QUERY_CHARS {
        return Err(SearchError::TooLong);
    }
    if query.chars().any(char::is_control) {
        return Err(SearchError::ControlCharacter);
    }
    let normalized_query = normalize(query);
    if !normalized_query.chars().any(char::is_alphanumeric) {
        return Err(SearchError::NoSearchableCharacters);
    }

    let fts_query = format!("\"{}\"*", query.replace('"', "\"\""));
    let mut statement = database.connection().prepare(
        "SELECT d.entity_type,d.entity_id,COALESCE(c.preferred_name,t.preferred_name,d.entity_id),d.field,d.value
         FROM search_fts f JOIN search_documents d ON d.id=f.rowid
         LEFT JOIN compounds c ON d.entity_type='compound' AND c.id=d.entity_id
         LEFT JOIN targets t ON d.entity_type='target' AND t.id=d.entity_id
         WHERE search_fts MATCH ?1",
    ).map_err(db_error)?;
    let rows = statement
        .query_map([fts_query], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(db_error)?;

    let mut best: HashMap<(String, String), SearchResult> = HashMap::new();
    for row in rows {
        let (entity_type, id, name, field, value) = row.map_err(db_error)?;
        let value_normalized = normalize(&value);
        if !value_normalized.starts_with(&normalized_query) {
            continue;
        }
        let Some((field, match_kind, rank)) =
            classify(&entity_type, &field, &value_normalized, &normalized_query)
        else {
            continue;
        };
        let result = SearchResult {
            entity_type: if entity_type == "compound" {
                SearchEntityType::Compound
            } else {
                SearchEntityType::Target
            },
            id: id.clone(),
            name,
            matched_field: field,
            matched_text: value,
            match_kind,
            sort_rank: rank,
        };
        let key = (entity_type, id);
        if best.get(&key).is_none_or(|existing| {
            result.sort_rank < existing.sort_rank
                || (result.sort_rank == existing.sort_rank
                    && result.matched_text < existing.matched_text)
        }) {
            best.insert(key, result);
        }
    }
    let mut results: Vec<_> = best.into_values().collect();
    results.sort_by(|a, b| {
        a.sort_rank
            .cmp(&b.sort_rank)
            .then_with(|| normalize(&a.name).cmp(&normalize(&b.name)))
            .then_with(|| entity_rank(a.entity_type).cmp(&entity_rank(b.entity_type)))
            .then_with(|| a.id.cmp(&b.id))
    });
    results.truncate(MAX_RESULTS);
    Ok(results)
}

fn classify(
    entity: &str,
    field: &str,
    value: &str,
    query: &str,
) -> Option<(SearchField, SearchMatchKind, u8)> {
    let exact = value == query;
    let (field, exact_kind, prefix_kind, exact_rank, prefix_rank) = match (entity, field) {
        ("target", "geneIdentifier") => (
            SearchField::GeneIdentifier,
            SearchMatchKind::ExactGeneIdentifier,
            SearchMatchKind::PrefixGeneIdentifier,
            0,
            4,
        ),
        (_, "identifier") => (
            SearchField::Identifier,
            SearchMatchKind::ExactIdentifier,
            SearchMatchKind::PrefixIdentifier,
            0,
            4,
        ),
        ("target", "geneSymbol") => (
            SearchField::GeneSymbol,
            SearchMatchKind::ExactGeneSymbol,
            SearchMatchKind::PrefixGeneSymbol,
            1,
            5,
        ),
        (_, "preferredName") => (
            SearchField::PreferredName,
            SearchMatchKind::ExactPreferredName,
            SearchMatchKind::PrefixPreferredName,
            2,
            6,
        ),
        (_, "synonym") => (
            SearchField::Synonym,
            SearchMatchKind::ExactSynonym,
            SearchMatchKind::PrefixSynonym,
            3,
            7,
        ),
        _ => return None,
    };
    Some((
        field,
        if exact { exact_kind } else { prefix_kind },
        if exact { exact_rank } else { prefix_rank },
    ))
}

fn normalize(value: &str) -> String {
    value
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .flat_map(char::to_lowercase)
        .collect()
}

fn entity_rank(entity: SearchEntityType) -> u8 {
    match entity {
        SearchEntityType::Compound => 0,
        SearchEntityType::Target => 1,
    }
}

fn db_error(error: rusqlite::Error) -> SearchError {
    SearchError::Database(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    fn populated() -> Database {
        let mut database = Database::open_in_memory().unwrap();
        let connection = database.connection_mut();
        connection.execute("INSERT INTO compounds(id,preferred_name) VALUES('CHEMBL716','Quetiapine'),('CHEMBL900','Quetiapine XR'),('CHEMBL901','Caféine')", []).unwrap();
        connection.execute("INSERT INTO compound_synonyms(compound_id,synonym,source) VALUES('CHEMBL716','Seroquel','test')", []).unwrap();
        connection.execute("INSERT INTO compound_synonyms(compound_id,synonym,source) VALUES('CHEMBL900','QTP','test'),('CHEMBL901','QTP','test')", []).unwrap();
        connection.execute("INSERT INTO compound_identifiers(compound_id,namespace,identifier) VALUES('CHEMBL716','InChIKey','ABCDEF-GHIJKL-MN')", []).unwrap();
        connection
            .execute(
                "INSERT INTO targets(id,preferred_name) VALUES('P35367','Histamine H1 receptor')",
                [],
            )
            .unwrap();
        connection.execute("INSERT INTO target_identifiers(target_id,namespace,identifier) VALUES('P35367','IUPHAR','1217')", []).unwrap();
        connection
            .execute(
                "INSERT INTO genes(id,symbol,organism) VALUES('gene:HRH1','HRH1','Homo sapiens')",
                [],
            )
            .unwrap();
        connection.execute("INSERT INTO gene_identifiers(gene_id,namespace,identifier) VALUES('gene:HRH1','HGNC','5182')", []).unwrap();
        connection
            .execute(
                "INSERT INTO target_genes(target_id,gene_id) VALUES('P35367','gene:HRH1')",
                [],
            )
            .unwrap();
        database
    }

    #[test]
    fn searches_names_synonyms_identifiers_and_gene_symbols() {
        let database = populated();
        let quetiapine = search(&database, "quetiapine").unwrap();
        assert_eq!(quetiapine.len(), 2);
        assert_eq!(quetiapine[0].id, "CHEMBL716");
        assert_eq!(
            quetiapine[0].match_kind,
            SearchMatchKind::ExactPreferredName
        );
        assert_eq!(
            quetiapine[1].match_kind,
            SearchMatchKind::PrefixPreferredName
        );
        assert_eq!(search(&database, "seroquel").unwrap()[0].id, "CHEMBL716");
        assert_eq!(search(&database, "QTP").unwrap().len(), 2);
        assert_eq!(
            search(&database, "ABCDEF-GHIJKL-MN").unwrap()[0].matched_field,
            SearchField::Identifier
        );
        assert_eq!(
            search(&database, "HRH1").unwrap()[0].matched_field,
            SearchField::GeneSymbol
        );
        assert_eq!(
            search(&database, "1217").unwrap()[0].entity_type,
            SearchEntityType::Target
        );
        assert_eq!(
            search(&database, "5182").unwrap()[0].matched_field,
            SearchField::GeneIdentifier
        );
    }

    #[test]
    fn search_ignores_case_and_accents_but_keeps_prefix_semantics() {
        let database = populated();
        assert_eq!(search(&database, "CAFÉ").unwrap()[0].id, "CHEMBL901");
        assert_eq!(
            search(&database, "caf").unwrap()[0].match_kind,
            SearchMatchKind::PrefixPreferredName
        );
        assert!(search(&database, "fein").unwrap().is_empty());
    }

    #[test]
    fn malformed_queries_are_errors_and_no_match_is_empty() {
        let database = populated();
        assert_eq!(
            search(&database, "  ").unwrap_err(),
            SearchError::EmptyQuery
        );
        assert_eq!(
            search(&database, "a\n b").unwrap_err(),
            SearchError::ControlCharacter
        );
        assert_eq!(
            search(&database, &"x".repeat(MAX_QUERY_CHARS + 1)).unwrap_err(),
            SearchError::TooLong
        );
        assert_eq!(
            search(&database, "***").unwrap_err(),
            SearchError::NoSearchableCharacters
        );
        assert_eq!(
            search(&database, "zzzz-no-match").unwrap(),
            Vec::<SearchResult>::new()
        );
    }
}

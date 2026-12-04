use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::database::Database;

pub const MAX_DEPTH: u8 = 5;
pub const MAX_LIMIT: u32 = 500;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GraphError {
    #[error("graph node not found: {node_type}:{node_id}")]
    NodeNotFound { node_type: String, node_id: String },
    #[error("neighborhood depth must be between 1 and {MAX_DEPTH}")]
    InvalidDepth,
    #[error("neighborhood limit must be between 1 and {MAX_LIMIT}")]
    InvalidLimit,
    #[error("graph query failed: {0}")]
    Database(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct GraphNode {
    pub node_type: String,
    pub id: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct GraphEdge {
    pub subject_type: String,
    pub subject_id: String,
    pub predicate: String,
    pub direction: String,
    pub object_type: String,
    pub object_id: String,
    pub traversed_reverse: bool,
    pub source_kind: Option<String>,
    pub source: Option<String>,
    pub source_record_id: Option<String>,
    pub observation_id: Option<i64>,
    pub reference_id: Option<i64>,
    pub reference_doi: Option<String>,
    pub reference_pmid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
#[ts(export)]
pub struct Neighborhood {
    pub root: GraphNode,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub truncated: bool,
}

pub fn get_neighborhood(
    database: &Database,
    node_type: &str,
    node_id: &str,
    depth: u8,
    relation_types: &[String],
    limit: u32,
) -> Result<Neighborhood, GraphError> {
    if !(1..=MAX_DEPTH).contains(&depth) {
        return Err(GraphError::InvalidDepth);
    }
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(GraphError::InvalidLimit);
    }
    let connection = database.connection();
    let root =
        load_node(connection, node_type, node_id)?.ok_or_else(|| GraphError::NodeNotFound {
            node_type: node_type.into(),
            node_id: node_id.into(),
        })?;

    let filter_clause = if relation_types.is_empty() {
        String::new()
    } else {
        format!(
            " AND predicate IN ({})",
            vec!["?"; relation_types.len()].join(",")
        )
    };
    let sql = format!(
        r#"
        SELECT g.subject_type,g.subject_id,g.predicate,g.direction,g.object_type,g.object_id,
               CASE WHEN g.subject_type=? AND g.subject_id=? THEN 0 ELSE 1 END,
               g.source_kind,g.source_name,g.source_record_id,g.observation_id,g.reference_id,ref.doi,ref.pmid
        FROM graph_edges g LEFT JOIN literature_references ref ON ref.id=g.reference_id
        WHERE ((g.subject_type=? AND g.subject_id=?) OR (g.object_type=? AND g.object_id=?)){filter_clause}
        ORDER BY g.subject_type,g.subject_id,g.predicate,g.object_type,g.object_id,g.observation_id
        LIMIT ?
    "#
    );
    let mut statement = connection.prepare(&sql).map_err(db_error)?;
    let mut frontier = vec![(node_type.to_owned(), node_id.to_owned())];
    let mut visited = BTreeSet::from([frontier[0].clone()]);
    let mut edge_keys = BTreeSet::new();
    let mut edges = Vec::new();
    let mut truncated = false;
    for level in 1..=depth {
        let mut next_frontier = BTreeSet::new();
        for (current_type, current_id) in frontier {
            let mut parameters = vec![
                Value::Text(current_type.clone()),
                Value::Text(current_id.clone()),
                Value::Text(current_type.clone()),
                Value::Text(current_id.clone()),
                Value::Text(current_type.clone()),
                Value::Text(current_id.clone()),
            ];
            parameters.extend(relation_types.iter().cloned().map(Value::Text));
            parameters.push(Value::Integer(limit as i64 + 1));
            let incident = statement
                .query_map(params_from_iter(parameters), |row| {
                    Ok(GraphEdge {
                        subject_type: row.get(0)?,
                        subject_id: row.get(1)?,
                        predicate: row.get(2)?,
                        direction: row.get(3)?,
                        object_type: row.get(4)?,
                        object_id: row.get(5)?,
                        traversed_reverse: row.get::<_, i64>(6)? != 0,
                        source_kind: row.get(7)?,
                        source: row.get(8)?,
                        source_record_id: row.get(9)?,
                        observation_id: row.get(10)?,
                        reference_id: row.get(11)?,
                        reference_doi: row.get(12)?,
                        reference_pmid: row.get(13)?,
                    })
                })
                .map_err(db_error)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(db_error)?;
            for edge in incident {
                let key = (
                    edge.subject_type.clone(),
                    edge.subject_id.clone(),
                    edge.predicate.clone(),
                    edge.direction.clone(),
                    edge.object_type.clone(),
                    edge.object_id.clone(),
                    edge.source_kind.clone(),
                    edge.source.clone(),
                    edge.source_record_id.clone(),
                    edge.observation_id,
                    edge.reference_id,
                );
                if edge_keys.insert(key) {
                    if edges.len() == limit as usize {
                        truncated = true;
                        break;
                    }
                    if level < depth {
                        let neighbor = if edge.traversed_reverse {
                            (edge.subject_type.clone(), edge.subject_id.clone())
                        } else {
                            (edge.object_type.clone(), edge.object_id.clone())
                        };
                        if visited.insert(neighbor.clone()) {
                            next_frontier.insert(neighbor);
                        }
                    }
                    edges.push(edge);
                }
            }
            if truncated {
                break;
            }
        }
        if truncated || level == depth {
            break;
        }
        frontier = next_frontier.into_iter().collect();
        if frontier.is_empty() {
            break;
        }
    }
    edges.sort_by(|a, b| {
        (
            &a.subject_type,
            &a.subject_id,
            &a.predicate,
            &a.object_type,
            &a.object_id,
            &a.observation_id,
        )
            .cmp(&(
                &b.subject_type,
                &b.subject_id,
                &b.predicate,
                &b.object_type,
                &b.object_id,
                &b.observation_id,
            ))
    });
    let mut node_keys = BTreeSet::from([(root.node_type.clone(), root.id.clone())]);
    for edge in &edges {
        node_keys.insert((edge.subject_type.clone(), edge.subject_id.clone()));
        node_keys.insert((edge.object_type.clone(), edge.object_id.clone()));
    }
    let nodes = node_keys
        .into_iter()
        .filter_map(|(kind, id)| {
            load_node(connection, &kind, &id)
                .ok()
                .flatten()
                .or_else(|| {
                    Some(GraphNode {
                        node_type: kind,
                        id: id.clone(),
                        label: Some(id),
                    })
                })
        })
        .collect();
    Ok(Neighborhood {
        root,
        nodes,
        edges,
        truncated,
    })
}

fn load_node(
    connection: &rusqlite::Connection,
    node_type: &str,
    id: &str,
) -> Result<Option<GraphNode>, GraphError> {
    let sql = match node_type {
        "compound" => "SELECT preferred_name FROM compounds WHERE id=?1",
        "target" => "SELECT preferred_name FROM targets WHERE id=?1",
        "gene" => "SELECT COALESCE(symbol,id) FROM genes WHERE id=?1",
        "reference" => "SELECT COALESCE(doi, 'PMID:'||pmid) FROM literature_references WHERE id=?1",
        "pdb_structure" => {
            "SELECT title FROM target_structures WHERE pdb_id=?1 ORDER BY resolution_angstrom LIMIT 1"
        }
        _ => return Ok(None),
    };
    let label: Option<String> = connection
        .query_row(sql, [id], |row| row.get(0))
        .optional()
        .map_err(db_error)?;
    if label.is_some() {
        Ok(Some(GraphNode {
            node_type: node_type.into(),
            id: id.into(),
            label,
        }))
    } else {
        Ok(None)
    }
}

fn db_error(error: rusqlite::Error) -> GraphError {
    GraphError::Database(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    fn database() -> Database {
        let db = Database::open_in_memory().unwrap();
        let c = db.connection();
        c.execute("INSERT INTO compounds(id,preferred_name) VALUES('C1','Compound one'),('C2','Compound two')", []).unwrap();
        c.execute(
            "INSERT INTO targets(id,preferred_name) VALUES('T1','Target one')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO observations(compound_id,target_id,metric,source_kind) VALUES('C1','T1','Ki','experimental')", []).unwrap();
        c.execute("INSERT INTO compound_relationships(subject_compound_id,object_compound_id,relationship_type,direction) VALUES('C1','C2','metabolite','subject_to_object')", []).unwrap();
        c.execute(
            "INSERT INTO genes(id,symbol,organism) VALUES('G1','GENE1','Homo sapiens')",
            [],
        )
        .unwrap();
        c.execute(
            "INSERT INTO target_genes(target_id,gene_id,relation_type) VALUES('T1','G1','encodes')",
            [],
        )
        .unwrap();
        db
    }

    #[test]
    fn depth_one_and_two_preserve_edge_direction_and_evidence() {
        let db = database();
        let first = get_neighborhood(&db, "compound", "C1", 1, &[], 100).unwrap();
        let observation = first
            .edges
            .iter()
            .find(|edge| edge.predicate == "has_observation_for")
            .unwrap();
        assert_eq!(observation.direction, "subject_to_object");
        assert!(!observation.traversed_reverse);

        let second = get_neighborhood(&db, "compound", "C2", 2, &[], 100).unwrap();
        assert!(
            second
                .edges
                .iter()
                .any(|edge| edge.traversed_reverse && edge.predicate == "metabolite")
        );
        assert!(
            second
                .nodes
                .iter()
                .any(|node| node.node_type == "target" && node.id == "T1")
        );
        assert!(
            second
                .edges
                .iter()
                .any(|edge| edge.source_kind.as_deref() == Some("experimental")
                    && edge.observation_id.is_some())
        );
    }

    #[test]
    fn filters_limit_and_invalid_edges_are_handled() {
        let db = database();
        let filtered =
            get_neighborhood(&db, "compound", "C1", 2, &["metabolite".into()], 10).unwrap();
        assert!(
            filtered
                .edges
                .iter()
                .all(|edge| edge.predicate == "metabolite")
        );
        assert_eq!(filtered.edges.len(), 1);
        let limited = get_neighborhood(&db, "compound", "C1", 2, &[], 1).unwrap();
        assert!(limited.truncated);
        assert!(matches!(
            get_neighborhood(&db, "target", "missing", 1, &[], 5),
            Err(GraphError::NodeNotFound { .. })
        ));
        assert!(matches!(
            get_neighborhood(&db, "compound", "C1", 0, &[], 5),
            Err(GraphError::InvalidDepth)
        ));
        assert!(db.connection().execute(
            "INSERT INTO graph_edges(subject_type,subject_id,predicate,direction,object_type,object_id) VALUES('compound','C1','inhibits','subject_to_object','target','T1')",
            []
        ).is_err(), "graph edges are derived from evidence records and cannot be inserted directly");
    }

    #[test]
    fn neighborhood_exposes_direct_doi_and_pmid_links_for_evidence_edges() {
        let db = database();
        let c = db.connection();
        c.execute(
            "INSERT INTO literature_references(doi,pmid) VALUES('10.1000/example','123456')",
            [],
        )
        .unwrap();
        let reference = c.last_insert_rowid();
        c.execute(
            "UPDATE observations SET reference_id=?1 WHERE compound_id='C1' AND target_id='T1'",
            [reference],
        )
        .unwrap();
        let graph = get_neighborhood(&db, "compound", "C1", 1, &[], 10).unwrap();
        let edge = graph
            .edges
            .iter()
            .find(|item| item.observation_id.is_some())
            .unwrap();
        assert_eq!(edge.reference_doi.as_deref(), Some("10.1000/example"));
        assert_eq!(edge.reference_pmid.as_deref(), Some("123456"));
    }
}

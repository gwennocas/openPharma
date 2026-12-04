use std::{env, error::Error, fs, path::PathBuf};

use openpharma_core::{database::Database, iuphar};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn main() -> Result<(), Box<dyn Error>> {
    let mut snapshot_path = None;
    let mut database_path = None;
    let mut rejection_path = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--snapshot" => snapshot_path = args.next().map(PathBuf::from),
            "--database" => database_path = args.next().map(PathBuf::from),
            "--rejections" => rejection_path = args.next().map(PathBuf::from),
            "--help" | "-h" => {
                println!(
                    "Usage: import-iuphar --snapshot <normalized-snapshot.json> --database <openpharma.sqlite> [--rejections <rejections.json>]"
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let snapshot_path = snapshot_path.ok_or("--snapshot is required")?;
    let database_path = database_path.ok_or("--database is required")?;
    let bytes = fs::read(&snapshot_path)?;
    let snapshot: Value = serde_json::from_slice(&bytes)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    let mut database = Database::open(database_path)?;
    let report = iuphar::import_snapshot(&mut database, &snapshot, &digest)?;
    if let Some(path) = rejection_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec_pretty(&report.rejected)?)?;
    }
    if report.idempotent_noop {
        println!(
            "IUPHAR snapshot already imported (run {}). No rows added.",
            report.run_id.unwrap_or_default()
        );
    } else {
        println!(
            "IUPHAR import run {}: {} targets, {} synonyms, {} genes, {} endogenous ligands, {} observations, {} rejections.",
            report.run_id.unwrap_or_default(),
            report.targets,
            report.synonyms,
            report.genes,
            report.endogenous_ligands,
            report.observations,
            report.rejected.len()
        );
    }
    for rejection in report.rejected {
        eprintln!("Rejected: {rejection}");
    }
    Ok(())
}

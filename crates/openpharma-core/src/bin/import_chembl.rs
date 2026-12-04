use std::{env, error::Error, fs, path::PathBuf};

use openpharma_core::{chembl::import_snapshot, database::Database};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn main() -> Result<(), Box<dyn Error>> {
    let mut snapshot_path = None;
    let mut database_path = None;
    let mut rejection_path = PathBuf::from("data/cache/chembl/37/rejections.csv");
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--snapshot" => snapshot_path = args.next().map(PathBuf::from),
            "--database" => database_path = args.next().map(PathBuf::from),
            "--rejections" => {
                rejection_path = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or("missing path for --rejections")?
            }
            "--help" | "-h" => {
                println!(
                    "Usage: import-chembl --snapshot <snapshot.json> --database <openpharma.sqlite> [--rejections <rejections.csv>]"
                );
                return Ok(());
            }
            unknown => return Err(format!("unknown argument: {unknown}").into()),
        }
    }
    let snapshot_path = snapshot_path.ok_or("--snapshot is required")?;
    let database_path = database_path.ok_or("--database is required")?;
    let bytes = fs::read(&snapshot_path)?;
    let snapshot: Value = serde_json::from_slice(&bytes)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    let mut database = Database::open(&database_path)?;
    let report = import_snapshot(&mut database, &snapshot, &digest)?;
    if let Some(parent) = rejection_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&rejection_path, report.rejection_csv())?;
    if report.idempotent_noop {
        println!(
            "ChEMBL 37 snapshot already imported (run {}). No rows added.",
            report.run_id.unwrap_or_default()
        );
    } else {
        println!(
            "ChEMBL 37 import run {}: {} compounds, {} synonyms, {} targets, {} assays, {} documents, {} activities, {} rejections.",
            report.run_id.unwrap_or_default(),
            report.molecules,
            report.synonyms,
            report.targets,
            report.assays,
            report.documents,
            report.activities,
            report.rejected.len()
        );
    }
    println!("Rejection log: {}", rejection_path.display());
    Ok(())
}

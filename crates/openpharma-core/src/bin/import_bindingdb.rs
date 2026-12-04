use std::{env, error::Error, fs::File, path::PathBuf};

use openpharma_core::{bindingdb, database::Database};
use sha2::{Digest, Sha256};

fn main() -> Result<(), Box<dyn Error>> {
    let mut snapshot_path = None;
    let mut database_path = None;
    let mut rejection_path = None;
    let mut release = String::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--snapshot" => snapshot_path = args.next().map(PathBuf::from),
            "--database" => database_path = args.next().map(PathBuf::from),
            "--rejections" => rejection_path = args.next().map(PathBuf::from),
            "--release" => release = args.next().ok_or("missing value for --release")?,
            "--help" | "-h" => {
                println!(
                    "Usage: import-bindingdb --snapshot <staff-only.tsv> --release <snapshot> --database <openpharma.sqlite> [--rejections <rejections.json>]"
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let path = snapshot_path.ok_or("--snapshot is required")?;
    let database_path = database_path.ok_or("--database is required")?;
    let mut hash_file = File::open(&path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut hash_file, &mut hasher)?;
    let digest = format!("{:x}", hasher.finalize());
    let mut database = Database::open(database_path)?;
    let report = bindingdb::import_tsv(&mut database, File::open(&path)?, &release, &digest)?;
    if let Some(path) = rejection_path {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_vec_pretty(&report.rejected)?)?;
    }
    if report.idempotent_noop {
        println!(
            "BindingDB {release} snapshot already imported (run {}). No observations added.",
            report.run_id.unwrap_or_default()
        );
    } else {
        println!(
            "BindingDB {release} import run {}: {} TSV rows seen, {} rows imported, {} observations, {} possible same-measurement links, {} rejected.",
            report.run_id.unwrap_or_default(),
            report.records_seen,
            report.records_imported,
            report.observations,
            report.possible_same_measurement_links,
            report.rejected.len()
        );
    }
    for rejection in report.rejected.iter().take(20) {
        eprintln!("Rejected: {rejection}");
    }
    if report.rejected.len() > 20 {
        eprintln!("... {} additional rejections", report.rejected.len() - 20);
    }
    Ok(())
}

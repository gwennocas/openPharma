use std::{fs, path::{Path, PathBuf}, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

use openpharma_core::{advanced_search, data_package, database::{self, Database}, ddi, details, graph, literature, search, signaling};
use tauri::{Manager, State};

type SharedDatabase = Mutex<Database>;

#[tauri::command]
fn search_records(database: State<'_, SharedDatabase>, query: String) -> Result<Vec<search::SearchResult>, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    let result = search::search(&database, &query);
    result.map_err(|error| error.to_string())
}

#[tauri::command]
fn get_compound_details(database: State<'_, SharedDatabase>, id: String, offset: u64, limit: u32) -> Result<details::CompoundDetails, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    let result = details::get_compound_details(&database, &id, offset, limit);
    result.map_err(|error| error.to_string())
}

#[tauri::command]
fn get_target_details(database: State<'_, SharedDatabase>, id: String, offset: u64, limit: u32) -> Result<details::TargetDetails, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    details::get_target_details(&database, &id, offset, limit).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_compound_observations(database: State<'_, SharedDatabase>, id: String) -> Result<Vec<details::ObservationDetail>, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    details::get_compound_observations(&database, &id).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_target_observations(database: State<'_, SharedDatabase>, id: String) -> Result<Vec<details::ObservationDetail>, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    details::get_target_observations(&database, &id).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_neighborhood(database: State<'_, SharedDatabase>, node_type: String, node_id: String,
                    depth: u8, relation_types: Vec<String>, limit: u32) -> Result<graph::Neighborhood, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    graph::get_neighborhood(&database, &node_type, &node_id, depth, &relation_types, limit)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn check_interaction_pair(database: State<'_, SharedDatabase>, drug_a: String, drug_b: String) -> Result<ddi::InteractionPairCheck, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    ddi::check_interaction_pair(&database, &drug_a, &drug_b).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_signaling_catalog(database: State<'_, SharedDatabase>) -> Result<Vec<signaling::TargetSignalingCatalogEntry>, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    signaling::get_signaling_catalog(&database).map_err(|error| error.to_string())
}

#[tauri::command]
fn search_literature(database: State<'_, SharedDatabase>, query: String, year: Option<i32>, publication_type: Option<String>) -> Result<Vec<literature::LiteratureReferenceSummary>, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    literature::search_references(&database, &query, year, publication_type.as_deref()).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_literature_reference(database: State<'_, SharedDatabase>, id: i64) -> Result<literature::LiteratureReferenceDetail, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    literature::get_reference(&database, id).map_err(|error| error.to_string())
}

#[tauri::command]
fn save_literature_metadata(database: State<'_, SharedDatabase>, id: i64, metadata: literature::LiteratureMetadata) -> Result<(), String> {
    let mut database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    literature::save_metadata(&mut database, id, &metadata).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_advanced_search_catalog(database: State<'_, SharedDatabase>) -> Result<advanced_search::AdvancedSearchCatalog, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    advanced_search::get_catalog(&database).map_err(|error| error.to_string())
}

#[tauri::command]
fn search_affinity_below(database: State<'_, SharedDatabase>, target_id: String, metric: String, cutoff_nanomolar: f64) -> Result<Vec<advanced_search::AdvancedAffinityMatch>, String> {
    let database = database.lock().map_err(|_| "database lock is unavailable".to_string())?;
    advanced_search::affinity_below_cutoff(&database, &target_id, &metric, cutoff_nanomolar).map_err(|error| error.to_string())
}

#[tauri::command]
fn get_data_status(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let data_dir = data_directory(&app).map_err(|error| error.to_string())?;
    let path = active_dataset_manifest(&data_dir)
        .unwrap_or_else(|| data_dir.join("data-manifest.json"));
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::json!({
            "datasetVersion": null,
            "schemaVersion": null,
            "databaseContentSha256": null,
            "databaseFileSha256": null,
            "sources": [],
        })),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
fn install_data_package(app: tauri::AppHandle, package_path: String) -> Result<String, String> {
    let package_path = PathBuf::from(package_path);
    if package_path.extension().and_then(|extension| extension.to_str()) != Some("opdata") {
        return Err("Choose an openPharma .opdata package.".into());
    }
    let bytes = fs::read(&package_path).map_err(|error| format!("Could not read the data package: {error}"))?;
    let data_dir = data_directory(&app).map_err(|error| error.to_string())?;
    install_data_package_bytes(&data_dir, &bytes)
}

fn install_data_package_bytes(data_dir: &Path, bytes: &[u8]) -> Result<String, String> {
    let (header, database_bytes) = data_package::decode_data_package(&bytes).map_err(|error| error.to_string())?;
    if header.schema_version != database::current_schema_version() {
        return Err(format!("Package schema {} is not supported by this app (schema {}).", header.schema_version, database::current_schema_version()));
    }
    let datasets_dir = data_dir.join("datasets");
    fs::create_dir_all(&datasets_dir).map_err(|error| error.to_string())?;
    let key = &header.database_file_sha256;
    if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Package database checksum is malformed.".into());
    }
    let staged_path = datasets_dir.join(format!("{key}.sqlite.staging"));
    let database_path = datasets_dir.join(format!("{key}.sqlite"));
    let manifest_path = datasets_dir.join(format!("{key}.manifest.json"));
    fs::write(&staged_path, database_bytes).map_err(|error| error.to_string())?;
    let validation_result = (|| -> Result<(), String> {
        let validation = Database::open(&staged_path).map_err(|error| format!("Package database could not be opened: {error}"))?;
        if validation.schema_version().map_err(|error| error.to_string())? != header.schema_version {
            return Err("Package database schema does not match its header.".into());
        }
        validation.validate_integrity().map_err(|error| error.to_string())?;
        drop(validation);
        Ok(())
    })();
    if let Err(error) = validation_result {
        let _ = fs::remove_file(&staged_path);
        return Err(error);
    }
    if database_path.exists() {
        let existing = fs::read(&database_path).map_err(|error| error.to_string())?;
        if data_package::sha256_hex(&existing) != *key {
            let _ = fs::remove_file(&staged_path);
            return Err("An installed dataset file does not match its checksum-based name.".into());
        }
        fs::remove_file(&staged_path).map_err(|error| error.to_string())?;
    } else {
        fs::rename(&staged_path, &database_path).map_err(|error| error.to_string())?;
    }
    let mut manifest = header.manifest;
    let installed_at = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|error| error.to_string())?.as_millis())
        .map_err(|error| error.to_string())?;
    manifest["dataset_version"] = serde_json::Value::String(header.data_version.clone());
    manifest["installed_at_unix_ms"] = serde_json::Value::Number(installed_at.into());
    let manifest_staging = datasets_dir.join(format!("{key}.manifest.json.staging"));
    fs::write(&manifest_staging, serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?;
    let manifest_backup = datasets_dir.join(format!("{key}.manifest.json.backup"));
    if manifest_path.exists() {
        fs::rename(&manifest_path, &manifest_backup).map_err(|error| error.to_string())?;
    }
    if let Err(error) = fs::rename(&manifest_staging, &manifest_path) {
        if manifest_backup.exists() { let _ = fs::rename(&manifest_backup, &manifest_path); }
        return Err(error.to_string());
    }
    if manifest_backup.exists() { fs::remove_file(manifest_backup).map_err(|error| error.to_string())?; }
    Ok(header.data_version)
}

fn data_directory(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"))
    } else {
        let path = app.path().app_local_data_dir()?;
        fs::create_dir_all(&path)?;
        Ok(path)
    }
}

fn latest_installed_database(data_dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let datasets_dir = data_dir.join("datasets");
    let mut candidates = fs::read_dir(&datasets_dir).ok()?.filter_map(Result::ok)
        .filter_map(|entry| {
            let manifest_path = entry.path();
            let file_name = manifest_path.file_name()?.to_str()?;
            let key = file_name.strip_suffix(".manifest.json")?;
            if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) { return None; }
            let manifest: serde_json::Value = serde_json::from_slice(&fs::read(&manifest_path).ok()?).ok()?;
            let installed_at = manifest.get("installed_at_unix_ms")?.as_u64()?;
            let database_path = datasets_dir.join(format!("{key}.sqlite"));
            if !database_path.is_file() { return None; }
            Some((installed_at, database_path, manifest_path))
        }).collect::<Vec<_>>();
    candidates.sort_by_key(|(installed_at, _, _)| *installed_at);
    candidates.pop().map(|(_, database_path, manifest_path)| (database_path, manifest_path))
}

fn active_dataset_manifest(data_dir: &Path) -> Option<PathBuf> {
    latest_installed_database(data_dir).map(|(_, manifest)| manifest)
}

fn should_install_bundled_starter(data_dir: &Path) -> bool {
    latest_installed_database(data_dir).is_none() && !data_dir.join("openpharma.sqlite").exists()
}

fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data_dir = data_directory(app)?;
    Ok(latest_installed_database(&data_dir).map(|(path, _)| path)
        .unwrap_or_else(|| data_dir.join("openpharma.sqlite")))
}

fn install_bundled_starter_if_needed(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = data_directory(app)?;
    if !should_install_bundled_starter(&data_dir) {
        return Ok(());
    }
    let package_bytes = if cfg!(debug_assertions) {
        let package_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources/openpharma-starter.opdata");
        fs::read(package_path)?
    } else {
        let package_path = app.path().resolve("openpharma-starter.opdata", tauri::path::BaseDirectory::Resource)?;
        fs::read(package_path)?
    };
    install_data_package_bytes(&data_dir, &package_bytes).map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_data_directory(label: &str) -> PathBuf {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("openpharma-{label}-{}-{unique}", std::process::id()))
    }

    #[test]
    fn bundled_starter_installs_once_for_a_fresh_profile() {
        let data_dir = temporary_data_directory("starter");
        fs::create_dir_all(&data_dir).unwrap();
        assert!(should_install_bundled_starter(&data_dir));

        let package = include_bytes!("../../../resources/openpharma-starter.opdata");
        assert_eq!(install_data_package_bytes(&data_dir, package).unwrap(), "openpharma-chembl37-starter-1");
        assert!(latest_installed_database(&data_dir).is_some());
        assert!(!should_install_bundled_starter(&data_dir));

        fs::remove_dir_all(data_dir).unwrap();
    }

    #[test]
    fn bundled_starter_preserves_an_existing_local_database() {
        let data_dir = temporary_data_directory("existing");
        fs::create_dir_all(&data_dir).unwrap();
        fs::write(data_dir.join("openpharma.sqlite"), b"existing user database").unwrap();

        assert!(!should_install_bundled_starter(&data_dir));
        assert_eq!(fs::read(data_dir.join("openpharma.sqlite")).unwrap(), b"existing user database");

        fs::remove_dir_all(data_dir).unwrap();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            install_bundled_starter_if_needed(app.handle())?;
            let path = database_path(app.handle())?;
            let database = Database::open(path)?;
            app.manage(Mutex::new(database));
            app.get_webview_window("main").ok_or("main window is missing")?.show()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![search_records, get_compound_details, get_target_details, get_compound_observations, get_target_observations, get_neighborhood, check_interaction_pair, get_signaling_catalog, search_literature, get_literature_reference, save_literature_metadata, get_advanced_search_catalog, search_affinity_below, get_data_status, install_data_package])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

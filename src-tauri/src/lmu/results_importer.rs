use crate::db;
use rusqlite::params;
use std::fs;
use std::path::{Path, PathBuf};

/// Scan simple du dossier Results.
/// Le parser XML détaillé sera ajouté après validation d'un vrai fichier résultat LMU.
pub fn scan_results_folder(path: Option<String>) -> Result<usize, Box<dyn std::error::Error>> {
    let folder = path.map(PathBuf::from).unwrap_or_else(default_results_path);
    if !folder.exists() {
        return Ok(0);
    }

    let mut imported = 0;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if is_lmu_result_file(&path) {
            import_placeholder_session(&path)?;
            imported += 1;
        }
    }
    Ok(imported)
}

fn default_results_path() -> PathBuf {
    let mut path = dirs_like_documents();
    path.push("Le Mans Ultimate");
    path.push("UserData");
    path.push("Log");
    path.push("Results");
    path
}

fn dirs_like_documents() -> PathBuf {
    std::env::var("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Documents"))
        .unwrap_or_else(|_| PathBuf::from("."))
}

fn is_lmu_result_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "xml" | "json"))
        .unwrap_or(false)
}

fn import_placeholder_session(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let source = path.to_string_lossy().to_string();
    db::with_conn(|conn| {
        conn.execute(
            "INSERT INTO sessions (external_session_id, track, car, session_type, source_file) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown"), "À parser", "À parser", "result_import", source],
        )?;
        Ok(())
    })?;
    Ok(())
}

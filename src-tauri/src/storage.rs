//! Stockage 100 % portable : tout vit dans `./data/` à côté de l'exécutable.
//! Rien n'est jamais écrit dans %APPDATA% / AppData/Local.

use crate::note::{self, Note, NoteMetadata};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Position et taille (pixels physiques) d'une note flottante.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Ordonnée de la languette quand la note est ancrée sur le bord (réglée en la faisant glisser).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dock_y: Option<i32>,
}

/// Configuration globale persistée dans `data/config.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub version: u32,
    /// Projets connus (y compris ceux créés à la volée sans note pour l'instant).
    pub projects: Vec<String>,
    /// Filtre actif du tray : `None` = toutes les notes, `Some("")` = sans projet, `Some(nom)` = ce projet.
    pub project_filter: Option<String>,
    /// Nombre de jours avant l'échéance à partir duquel une note est signalée.
    pub due_soon_days: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { version: 1, projects: Vec::new(), project_filter: None, due_soon_days: 2 }
    }
}

impl AppConfig {
    /// Une note est-elle visible avec le filtre courant ?
    pub fn matches(&self, project: Option<&str>) -> bool {
        match self.project_filter.as_deref() {
            None => true,
            Some("") => project.is_none(),
            Some(p) => project == Some(p),
        }
    }
}

/// Résout `<dossier de l'exécutable>/data` et le crée si besoin.
pub fn resolve_data_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Impossible de localiser l'exécutable : {e}"))?;
    let dir = exe
        .parent()
        .ok_or("L'exécutable n'a pas de dossier parent")?
        .join("data");
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Impossible de créer {} : {e}", dir.display()))?;
    Ok(dir)
}

/// Écriture atomique : fichier temporaire puis renommage, pour ne jamais laisser un fichier tronqué.
fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, contents).map_err(|e| format!("Écriture de {} impossible : {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Remplacement de {} impossible : {e}", path.display())
    })
}

fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

#[derive(Debug, Clone)]
pub struct Storage {
    data_dir: PathBuf,
}

impl Storage {
    pub fn new(data_dir: PathBuf) -> Result<Self, String> {
        let storage = Self { data_dir };
        fs::create_dir_all(storage.notes_dir())
            .map_err(|e| format!("Impossible de créer le dossier des notes : {e}"))?;
        Ok(storage)
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn notes_dir(&self) -> PathBuf {
        self.data_dir.join("notes")
    }

    fn config_path(&self) -> PathBuf {
        self.data_dir.join("config.json")
    }

    fn note_path(&self, id: &str) -> Result<PathBuf, String> {
        note::validate_id(id)?;
        Ok(self.notes_dir().join(format!("{id}.md")))
    }

    // ---------- Notes ----------

    pub fn create_note(&self, project: Option<String>) -> Result<Note, String> {
        let mut note = Note {
            metadata: NoteMetadata {
                id: uuid::Uuid::new_v4().simple().to_string(),
                title: None,
                project,
                labels: Vec::new(),
                color: note::DEFAULT_COLOR.to_string(),
                pinned: false,
                docked_edge: false,
                due_date: None,
                updated_at: String::new(),
            },
            content: String::new(),
        };
        self.save_note(&mut note)?;
        Ok(note)
    }

    pub fn save_note(&self, note: &mut Note) -> Result<(), String> {
        let path = self.note_path(&note.metadata.id)?;
        note.metadata.normalize();
        note.metadata.updated_at = now_iso();
        write_atomic(&path, &note::serialize_note(note)?)
    }

    pub fn read_note(&self, id: &str) -> Result<Note, String> {
        let path = self.note_path(id)?;
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("Lecture de {} impossible : {e}", path.display()))?;
        let mut parsed = note::parse_note(&raw)?;
        // Le nom de fichier fait foi si l'id du frontmatter a été édité à la main.
        parsed.metadata.id = id.to_string();
        Ok(parsed)
    }

    /// Toutes les notes, les plus récentes d'abord. Un fichier illisible est ignoré (et loggé), pas fatal.
    pub fn list_notes(&self) -> Result<Vec<Note>, String> {
        let entries = fs::read_dir(self.notes_dir())
            .map_err(|e| format!("Lecture du dossier des notes impossible : {e}"))?;
        let mut notes = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            match self.read_note(id) {
                Ok(n) => notes.push(n),
                Err(e) => eprintln!("[storage] note ignorée ({}) : {e}", path.display()),
            }
        }
        notes.sort_by(|a, b| b.metadata.updated_at.cmp(&a.metadata.updated_at));
        Ok(notes)
    }

    /// Projets connus : ceux de la config ∪ ceux des notes, triés sans tenir compte de la casse.
    pub fn all_projects(&self) -> Result<Vec<String>, String> {
        let mut projects = self.load_config()?.projects;
        projects.extend(self.list_notes()?.into_iter().filter_map(|n| n.metadata.project));
        projects.sort_by_key(|p| p.to_lowercase());
        projects.dedup();
        Ok(projects)
    }

    pub fn delete_note(&self, id: &str) -> Result<(), String> {
        let path = self.note_path(id)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Suppression de {} impossible : {e}", path.display())),
        }
    }

    // ---------- Géométrie des fenêtres (data/windows.json) ----------
    // Fichier distinct de config.json : le frontend réécrit config.json en entier, il ne doit pas
    // pouvoir écraser des positions qu'il ne connaît pas.

    pub fn load_geometry(&self) -> HashMap<String, Geometry> {
        fs::read_to_string(self.data_dir.join("windows.json"))
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save_geometry(&self, map: &HashMap<String, Geometry>) -> Result<(), String> {
        let json = serde_json::to_string_pretty(map).map_err(|e| format!("Sérialisation impossible : {e}"))?;
        write_atomic(&self.data_dir.join("windows.json"), &json)
    }

    // ---------- Configuration ----------

    pub fn load_config(&self) -> Result<AppConfig, String> {
        let path = self.config_path();
        let raw = match fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(AppConfig::default()),
            Err(e) => return Err(format!("Lecture de {} impossible : {e}", path.display())),
        };
        match serde_json::from_str(&raw) {
            Ok(cfg) => Ok(cfg),
            Err(e) => {
                // Config corrompue : on la met de côté plutôt que de bloquer l'app ou de la perdre.
                let backup = path.with_extension("json.bak");
                let _ = fs::rename(&path, &backup);
                eprintln!("[storage] config.json invalide ({e}), sauvegardé en {}", backup.display());
                Ok(AppConfig::default())
            }
        }
    }

    pub fn save_config(&self, config: &AppConfig) -> Result<(), String> {
        let json = serde_json::to_string_pretty(config)
            .map_err(|e| format!("Sérialisation de la config impossible : {e}"))?;
        write_atomic(&self.config_path(), &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_storage(name: &str) -> Storage {
        let dir = std::env::temp_dir().join(format!("stickybookmark-test-{name}-{}", uuid::Uuid::new_v4()));
        Storage::new(dir).unwrap()
    }

    #[test]
    fn create_save_list_delete() {
        let s = temp_storage("crud");
        let mut n = s.create_note(Some("Perso".into())).unwrap();
        assert!(!n.metadata.updated_at.is_empty());

        n.content = "- [ ] test".into();
        n.metadata.labels = vec!["Idée".into()];
        s.save_note(&mut n).unwrap();

        let listed = s.list_notes().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0], n);

        s.delete_note(&n.metadata.id).unwrap();
        s.delete_note(&n.metadata.id).unwrap(); // idempotent
        assert!(s.list_notes().unwrap().is_empty());
        let _ = fs::remove_dir_all(s.data_dir());
    }

    #[test]
    fn rejects_path_traversal() {
        let s = temp_storage("traversal");
        assert!(s.read_note("../config").is_err());
        assert!(s.delete_note("..\\x").is_err());
        let _ = fs::remove_dir_all(s.data_dir());
    }

    #[test]
    fn corrupt_note_does_not_break_listing() {
        let s = temp_storage("corrupt");
        s.create_note(None).unwrap();
        fs::write(s.notes_dir().join("broken.md"), "n'importe quoi").unwrap();
        assert_eq!(s.list_notes().unwrap().len(), 1);
        let _ = fs::remove_dir_all(s.data_dir());
    }

    #[test]
    fn config_default_roundtrip_and_corruption() {
        let s = temp_storage("config");
        assert_eq!(s.load_config().unwrap(), AppConfig::default());

        let cfg = AppConfig { version: 1, projects: vec!["Site Web".into()], project_filter: Some(String::new()), due_soon_days: 3 };
        s.save_config(&cfg).unwrap();
        assert_eq!(s.load_config().unwrap(), cfg);

        fs::write(s.config_path(), "{ pas du json").unwrap();
        assert_eq!(s.load_config().unwrap(), AppConfig::default());
        assert!(s.data_dir().join("config.json.bak").exists());
        let _ = fs::remove_dir_all(s.data_dir());
    }
}

//! Une fenêtre indépendante par note : label `note-<id>`.

use crate::storage::Storage;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL_PREFIX: &str = "note-";

pub fn label_for(id: &str) -> String {
    format!("{LABEL_PREFIX}{id}")
}

pub fn is_note_label(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}

pub fn note_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_values()
        .filter(|w| is_note_label(w.label()))
        .collect()
}

/// Renvoie la fenêtre de la note, en la créant si besoin.
/// Le profil WebView2 est forcé dans ./data/webview (portabilité : rien dans AppData).
pub fn open_note_window(app: &AppHandle, id: &str, visible: bool) -> Result<WebviewWindow, String> {
    let label = label_for(id);
    if let Some(w) = app.get_webview_window(&label) {
        return Ok(w);
    }
    let storage = app.state::<Storage>();
    let note = storage.read_note(id)?;

    // Cascade pour que les nouvelles notes ne s'empilent pas exactement les unes sur les autres.
    let offset = (note_windows(app).len() % 8) as f64 * 28.0;

    let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html".into()))
        .title("StickyBookmark")
        .inner_size(320.0, 380.0)
        .min_inner_size(240.0, 200.0)
        .position(120.0 + offset, 120.0 + offset)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(note.metadata.pinned)
        .visible(false)
        .data_directory(storage.data_dir().join("webview"))
        .build()
        .map_err(|e| e.to_string())?;

    // Position / taille de la dernière session (avant l'ancrage, pour que le détachement les retrouve).
    crate::geometry::restore(app, &window, id);

    // Une note ancrée se rouvre rétractée sur le bord droit.
    if note.metadata.docked_edge {
        crate::dock::dock(app, id, false)?;
    }
    if visible {
        window.show().map_err(|e| e.to_string())?;
    }
    Ok(window)
}

/// Aligne les fenêtres sur le filtre de projet : affiche (en créant) les notes qui correspondent,
/// masque les autres.
pub fn apply_filter(app: &AppHandle) -> Result<(), String> {
    let storage = app.state::<Storage>();
    let config = storage.load_config()?;
    for note in storage.list_notes()? {
        let id = &note.metadata.id;
        if config.matches(note.metadata.project.as_deref()) {
            let w = open_note_window(app, id, true)?;
            w.show().map_err(|e| e.to_string())?;
        } else if let Some(w) = app.get_webview_window(&label_for(id)) {
            w.hide().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Clic gauche sur le tray : si au moins une note est visible on masque tout, sinon on réaffiche.
pub fn toggle_all(app: &AppHandle) -> Result<(), String> {
    let windows = note_windows(app);
    if windows.iter().any(|w| w.is_visible().unwrap_or(false)) {
        for w in windows {
            w.hide().map_err(|e| e.to_string())?;
        }
        Ok(())
    } else {
        apply_filter(app)
    }
}

/// Nouvelle note (rattachée au projet du filtre actif, s'il y en a un) et sa fenêtre, au premier plan.
pub fn new_note(app: &AppHandle) -> Result<(), String> {
    let storage = app.state::<Storage>();
    let project = storage.load_config()?.project_filter.filter(|p| !p.is_empty());
    let note = storage.create_note(project)?;
    let w = open_note_window(app, &note.metadata.id, true)?;
    w.show().map_err(|e| e.to_string())?;
    w.set_focus().map_err(|e| e.to_string())
}

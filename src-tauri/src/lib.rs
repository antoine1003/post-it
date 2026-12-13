mod dock;
mod geometry;
mod note;
mod storage;
mod tray;
mod urgency;
mod windows;

use note::Note;
use storage::{AppConfig, Storage};
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};

/// Après toute écriture : menu du tray (projets) et échéances (badges).
fn on_data_changed(app: &AppHandle) {
    tray::refresh_if_projects_changed(app);
    urgency::refresh(app);
}

/// Urgence actuelle d'une note (état initial d'une fenêtre ; les changements arrivent par événement).
#[tauri::command]
fn get_urgency(app: AppHandle, id: String) -> Result<urgency::UrgencyInfo, String> {
    urgency::for_note(&app, &id)
}

#[tauri::command]
fn get_data_dir(storage: State<'_, Storage>) -> String {
    storage.data_dir().to_string_lossy().into_owned()
}

#[tauri::command]
fn list_notes(storage: State<'_, Storage>) -> Result<Vec<Note>, String> {
    storage.list_notes()
}

#[tauri::command]
fn read_note(storage: State<'_, Storage>, id: String) -> Result<Note, String> {
    storage.read_note(&id)
}

/// Crée une note et ouvre sa fenêtre (async : créer une fenêtre dans une commande synchrone bloque sous Windows).
#[tauri::command]
async fn create_note(app: AppHandle, storage: State<'_, Storage>, project: Option<String>) -> Result<Note, String> {
    let note = storage.create_note(project)?;
    windows::open_note_window(&app, &note.metadata.id, true)?;
    on_data_changed(&app);
    Ok(note)
}

/// Sauvegarde la note et renvoie la version écrite (`updated_at` fixé par le backend, valeurs normalisées).
#[tauri::command]
fn save_note(app: AppHandle, storage: State<'_, Storage>, mut note: Note) -> Result<Note, String> {
    storage.save_note(&mut note)?;
    on_data_changed(&app);
    Ok(note)
}

/// Supprime le fichier de la note et détruit sa fenêtre.
#[tauri::command]
async fn delete_note(app: AppHandle, storage: State<'_, Storage>, id: String) -> Result<(), String> {
    storage.delete_note(&id)?;
    if let Some(w) = app.get_webview_window(&windows::label_for(&id)) {
        w.destroy().map_err(|e| e.to_string())?;
    }
    geometry::GeometryStore::forget(&app, &id);
    on_data_changed(&app);
    Ok(())
}

/// Ancre (`docked = true`) ou détache la note du bord droit de l'écran.
#[tauri::command]
async fn dock_note(app: AppHandle, id: String, docked: bool, pinned: bool) -> Result<(), String> {
    if docked { dock::dock(&app, &id, true) } else { dock::undock(&app, &id, pinned) }
}

/// Déploie ou rétracte une note ancrée (survol / clic / perte de focus).
#[tauri::command]
async fn dock_expand(app: AppHandle, id: String, expanded: bool) -> Result<(), String> {
    dock::set_expanded(&app, &id, expanded)
}

/// Déplace une note ancrée : languette le long du bord, ou note ouverte librement (voir `dock::drag`).
#[tauri::command]
async fn dock_drag(app: AppHandle, id: String, grab_x: f64, grab_y: f64, finish: bool) -> Result<(), String> {
    dock::drag(&app, &id, grab_x, grab_y, finish)
}

#[tauri::command]
fn load_config(storage: State<'_, Storage>) -> Result<AppConfig, String> {
    storage.load_config()
}

#[tauri::command]
fn save_config(app: AppHandle, storage: State<'_, Storage>, config: AppConfig) -> Result<(), String> {
    storage.save_config(&config)?;
    on_data_changed(&app);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Dossier ./data/ à côté de l'exécutable (créé s'il n'existe pas).
    let data_dir = storage::resolve_data_dir().expect("impossible de préparer le dossier ./data/");
    std::fs::create_dir_all(data_dir.join("webview")).expect("impossible de créer ./data/webview");
    let storage = Storage::new(data_dir).expect("impossible d'initialiser le stockage");

    let app = tauri::Builder::default()
        .setup(move |app| {
            app.manage(storage);
            app.manage(dock::DockRegistry::default());
            app.manage(urgency::UrgencyState::default());
            app.manage(geometry::GeometryStore::load(&app.state::<Storage>()));
            let handle = app.handle();
            tray::init(handle)?;

            // Au démarrage : une fenêtre par note correspondant au filtre ; une note vierge si le dossier est vide.
            let storage = app.state::<Storage>();
            if storage.list_notes()?.is_empty() {
                storage.create_note(None)?;
            }
            windows::apply_filter(handle)?;
            urgency::refresh(handle);
            urgency::spawn_timer(handle);
            Ok(())
        })
        // Fermer une note la masque : l'application continue de vivre dans le System Tray.
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } if windows::is_note_label(window.label()) => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => geometry::on_change(window),
            WindowEvent::Destroyed => dock::forget(window.app_handle(), window.label()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_data_dir,
            get_urgency,
            list_notes,
            read_note,
            create_note,
            save_note,
            delete_note,
            dock_note,
            dock_expand,
            dock_drag,
            load_config,
            save_config,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app, event| {
        // Plus aucune fenêtre (ex. dernière note supprimée) ne doit arrêter le processus ;
        // seul « Quitter » (app.exit) le fait.
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}

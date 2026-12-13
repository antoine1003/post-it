//! Icône de la zone de notification : clic gauche = afficher/masquer, clic droit = menu.

use crate::dock;
use crate::storage::Storage;
use crate::windows;
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const TRAY_ID: &str = "main";
const FILTER_PROJECT_PREFIX: &str = "filter:p:";

/// Liste des projets affichée dans le menu : permet de ne reconstruire le menu que si elle change.
#[derive(Default)]
pub struct MenuCache(Mutex<Vec<String>>);

fn err<E: ToString>(e: E) -> String {
    e.to_string()
}

fn build_menu(app: &AppHandle) -> Result<Menu<tauri::Wry>, String> {
    let storage = app.state::<Storage>();
    let config = storage.load_config()?;
    let projects = storage.all_projects()?;
    let filter = config.project_filter.as_deref();

    let submenu = Submenu::with_id(app, "filter", "Filtrer par projet", true).map_err(err)?;
    let check = |id: &str, label: &str, checked: bool| {
        CheckMenuItem::with_id(app, id, label, true, checked, None::<&str>).map_err(err)
    };
    submenu.append(&check("filter:all", "Toutes les notes", filter.is_none())?).map_err(err)?;
    submenu.append(&check("filter:none", "Sans projet", filter == Some(""))?).map_err(err)?;
    if !projects.is_empty() {
        submenu.append(&PredefinedMenuItem::separator(app).map_err(err)?).map_err(err)?;
    }
    for p in &projects {
        let id = format!("{FILTER_PROJECT_PREFIX}{p}");
        submenu.append(&check(&id, p, filter == Some(p.as_str()))?).map_err(err)?;
    }

    let item = |id: &str, label: &str| MenuItem::with_id(app, id, label, true, None::<&str>).map_err(err);
    let menu = Menu::new(app).map_err(err)?;
    menu.append(&item("new", "Nouvelle note")?).map_err(err)?;
    menu.append(&submenu).map_err(err)?;
    menu.append(&PredefinedMenuItem::separator(app).map_err(err)?).map_err(err)?;
    menu.append(&item("toggle", "Afficher / Masquer tout")?).map_err(err)?;
    menu.append(&item("retract", "Rétracter toutes les notes en marque-pages")?).map_err(err)?;
    menu.append(&PredefinedMenuItem::separator(app).map_err(err)?).map_err(err)?;
    menu.append(&item("quit", "Quitter")?).map_err(err)?;

    *app.state::<MenuCache>().0.lock().map_err(err)? = projects;
    Ok(menu)
}

/// Reconstruit le menu (état coché du filtre, liste des projets).
pub fn refresh(app: &AppHandle) -> Result<(), String> {
    let menu = build_menu(app)?;
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu)).map_err(err)?;
    }
    Ok(())
}

/// À appeler après chaque écriture : ne reconstruit le menu que si l'ensemble des projets a changé.
pub fn refresh_if_projects_changed(app: &AppHandle) {
    let current = app.state::<Storage>().all_projects();
    let changed = match (&current, app.state::<MenuCache>().0.lock()) {
        (Ok(now), Ok(cached)) => *now != *cached,
        _ => false,
    };
    if changed {
        if let Err(e) = refresh(app) {
            eprintln!("[tray] menu non mis à jour : {e}");
        }
    }
}

fn set_filter(app: &AppHandle, filter: Option<String>) -> Result<(), String> {
    let storage = app.state::<Storage>();
    let mut config = storage.load_config()?;
    config.project_filter = filter;
    storage.save_config(&config)?;
    windows::apply_filter(app)?;
    refresh(app)
}

fn on_menu_event(app: &AppHandle, id: &str) {
    let result = match id {
        "new" => windows::new_note(app),
        "toggle" => windows::toggle_all(app),
        "retract" => dock::dock_all(app),
        "quit" => {
            app.exit(0);
            Ok(())
        }
        "filter:all" => set_filter(app, None),
        "filter:none" => set_filter(app, Some(String::new())),
        other => match other.strip_prefix(FILTER_PROJECT_PREFIX) {
            Some(project) => set_filter(app, Some(project.to_string())),
            None => Ok(()),
        },
    };
    if let Err(e) = result {
        eprintln!("[tray] action « {id} » échouée : {e}");
    }
}

pub fn init(app: &AppHandle) -> Result<(), String> {
    app.manage(MenuCache::default());
    let menu = build_menu(app)?;
    let icon = app.default_window_icon().ok_or("icône par défaut introuvable")?.clone();

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("StickyBookmark")
        .menu(&menu)
        .show_menu_on_left_click(false)
        // Création de fenêtres WebView2 : hors du thread de l'event loop pour ne pas risquer de blocage.
        .on_menu_event(|app, event| {
            let (app, id) = (app.clone(), event.id().as_ref().to_string());
            std::thread::spawn(move || on_menu_event(&app, &id));
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                let app = tray.app_handle().clone();
                std::thread::spawn(move || {
                    if let Err(e) = windows::toggle_all(&app) {
                        eprintln!("[tray] bascule échouée : {e}");
                    }
                });
            }
        })
        .build(app)
        .map_err(err)?;
    Ok(())
}

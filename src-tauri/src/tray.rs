//! Icône de la zone de notification : clic gauche = afficher/masquer, clic droit = menu.

use crate::dock;
use crate::storage::Storage;
use crate::urgency::{Urgency, UrgencyState};
use crate::windows;
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::image::Image;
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
    let due_count = app.state::<UrgencyState>().summary().ids.len();
    if due_count > 0 {
        let label = format!("⚠ {due_count} {} à échéance", if due_count > 1 { "notes" } else { "note" });
        menu.append(&item("due", &label)?).map_err(err)?;
        menu.append(&PredefinedMenuItem::separator(app).map_err(err)?).map_err(err)?;
    }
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

/// Pastille d'alerte dessinée sur l'icône : orange (bientôt) ou rouge (aujourd'hui / en retard).
fn badged_icon(base: &Image<'_>, worst: Urgency) -> Image<'static> {
    let (w, h) = (base.width(), base.height());
    let mut rgba = base.rgba().to_vec();
    let color: [u8; 3] = if worst == Urgency::Soon { [245, 158, 11] } else { [220, 38, 38] };
    let (cx, cy, r) = (w as f32 * 0.70, h as f32 * 0.70, w.min(h) as f32 * 0.30);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let px = ((y * w + x) * 4) as usize;
            let paint = |rgba: &mut Vec<u8>, c: [u8; 3]| rgba[px..px + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            if d <= r * 0.78 {
                paint(&mut rgba, color);
            } else if d <= r {
                paint(&mut rgba, [255, 255, 255]); // liseré blanc : lisible sur fond clair comme sombre
            }
        }
    }
    Image::new_owned(rgba, w, h)
}

/// Met à jour le badge de l'icône, son infobulle et le menu après un changement d'échéances.
pub fn update_alert(app: &AppHandle) -> Result<(), String> {
    let summary = app.state::<UrgencyState>().summary();
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let base = app.default_window_icon().ok_or("icône par défaut introuvable")?;
        match summary.worst {
            Some(worst) => {
                tray.set_icon(Some(badged_icon(base, worst))).map_err(err)?;
                let n = summary.ids.len();
                let text = format!("StickyBookmark — {n} {} à échéance", if n > 1 { "notes" } else { "note" });
                tray.set_tooltip(Some(text)).map_err(err)?;
            }
            None => {
                tray.set_icon(Some(base.clone())).map_err(err)?;
                tray.set_tooltip(Some("StickyBookmark")).map_err(err)?;
            }
        }
    }
    refresh(app)
}

/// Affiche les notes à échéance (en déployant celles qui sont rangées sur le bord).
fn show_due_notes(app: &AppHandle) -> Result<(), String> {
    for id in app.state::<UrgencyState>().summary().ids {
        let w = windows::open_note_window(app, &id, true)?;
        w.show().map_err(err)?;
        if dock::is_docked(app, w.label()) {
            dock::set_expanded(app, &id, true)?;
        }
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
        "due" => show_due_notes(app),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_paints_bottom_right_only() {
        let base = Image::new_owned(vec![10u8; 32 * 32 * 4], 32, 32);
        let red = badged_icon(&base, Urgency::Overdue);
        let px = |img: &Image<'_>, x: usize, y: usize| img.rgba()[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4].to_vec();
        assert_eq!(px(&red, 22, 22), vec![220, 38, 38, 255]); // centre de la pastille
        assert_eq!(px(&red, 2, 2), vec![10, 10, 10, 10]); // le reste de l'icône est intact
        let orange = badged_icon(&base, Urgency::Soon);
        assert_eq!(px(&orange, 22, 22), vec![245, 158, 11, 255]);
    }
}

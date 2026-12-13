//! Mémorisation de la position et de la taille des notes entre deux lancements (data/windows.json).

use crate::dock;
use crate::storage::{Geometry, Storage};
use crate::windows::{is_note_label, LABEL_PREFIX};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

const WRITE_DEBOUNCE_MS: u64 = 400;
/// En dessous de ces tailles, la fenêtre est en transition (languette, réduction) : on n'enregistre pas.
const MIN_RECORDED: (u32, u32) = (200, 150);

pub struct GeometryStore {
    map: Mutex<HashMap<String, Geometry>>,
    generation: AtomicU64,
}

impl GeometryStore {
    pub fn load(storage: &Storage) -> Self {
        Self { map: Mutex::new(storage.load_geometry()), generation: AtomicU64::new(0) }
    }

    pub fn get(&self, id: &str) -> Option<Geometry> {
        self.map.lock().ok()?.get(id).copied()
    }

    fn persist_later(app: &AppHandle) {
        let my_gen = app.state::<GeometryStore>().generation.fetch_add(1, Ordering::SeqCst) + 1;
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(WRITE_DEBOUNCE_MS));
            let store = app.state::<GeometryStore>();
            if store.generation.load(Ordering::SeqCst) != my_gen {
                return; // un enregistrement plus récent prendra le relais
            }
            let Ok(snapshot) = store.map.lock().map(|m| m.clone()) else { return };
            if let Err(e) = app.state::<Storage>().save_geometry(&snapshot) {
                eprintln!("[geometry] {e}");
            }
        });
    }

    /// Mémorise l'ordonnée de la languette ; `fallback` crée l'entrée si la note n'a jamais été flottante.
    pub fn set_dock_y(app: &AppHandle, id: &str, y: i32, fallback: Geometry) {
        if let Ok(mut m) = app.state::<GeometryStore>().map.lock() {
            m.entry(id.to_string()).or_insert(fallback).dock_y = Some(y);
        }
        Self::persist_later(app);
    }

    pub fn forget(app: &AppHandle, id: &str) {
        let removed = app.state::<GeometryStore>().map.lock().map(|mut m| m.remove(id).is_some()).unwrap_or(false);
        if removed {
            Self::persist_later(app);
        }
    }
}

/// Appelé à chaque déplacement / redimensionnement d'une note.
pub fn on_change(window: &tauri::Window) {
    let label = window.label();
    let Some(id) = label.strip_prefix(LABEL_PREFIX).filter(|_| is_note_label(label)) else { return };
    let app = window.app_handle();
    // Ancrée ou en transition : ce n'est pas la position « flottante » à retenir.
    if dock::is_docked(app, label) || window.is_minimized().unwrap_or(false) {
        return;
    }
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else { return };
    if pos.x < -10_000 || size.width < MIN_RECORDED.0 || size.height < MIN_RECORDED.1 {
        return;
    }
    let changed = app
        .state::<GeometryStore>()
        .map
        .lock()
        .map(|mut m| {
            // On garde l'ordonnée de languette déjà mémorisée : elle ne dépend pas de la position flottante.
            let dock_y = m.get(id).and_then(|g| g.dock_y);
            let geometry = Geometry { x: pos.x, y: pos.y, width: size.width, height: size.height, dock_y };
            m.insert(id.to_string(), geometry) != Some(geometry)
        })
        .unwrap_or(false);
    if changed {
        GeometryStore::persist_later(app);
    }
}

/// Un coin de la barre de titre doit tomber sur un écran existant (écran débranché, résolution changée…).
fn is_on_screen(app: &AppHandle, g: &Geometry) -> bool {
    let probe = (g.x + 40, g.y + 10);
    app.available_monitors().unwrap_or_default().iter().any(|m| {
        let (p, s) = (m.position(), m.size());
        probe.0 >= p.x && probe.0 < p.x + s.width as i32 && probe.1 >= p.y && probe.1 < p.y + s.height as i32
    })
}

/// Applique la géométrie mémorisée (avant l'affichage de la fenêtre).
pub fn restore(app: &AppHandle, window: &WebviewWindow, id: &str) {
    let Some(g) = app.state::<GeometryStore>().get(id) else { return };
    if g.width >= MIN_RECORDED.0 && g.height >= MIN_RECORDED.1 {
        let _ = window.set_size(PhysicalSize::new(g.width, g.height));
    }
    if is_on_screen(app, &g) {
        let _ = window.set_position(PhysicalPosition::new(g.x, g.y));
    }
}

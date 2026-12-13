//! Mode « marque-page » : la note se range sur le bord droit de l'écran actif en ne laissant
//! dépasser qu'une languette, et glisse vers la gauche pour se déployer.
//!
//! États d'une fenêtre ancrée :
//! - *rétractée* : fenêtre réduite à la languette (`PAD + TAB_VISIBLE` px de large, `TAB_HEIGHT` de haut), collée au bord ;
//! - *déployée* : fenêtre à sa taille normale, glissée vers la gauche.
//!
//! Réduire la fenêtre (plutôt que de la laisser à moitié hors écran) évite qu'une zone transparente
//! intercepte les clics sur un écran voisin et permet d'empiler plusieurs languettes sans chevauchement.
//! Les positions et tailles sont en pixels physiques ; le survol (délais anti-rebond) est géré côté frontend.

use crate::windows::{label_for, note_windows, LABEL_PREFIX};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

/// Largeur visible de la languette (CSS px) : entre 18 et 24 px selon le cahier des charges.
const TAB_VISIBLE: f64 = 22.0;
/// Marge transparente autour de la carte (réservée à l'ombre), cf. `p-2` côté frontend.
const PAD: f64 = 8.0;
const TAB_HEIGHT: f64 = 112.0;
const TAB_GAP: f64 = 6.0;
const MIN_SIZE: (f64, f64) = (240.0, 200.0);
const ANIM_MS: u64 = 200;
const FRAME_MS: u64 = 12;

struct Entry {
    /// Position avant l'ancrage, restaurée au détachement.
    floating_pos: Option<PhysicalPosition<i32>>,
    /// Taille de la note déployée (celle qu'elle avait avant l'ancrage).
    expanded_size: PhysicalSize<u32>,
    dock_x: i32,
    dock_y: i32,
    retracted: bool,
    /// Incrémenté à chaque nouvelle animation : une animation périmée s'interrompt.
    generation: Arc<AtomicU64>,
}

/// Fenêtres actuellement ancrées (clé = label).
#[derive(Default)]
pub struct DockRegistry(Mutex<HashMap<String, Entry>>);

#[derive(Serialize, Clone)]
struct DockChanged {
    docked: bool,
    expanded: bool,
}

struct Area {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

fn err<E: ToString>(e: E) -> String {
    e.to_string()
}

fn px(css: f64, scale: f64) -> i32 {
    (css * scale).round() as i32
}

/// Zone de travail (hors barre des tâches) de l'écran où se trouve la fenêtre.
fn work_area(w: &WebviewWindow) -> Result<Area, String> {
    let monitor = match w.current_monitor().map_err(err)? {
        Some(m) => m,
        None => w.primary_monitor().map_err(err)?.ok_or("aucun écran détecté")?,
    };
    let r = monitor.work_area();
    Ok(Area {
        left: r.position.x,
        top: r.position.y,
        right: r.position.x + r.size.width as i32,
        bottom: r.position.y + r.size.height as i32,
    })
}

/// Première ordonnée libre, la plus proche de `preferred`, pour ne pas superposer deux languettes.
fn free_y(preferred: i32, a: &Area, tab_h: i32, taken: &[i32]) -> i32 {
    let gap = TAB_GAP as i32;
    let max_y = (a.bottom - tab_h).max(a.top);
    let wanted = preferred.clamp(a.top, max_y);
    let mut y = wanted;
    for _ in 0..=taken.len() {
        match taken.iter().find(|&&o| (y - o).abs() < tab_h + gap) {
            Some(&o) => y = o + tab_h + gap,
            None => break,
        }
    }
    if y > max_y { wanted } else { y }
}

fn emit(app: &AppHandle, label: &str, docked: bool, expanded: bool) {
    let _ = app.emit_to(label, "dock-changed", DockChanged { docked, expanded });
}

/// Glisse la fenêtre (ease-out cubique) sans bloquer l'UI. S'interrompt si une autre animation démarre.
fn animate<F>(w: WebviewWindow, from: (i32, i32), to: (i32, i32), generation: Arc<AtomicU64>, my_gen: u64, done: F)
where
    F: FnOnce(&WebviewWindow) + Send + 'static,
{
    std::thread::spawn(move || {
        let steps = ANIM_MS / FRAME_MS;
        for i in 1..=steps {
            if generation.load(Ordering::SeqCst) != my_gen {
                return;
            }
            let t = i as f64 / steps as f64;
            let e = 1.0 - (1.0 - t).powi(3);
            let x = from.0 + ((to.0 - from.0) as f64 * e).round() as i32;
            let y = from.1 + ((to.1 - from.1) as f64 * e).round() as i32;
            let _ = w.set_position(PhysicalPosition::new(x, y));
            std::thread::sleep(Duration::from_millis(FRAME_MS));
        }
        if generation.load(Ordering::SeqCst) == my_gen {
            done(&w);
        }
    });
}

fn window_of(app: &AppHandle, id: &str) -> Result<WebviewWindow, String> {
    app.get_webview_window(&label_for(id)).ok_or_else(|| format!("Fenêtre de la note {id} introuvable"))
}

/// Ancre la note sur le bord droit de son écran (rétractée). Sans effet si elle l'est déjà.
pub fn dock(app: &AppHandle, id: &str, animate_move: bool) -> Result<(), String> {
    let label = label_for(id);
    let w = window_of(app, id)?;
    let registry = app.state::<DockRegistry>();

    let already = registry.0.lock().map_err(err)?.get(&label).map(|e| e.retracted);
    match already {
        Some(true) => return Ok(()),
        Some(false) => return set_expanded(app, id, false),
        None => {}
    }

    let scale = w.scale_factor().map_err(err)?;
    let area = work_area(&w)?;
    let pos = w.outer_position().map_err(err)?;
    let size = w.inner_size().map_err(err)?;
    let win_w = px(PAD + TAB_VISIBLE, scale);
    let tab_h = px(TAB_HEIGHT, scale);
    let dock_x = area.right - win_w;

    let (dock_y, generation, my_gen) = {
        let mut reg = registry.0.lock().map_err(err)?;
        let taken: Vec<i32> = reg.values().filter(|e| e.dock_x == dock_x).map(|e| e.dock_y).collect();
        let dock_y = free_y(pos.y, &area, tab_h, &taken);
        let generation = Arc::new(AtomicU64::new(0));
        reg.insert(
            label.clone(),
            Entry {
                floating_pos: Some(pos),
                expanded_size: size,
                dock_x,
                dock_y,
                retracted: true,
                generation: generation.clone(),
            },
        );
        (dock_y, generation, 0)
    };

    // La languette doit rester visible : au premier plan quoi qu'il arrive, sans bordure de redimensionnement.
    w.set_min_size(None::<LogicalSize<f64>>).map_err(err)?;
    w.set_resizable(false).map_err(err)?;
    w.set_always_on_top(true).map_err(err)?;

    let finish = {
        let app = app.clone();
        let label = label.clone();
        move |w: &WebviewWindow| {
            let _ = w.set_size(PhysicalSize::new(win_w as u32, tab_h as u32));
            let _ = w.set_position(PhysicalPosition::new(dock_x, dock_y));
            emit(&app, &label, true, false);
        }
    };
    if animate_move {
        animate(w, (pos.x, pos.y), (dock_x, dock_y), generation, my_gen, finish);
    } else {
        finish(&w);
    }
    Ok(())
}

/// Détache la note du bord : taille et position d'origine, `pinned` rétablit l'état « premier plan ».
pub fn undock(app: &AppHandle, id: &str, pinned: bool) -> Result<(), String> {
    let label = label_for(id);
    let w = window_of(app, id)?;
    let entry = app.state::<DockRegistry>().0.lock().map_err(err)?.remove(&label);
    let Some(entry) = entry else { return Ok(()) };
    entry.generation.fetch_add(1, Ordering::SeqCst);

    let scale = w.scale_factor().map_err(err)?;
    let area = work_area(&w)?;
    let target = entry.floating_pos.unwrap_or_else(|| {
        let x = area.right - entry.expanded_size.width as i32 - px(48.0, scale);
        PhysicalPosition::new(x.max(area.left), entry.dock_y)
    });

    w.set_size(entry.expanded_size).map_err(err)?;
    w.set_position(target).map_err(err)?;
    w.set_min_size(Some(LogicalSize::new(MIN_SIZE.0, MIN_SIZE.1))).map_err(err)?;
    w.set_resizable(true).map_err(err)?;
    w.set_always_on_top(pinned).map_err(err)?;
    emit(app, &label, false, false);
    Ok(())
}

/// Déploie (`true`) ou rétracte (`false`) une note ancrée.
pub fn set_expanded(app: &AppHandle, id: &str, expanded: bool) -> Result<(), String> {
    let label = label_for(id);
    let w = window_of(app, id)?;
    let scale = w.scale_factor().map_err(err)?;
    let area = work_area(&w)?;
    let pos = w.outer_position().map_err(err)?;

    let (dock_x, dock_y, size, generation, my_gen) = {
        let registry = app.state::<DockRegistry>();
        let mut reg = registry.0.lock().map_err(err)?;
        let Some(e) = reg.get_mut(&label) else { return Ok(()) };
        if e.retracted == !expanded {
            return Ok(()); // déjà dans l'état demandé
        }
        e.retracted = !expanded;
        let my_gen = e.generation.fetch_add(1, Ordering::SeqCst) + 1;
        (e.dock_x, e.dock_y, e.expanded_size, e.generation.clone(), my_gen)
    };

    if expanded {
        let h = size.height as i32;
        let target_x = (area.right - size.width as i32).max(area.left);
        let target_y = dock_y.clamp(area.top, (area.bottom - h).max(area.top));
        // On agrandit d'abord (la partie en trop est hors écran, collée au bord) puis on fait glisser.
        w.set_size(size).map_err(err)?;
        emit(app, &label, true, true);
        animate(w, (pos.x, pos.y), (target_x, target_y), generation, my_gen, |_| {});
    } else {
        let win_w = px(PAD + TAB_VISIBLE, scale);
        let tab_h = px(TAB_HEIGHT, scale);
        let app = app.clone();
        animate(w, (pos.x, pos.y), (dock_x, dock_y), generation, my_gen, move |w| {
            let _ = w.set_size(PhysicalSize::new(win_w as u32, tab_h as u32));
            let _ = w.set_position(PhysicalPosition::new(dock_x, dock_y));
            emit(&app, &label, true, false);
        });
    }
    Ok(())
}

/// « Rétracter toutes les notes en marque-pages » (menu du tray).
pub fn dock_all(app: &AppHandle) -> Result<(), String> {
    for w in note_windows(app) {
        if let Some(id) = w.label().strip_prefix(LABEL_PREFIX) {
            dock(app, id, true)?;
        }
    }
    Ok(())
}

pub fn is_docked(app: &AppHandle, label: &str) -> bool {
    app.state::<DockRegistry>().0.lock().map(|r| r.contains_key(label)).unwrap_or(false)
}

/// À appeler quand une fenêtre disparaît.
pub fn forget(app: &AppHandle, label: &str) {
    if let Ok(mut reg) = app.state::<DockRegistry>().0.lock() {
        reg.remove(label);
    }
}

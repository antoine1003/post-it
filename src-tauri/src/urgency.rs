//! Échéances : une note est « urgente » quand sa date approche (ou est dépassée) alors qu'il reste du travail.
//! Le résultat alimente le point d'alerte des languettes, la pastille de date et le badge du tray.

use crate::note::Note;
use crate::storage::Storage;
use crate::{tray, windows};
use chrono::NaiveDate;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Urgency {
    None,
    /// À moins de `due_soon_days` jours.
    Soon,
    Today,
    Overdue,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct UrgencyInfo {
    pub urgency: Urgency,
    /// Jours restants (négatif = en retard). `None` si la note n'a pas de date.
    pub days: Option<i64>,
}

/// Reste-t-il quelque chose à faire ? Vrai s'il y a une case non cochée, ou aucune case du tout
/// (une note datée sans checklist reste une échéance). Faux quand toutes les cases sont cochées.
pub fn has_open_work(content: &str) -> bool {
    let (mut tasks, mut open) = (0, 0);
    for line in content.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("- [").or_else(|| t.strip_prefix("* [")) else { continue };
        let mut chars = rest.chars();
        let (Some(mark), Some(']')) = (chars.next(), chars.next()) else { continue };
        match mark {
            ' ' => {
                tasks += 1;
                open += 1;
            }
            'x' | 'X' => tasks += 1,
            _ => {}
        }
    }
    tasks == 0 || open > 0
}

pub fn classify(due: &str, today: NaiveDate, soon_days: i64, open_work: bool) -> UrgencyInfo {
    let Ok(date) = NaiveDate::parse_from_str(due, "%Y-%m-%d") else {
        return UrgencyInfo { urgency: Urgency::None, days: None };
    };
    let days = (date - today).num_days();
    let urgency = match days {
        _ if !open_work => Urgency::None,
        d if d < 0 => Urgency::Overdue,
        0 => Urgency::Today,
        d if d <= soon_days => Urgency::Soon,
        _ => Urgency::None,
    };
    UrgencyInfo { urgency, days: Some(days) }
}

fn info_for(note: &Note, today: NaiveDate, soon_days: i64) -> UrgencyInfo {
    match note.metadata.due_date.as_deref() {
        Some(due) => classify(due, today, soon_days, has_open_work(&note.content)),
        None => UrgencyInfo { urgency: Urgency::None, days: None },
    }
}

/// Dernier état connu, pour ne mettre à jour l'icône et le menu du tray que lorsqu'il change.
#[derive(Default)]
pub struct UrgencyState(Mutex<Summary>);

#[derive(Default, Clone, PartialEq)]
pub struct Summary {
    pub worst: Option<Urgency>,
    /// Notes à signaler (identifiants), les plus urgentes d'abord.
    pub ids: Vec<String>,
}

impl UrgencyState {
    pub fn summary(&self) -> Summary {
        self.0.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

pub fn for_note(app: &AppHandle, id: &str) -> Result<UrgencyInfo, String> {
    let storage = app.state::<Storage>();
    let soon = storage.load_config()?.due_soon_days as i64;
    Ok(info_for(&storage.read_note(id)?, chrono::Local::now().date_naive(), soon))
}

/// Recalcule l'urgence de toutes les notes, prévient les fenêtres et met à jour le tray.
pub fn refresh(app: &AppHandle) {
    if let Err(e) = try_refresh(app) {
        eprintln!("[urgency] {e}");
    }
}

fn try_refresh(app: &AppHandle) -> Result<(), String> {
    let storage = app.state::<Storage>();
    let soon = storage.load_config()?.due_soon_days as i64;
    let today = chrono::Local::now().date_naive();

    let mut urgent: Vec<(Urgency, i64, String)> = Vec::new();
    for note in storage.list_notes()? {
        let info = info_for(&note, today, soon);
        let id = note.metadata.id;
        let _ = app.emit_to(windows::label_for(&id), "urgency-changed", info);
        if info.urgency != Urgency::None {
            urgent.push((info.urgency, info.days.unwrap_or(0), id));
        }
    }
    urgent.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    let summary = Summary {
        worst: urgent.first().map(|u| u.0),
        ids: urgent.into_iter().map(|u| u.2).collect(),
    };
    let state = app.state::<UrgencyState>();
    let changed = {
        let mut guard = state.0.lock().map_err(|e| e.to_string())?;
        let changed = *guard != summary;
        *guard = summary;
        changed
    };
    if changed {
        tray::update_alert(app)?;
    }
    Ok(())
}

/// Réévalue chaque minute : le passage à minuit (« demain » devient « aujourd'hui ») est ainsi pris en compte.
pub fn spawn_timer(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        refresh(&app);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn classifies_by_distance() {
        let today = d("2026-12-13");
        let u = |due: &str| classify(due, today, 2, true).urgency;
        assert_eq!(u("2026-12-10"), Urgency::Overdue);
        assert_eq!(u("2026-12-12"), Urgency::Overdue);
        assert_eq!(u("2026-12-13"), Urgency::Today);
        assert_eq!(u("2026-12-14"), Urgency::Soon);
        assert_eq!(u("2026-12-15"), Urgency::Soon);
        assert_eq!(u("2026-12-16"), Urgency::None);
        assert_eq!(classify("2026-12-15", today, 2, true).days, Some(2));
        assert_eq!(classify("n'importe quoi", today, 2, true).days, None);
    }

    #[test]
    fn finished_work_is_never_urgent() {
        let today = d("2026-12-13");
        assert_eq!(classify("2026-12-01", today, 2, false).urgency, Urgency::None);
    }

    #[test]
    fn open_work_detection() {
        assert!(has_open_work("- [ ] a\n- [x] b"));
        assert!(!has_open_work("- [x] a\n- [X] b"));
        assert!(has_open_work("juste du texte"));
        assert!(has_open_work(""));
        assert!(has_open_work("  - [ ] indentée"));
        assert!(!has_open_work("- [x] a\n  * [x] imbriquée"));
    }
}

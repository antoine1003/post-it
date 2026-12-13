//! Modèle d'une note et (dé)sérialisation `.md` avec en-tête YAML (frontmatter).

use serde::{Deserialize, Serialize};

pub const ALLOWED_COLORS: [&str; 6] = ["yellow", "blue", "green", "pink", "purple", "slate"];
pub const DEFAULT_COLOR: &str = "yellow";

fn default_color() -> String {
    DEFAULT_COLOR.to_string()
}

/// Contenu de l'en-tête YAML de chaque note.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteMetadata {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub docked_edge: bool,
    /// Échéance des tâches de la note, au format `AAAA-MM-JJ`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(default)]
    pub updated_at: String,
}

/// Note complète échangée avec le frontend : métadonnées aplaties + corps Markdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    #[serde(flatten)]
    pub metadata: NoteMetadata,
    #[serde(default)]
    pub content: String,
}

impl NoteMetadata {
    /// Remet les valeurs dans un état cohérent (couleur inconnue, projet/titre vides, labels en double).
    pub fn normalize(&mut self) {
        if !ALLOWED_COLORS.contains(&self.color.as_str()) {
            self.color = default_color();
        }
        self.title = self.title.take().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
        self.project = self.project.take().map(|p| p.trim().to_string()).filter(|p| !p.is_empty());

        // Une date illisible est ignorée plutôt que de bloquer la lecture de la note.
        self.due_date = self
            .due_date
            .take()
            .filter(|d| chrono::NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").is_ok())
            .map(|d| d.trim().to_string());

        let mut seen: Vec<String> = Vec::new();
        for label in self.labels.drain(..) {
            let label = label.trim().trim_start_matches('#').trim().to_string();
            if !label.is_empty() && !seen.contains(&label) {
                seen.push(label);
            }
        }
        self.labels = seen;
    }
}

/// Un id sert de nom de fichier : on n'accepte que des caractères sûrs (pas de traversal de chemin).
pub fn validate_id(id: &str) -> Result<(), String> {
    let ok = !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok { Ok(()) } else { Err(format!("Identifiant de note invalide : {id:?}")) }
}

/// Sépare `---\n<yaml>\n---\n<corps>` en `(yaml, corps)`.
fn split_frontmatter(raw: &str) -> Result<(&str, &str), String> {
    let raw = raw.trim_start_matches('\u{feff}');
    let rest = raw
        .strip_prefix("---\r\n")
        .or_else(|| raw.strip_prefix("---\n"))
        .ok_or("En-tête YAML manquant (le fichier doit commencer par ---)")?;

    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            let body = &rest[offset + line.len()..];
            let body = body
                .strip_prefix("\r\n")
                .or_else(|| body.strip_prefix('\n'))
                .unwrap_or(body);
            return Ok((&rest[..offset], body));
        }
        offset += line.len();
    }
    Err("En-tête YAML non terminé (--- de fermeture introuvable)".to_string())
}

pub fn parse_note(raw: &str) -> Result<Note, String> {
    let (yaml, body) = split_frontmatter(raw)?;
    let mut metadata: NoteMetadata =
        serde_yaml::from_str(yaml).map_err(|e| format!("En-tête YAML invalide : {e}"))?;
    validate_id(&metadata.id)?;
    metadata.normalize();
    Ok(Note { metadata, content: body.to_string() })
}

pub fn serialize_note(note: &Note) -> Result<String, String> {
    let yaml = serde_yaml::to_string(&note.metadata)
        .map_err(|e| format!("Sérialisation YAML impossible : {e}"))?;
    Ok(format!("---\n{yaml}---\n\n{}", note.content))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Note {
        Note {
            metadata: NoteMetadata {
                id: "abc-123".into(),
                title: Some("Courses: \"urgent\"".into()),
                project: Some("Site Web".into()),
                labels: vec!["Urgent".into(), "Idée".into()],
                color: "blue".into(),
                pinned: true,
                docked_edge: false,
                due_date: Some("2026-03-04".into()),
                updated_at: "2026-01-01T10:00:00Z".into(),
            },
            content: "# Titre\n\n- [ ] tâche\n---\nsuite avec --- dedans\n".into(),
        }
    }

    #[test]
    fn roundtrip_preserves_everything() {
        let note = sample();
        let parsed = parse_note(&serialize_note(&note).unwrap()).unwrap();
        assert_eq!(parsed, note);
    }

    #[test]
    fn roundtrip_with_null_project_and_no_title() {
        let mut note = sample();
        note.metadata.project = None;
        note.metadata.title = None;
        let text = serialize_note(&note).unwrap();
        assert!(text.contains("project: null"));
        assert_eq!(parse_note(&text).unwrap(), note);
    }

    #[test]
    fn parses_crlf_and_bom() {
        let raw = "\u{feff}---\r\nid: x1\r\ncolor: pink\r\n---\r\n\r\nbonjour";
        let note = parse_note(raw).unwrap();
        assert_eq!(note.metadata.id, "x1");
        assert_eq!(note.metadata.color, "pink");
        assert_eq!(note.content, "bonjour");
    }

    #[test]
    fn unknown_color_and_missing_fields_fall_back_to_defaults() {
        let note = parse_note("---\nid: x2\ncolor: fuchsia\n---\n").unwrap();
        assert_eq!(note.metadata.color, "yellow");
        assert!(note.metadata.labels.is_empty());
        assert_eq!(note.metadata.project, None);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse_note("pas de frontmatter").is_err());
        assert!(parse_note("---\nid: x\n").is_err());
        assert!(parse_note("---\nid: ../evil\n---\n").is_err());
    }

    #[test]
    fn invalid_due_date_is_dropped() {
        let note = parse_note("---\nid: x3\ndue_date: demain\n---\n").unwrap();
        assert_eq!(note.metadata.due_date, None);
        let note = parse_note("---\nid: x4\ndue_date: 2026-12-31\n---\n").unwrap();
        assert_eq!(note.metadata.due_date.as_deref(), Some("2026-12-31"));
    }

    #[test]
    fn labels_are_cleaned() {
        let mut m = sample().metadata;
        m.labels = vec!["#Dev".into(), " Dev ".into(), "".into()];
        m.normalize();
        assert_eq!(m.labels, vec!["Dev".to_string()]);
    }
}

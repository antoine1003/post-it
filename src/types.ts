export type NoteColor = "yellow" | "blue" | "green" | "pink" | "purple" | "slate";

/** En-tête YAML d'une note (miroir de `NoteMetadata` côté Rust). */
export interface NoteMetadata {
  id: string;
  title?: string | null;
  project: string | null;
  labels: string[];
  color: NoteColor;
  pinned: boolean;
  docked_edge: boolean;
  /** Échéance des tâches, `AAAA-MM-JJ`. */
  due_date?: string | null;
  /** ISO timestamp, fixé par le backend à chaque sauvegarde. */
  updated_at: string;
}

/** Note complète : métadonnées aplaties + corps Markdown. */
export interface Note extends NoteMetadata {
  content: string;
}

export type Urgency = "none" | "soon" | "today" | "overdue";

/** Urgence calculée par le backend (échéance proche ET travail restant). */
export interface UrgencyInfo {
  urgency: Urgency;
  /** Jours restants, négatif = en retard ; null sans échéance. */
  days: number | null;
}

/** Miroir de `AppConfig` côté Rust (data/config.json). */
export interface AppConfig {
  version: number;
  projects: string[];
  /** null = toutes les notes, "" = sans projet, sinon nom du projet. */
  project_filter: string | null;
  /** Jours avant l'échéance à partir desquels la note est signalée. */
  due_soon_days: number;
}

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
  /** ISO timestamp, fixé par le backend à chaque sauvegarde. */
  updated_at: string;
}

/** Note complète : métadonnées aplaties + corps Markdown. */
export interface Note extends NoteMetadata {
  content: string;
}

/** Miroir de `AppConfig` côté Rust (data/config.json). */
export interface AppConfig {
  version: number;
  projects: string[];
  /** null = toutes les notes, "" = sans projet, sinon nom du projet. */
  project_filter: string | null;
}

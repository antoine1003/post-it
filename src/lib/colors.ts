import type { NoteColor } from "../types";

export const NOTE_COLORS: readonly NoteColor[] = ["yellow", "blue", "green", "pink", "purple", "slate"];

/** Pastille de sélection (couleur d'accent saturée, identique clair/sombre). */
export const COLOR_SWATCH: Record<NoteColor, string> = {
  yellow: "#facc15",
  blue: "#60a5fa",
  green: "#4ade80",
  pink: "#f472b6",
  purple: "#a78bfa",
  slate: "#94a3b8",
};

export const COLOR_LABEL: Record<NoteColor, string> = {
  yellow: "Jaune",
  blue: "Bleu",
  green: "Vert",
  pink: "Rose",
  purple: "Violet",
  slate: "Ardoise",
};

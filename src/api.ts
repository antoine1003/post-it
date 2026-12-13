import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, Note, UrgencyInfo } from "./types";

/** Wrappers typés autour des commandes Rust (stockage portable dans ./data/). */
export const api = {
  getDataDir: () => invoke<string>("get_data_dir"),
  listNotes: () => invoke<Note[]>("list_notes"),
  readNote: (id: string) => invoke<Note>("read_note", { id }),
  createNote: (project: string | null = null) => invoke<Note>("create_note", { project }),
  saveNote: (note: Note) => invoke<Note>("save_note", { note }),
  dockNote: (id: string, docked: boolean, pinned: boolean) => invoke<void>("dock_note", { id, docked, pinned }),
  dockExpand: (id: string, expanded: boolean) => invoke<void>("dock_expand", { id, expanded }),
  dockDrag: (id: string, grabX: number, grabY: number, finish: boolean) =>
    invoke<void>("dock_drag", { id, grabX, grabY, finish }),
  getUrgency: (id: string) => invoke<UrgencyInfo>("get_urgency", { id }),
  deleteNote: (id: string) => invoke<void>("delete_note", { id }),
  loadConfig: () => invoke<AppConfig>("load_config"),
  saveConfig: (config: AppConfig) => invoke<void>("save_config", { config }),
};

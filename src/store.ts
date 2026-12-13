import { create } from "zustand";
import { api } from "./api";
import type { AppConfig, Note, NoteMetadata, UrgencyInfo } from "./types";

const SAVE_DEBOUNCE_MS = 500;

/** Champs modifiables depuis l'UI (tout sauf id / updated_at). */
export type NotePatch = Partial<Pick<NoteMetadata, "title" | "project" | "labels" | "color" | "pinned" | "docked_edge" | "due_date">>;

interface NoteState {
  /** Métadonnées de la note affichée. Le corps Markdown n'est PAS dans le store (pas de re-rendu à la frappe). */
  meta: NoteMetadata | null;
  config: AppConfig | null;
  /** Projets connus : config.projects ∪ projets des notes existantes. */
  projects: string[];
  error: string | null;
  /** Urgence de l'échéance, calculée et poussée par le backend. */
  urgency: UrgencyInfo;
  setUrgency: (info: UrgencyInfo) => void;
  /** `noteId` : note de cette fenêtre (label `note-<id>`). Sans id (dev navigateur) : la plus récente. */
  init: (noteId: string | null) => Promise<void>;
  patch: (patch: NotePatch) => void;
  addProject: (name: string) => void;
  /** Appelé par l'éditeur à chaque modification. */
  contentChanged: () => void;
  flush: () => Promise<void>;
  /** Abandonne toute sauvegarde en attente (avant suppression, pour ne pas recréer le fichier). */
  discardPending: () => void;
}

// --- État hors React : le corps Markdown et le timer de sauvegarde ---
let initialContent = "";
let getContent: (() => string) | null = null;
let timer: ReturnType<typeof setTimeout> | null = null;
let dirty = false;
let saving: Promise<void> = Promise.resolve();

export const noteContent = {
  /** Contenu chargé depuis le disque (lu une seule fois par l'éditeur). */
  initial: () => initialContent,
  /** L'éditeur enregistre ici sa fonction de lecture du Markdown courant. */
  register: (fn: (() => string) | null) => {
    getContent = fn;
  },
};

const errMsg = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));

function unique(list: string[]): string[] {
  return [...new Set(list)].sort((a, b) => a.localeCompare(b, "fr", { sensitivity: "base" }));
}

export const useNoteStore = create<NoteState>((set, get) => {
  const schedule = () => {
    dirty = true;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => void get().flush(), SAVE_DEBOUNCE_MS);
  };

  return {
    meta: null,
    config: null,
    projects: [],
    error: null,
    urgency: { urgency: "none", days: null },
    setUrgency: (urgency) => set({ urgency }),

    init: async (noteId) => {
      try {
        const [notes, config] = await Promise.all([api.listNotes(), api.loadConfig()]);
        const note: Note = noteId ? await api.readNote(noteId) : (notes[0] ?? (await api.createNote()));
        const { content, ...meta } = note;
        initialContent = content;
        set({
          meta,
          config,
          projects: unique([...config.projects, ...notes.flatMap((n) => (n.project ? [n.project] : []))]),
          error: null,
        });
        api.getUrgency(note.id).then((u) => set({ urgency: u })).catch(() => undefined);
      } catch (e) {
        set({ error: errMsg(e) });
      }
    },

    patch: (patch) => {
      const { meta } = get();
      if (!meta) return;
      set({ meta: { ...meta, ...patch } });
      schedule();
    },

    addProject: (name) => {
      const clean = name.trim();
      const { config, projects } = get();
      if (!clean || !config) return;
      if (!projects.includes(clean)) {
        const next = { ...config, projects: unique([...config.projects, clean]) };
        set({ config: next, projects: unique([...projects, clean]) });
        api.saveConfig(next).catch((e: unknown) => set({ error: errMsg(e) }));
      }
      get().patch({ project: clean });
    },

    contentChanged: schedule,

    discardPending: () => {
      if (timer) clearTimeout(timer);
      timer = null;
      dirty = false;
    },

    flush: () => {
      if (timer) {
        clearTimeout(timer);
        timer = null;
      }
      // Les sauvegardes sont sérialisées pour ne jamais se doubler sur le même fichier.
      saving = saving.then(async () => {
        const { meta } = get();
        if (!dirty || !meta) return;
        dirty = false;
        try {
          const saved = await api.saveNote({ ...meta, content: getContent ? getContent() : initialContent });
          // On ne reprend que l'horodatage : le reste a pu changer pendant l'écriture.
          set((s) => (s.meta ? { meta: { ...s.meta, updated_at: saved.updated_at }, error: null } : s));
        } catch (e) {
          dirty = true;
          set({ error: errMsg(e) });
        }
      });
      return saving;
    },
  };
});

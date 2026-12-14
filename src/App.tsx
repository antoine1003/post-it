import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useNoteStore } from "./store";
import { TitleBar } from "./components/TitleBar";
import { ProjectBadge } from "./components/ProjectBadge";
import { NoteEditor } from "./components/NoteEditor";
import { TagsFooter } from "./components/TagsFooter";
import { DueDate } from "./components/DueDate";
import { DockTab } from "./components/DockTab";
import { useDock } from "./useDock";
import { useUrgencyEvents } from "./useUrgency";

function TitleInput() {
  const title = useNoteStore((s) => s.meta?.title ?? "");
  const patch = useNoteStore((s) => s.patch);
  return (
    <input
      value={title}
      onChange={(e) => patch({ title: e.target.value })}
      placeholder="Titre (optionnel)"
      className="min-w-0 flex-1 bg-transparent text-sm font-semibold outline-none placeholder:font-normal placeholder:text-[var(--fg-muted)]"
    />
  );
}

export default function App() {
  const ready = useNoteStore((s) => s.meta !== null);
  const color = useNoteStore((s) => s.meta?.color);
  const error = useNoteStore((s) => s.error);
  const dock = useDock();
  useUrgencyEvents();

  useEffect(() => {
    const label = getCurrentWindow().label;
    const noteId = label.startsWith("note-") ? label.slice("note-".length) : null;
    void useNoteStore.getState().init(noteId).then(() => {
      // Une note ancrée reste au premier plan (géré par le backend) ; sinon c'est l'épingle qui décide.
      const meta = useNoteStore.getState().meta;
      if (meta && !meta.docked_edge) void getCurrentWindow().setAlwaysOnTop(meta.pinned);
    });
    // Dernière chance d'écrire une modification en attente quand la fenêtre se ferme.
    const flush = () => void useNoteStore.getState().flush();
    window.addEventListener("beforeunload", flush);
    window.addEventListener("blur", flush);
    return () => {
      window.removeEventListener("beforeunload", flush);
      window.removeEventListener("blur", flush);
    };
  }, []);

  const retracted = ready && dock.docked && !dock.expanded;

  return (
    <>
      {retracted && (
        <div className="h-full" {...dock.handlers}>
          <DockTab onOpen={dock.openNow} onPress={dock.cancelOpen} />
        </div>
      )}
      {/* La carte est masquée, jamais démontée : démonter l'éditeur perdrait le texte saisi depuis
          l'ouverture, et la sauvegarde suivante écraserait le fichier avec l'ancien contenu.
          La marge de 8px laisse la place à l'ombre dans la fenêtre transparente. */}
      <div className={retracted ? "hidden" : "h-full p-2"} {...dock.handlers}>
        <div data-color={color} className="note-shell flex h-full flex-col overflow-hidden rounded-xl">
          <TitleBar onToggleDock={dock.toggleDock} />
          {ready ? (
            <>
              <div className="flex shrink-0 flex-col gap-1 px-2.5 pt-2">
                <div className="flex items-center gap-1.5">
                  <ProjectBadge />
                  <DueDate />
                </div>
                <TitleInput />
              </div>
              <NoteEditor />
              <TagsFooter />
            </>
          ) : (
            <div className="grid flex-1 place-items-center px-4 text-center text-xs text-[var(--fg-muted)]">
              {error ?? "Chargement…"}
            </div>
          )}
          {ready && error && (
            <div className="shrink-0 bg-red-500/80 px-2 py-0.5 text-[11px] text-white" role="alert">
              {error}
            </div>
          )}
        </div>
      </div>
    </>
  );
}

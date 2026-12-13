import { memo, useEffect, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { Check, ChevronDown, Folder, Plus } from "lucide-react";
import { useNoteStore } from "../store";

/** Badge « 📁 Projet » cliquable : rattache la note à un projet existant ou en crée un à la volée. */
export const ProjectBadge = memo(function ProjectBadge() {
  const project = useNoteStore((s) => s.meta?.project ?? null);
  const projects = useNoteStore((s) => s.projects);
  const patch = useNoteStore((s) => s.patch);
  const addProject = useNoteStore((s) => s.addProject);

  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState("");
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDown);
    return () => document.removeEventListener("mousedown", onDown);
  }, [open]);

  const choose = (value: string | null) => {
    patch({ project: value });
    setOpen(false);
  };

  const create = () => {
    if (!draft.trim()) return;
    addProject(draft);
    setDraft("");
    setOpen(false);
  };

  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") create();
    if (e.key === "Escape") setOpen(false);
  };

  const item = "flex w-full items-center gap-2 rounded-md px-2 py-1 text-left text-xs hover:bg-[var(--hairline)]";

  return (
    <div ref={rootRef} className="relative">
      <button
        onClick={() => setOpen((o) => !o)}
        className="inline-flex h-6 max-w-full items-center gap-1.5 rounded-full px-2.5 text-xs font-medium ring-1 ring-inset ring-black/5 transition hover:brightness-95 dark:ring-white/10 dark:hover:brightness-125"
        style={{ background: "var(--surface)", color: project ? "var(--fg)" : "var(--fg-muted)" }}
        aria-haspopup="listbox"
        aria-expanded={open}
      >
        <Folder size={12} />
        <span className="truncate">{project ?? "Aucun projet"}</span>
        <ChevronDown size={11} className="shrink-0 opacity-60" />
      </button>

      {open && (
        <div
          className="note-shell absolute left-0 top-full z-20 mt-1 w-48 rounded-lg p-1"
          style={{ background: "var(--bg)", backdropFilter: "none" }}
          role="listbox"
        >
          <div className="scroll-thin max-h-36 overflow-y-auto">
            <button className={item} onClick={() => choose(null)} role="option" aria-selected={project === null}>
              <span className="w-3">{project === null && <Check size={11} />}</span>
              <span className="text-[var(--fg-muted)]">Aucun projet</span>
            </button>
            {projects.map((p) => (
              <button key={p} className={item} onClick={() => choose(p)} role="option" aria-selected={project === p}>
                <span className="w-3">{project === p && <Check size={11} />}</span>
                <span className="truncate">{p}</span>
              </button>
            ))}
          </div>
          <div className="mt-1 flex items-center gap-1 border-t px-1 pt-1" style={{ borderColor: "var(--hairline)" }}>
            <input
              autoFocus
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={onKey}
              placeholder="Nouveau projet…"
              className="min-w-0 flex-1 bg-transparent px-1 py-0.5 text-xs outline-none placeholder:text-[var(--fg-muted)]"
            />
            <button
              onClick={create}
              disabled={!draft.trim()}
              aria-label="Créer le projet"
              className="grid h-5 w-5 place-items-center rounded-md hover:bg-[var(--hairline)] disabled:opacity-30"
            >
              <Plus size={12} />
            </button>
          </div>
        </div>
      )}
    </div>
  );
});

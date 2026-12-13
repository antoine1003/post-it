import { memo, useEffect, useState } from "react";
import type { PointerEvent, ReactNode } from "react";
import { Bookmark, EyeOff, Pin, Trash2 } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api } from "../api";
import { useNoteStore } from "../store";
import { useDockDrag } from "../useDockDrag";
import { COLOR_LABEL, COLOR_SWATCH, NOTE_COLORS } from "../lib/colors";

const iconBtn =
  "grid h-7 w-7 place-items-center rounded-md text-[var(--fg-muted)] transition hover:bg-[var(--hairline)] hover:text-[var(--fg)]";

/** Info-bulle immédiate (le `title` natif est lent et peu fiable dans une fenêtre sans bordure). */
function Tip({ label, align, children }: { label: string; align: "left" | "right"; children: ReactNode }) {
  return (
    <div className="group relative flex">
      {children}
      <span
        role="tooltip"
        className={`pointer-events-none absolute top-full z-30 mt-1 whitespace-nowrap rounded-md bg-neutral-900/95 px-2 py-1 text-[11px] font-medium text-white opacity-0 shadow-lg transition-opacity delay-0 group-hover:opacity-100 group-hover:delay-300 ${
          align === "right" ? "right-0" : "left-0"
        }`}
      >
        {label}
      </span>
    </div>
  );
}

/** Barre de titre 36px : drag, pastilles de couleur, épingle (always on top), marque-page, fermeture. */
export const TitleBar = memo(function TitleBar({ onToggleDock }: { onToggleDock: () => void }) {
  const color = useNoteStore((s) => s.meta?.color);
  const pinned = useNoteStore((s) => s.meta?.pinned ?? false);
  const docked = useNoteStore((s) => s.meta?.docked_edge ?? false);
  const patch = useNoteStore((s) => s.patch);

  // Note ancrée : la barre sert de poignée. On la déplace librement ; déposée près du bord droit elle reste ancrée.
  const drag = useDockDrag();
  const [confirmDelete, setConfirmDelete] = useState(false);

  // La confirmation de suppression expire seule si on ne clique pas une 2e fois.
  useEffect(() => {
    if (!confirmDelete) return;
    const t = setTimeout(() => setConfirmDelete(false), 3000);
    return () => clearTimeout(t);
  }, [confirmDelete]);

  const deleteNote = () => {
    const id = useNoteStore.getState().meta?.id;
    if (!confirmDelete) return setConfirmDelete(true);
    if (!id) return;
    useNoteStore.getState().discardPending();
    // Après l'attente d'une éventuelle écriture en cours, pour qu'elle ne ressuscite pas le fichier.
    void useNoteStore.getState().flush().then(() => api.deleteNote(id));
  };

  const togglePin = () => {
    patch({ pinned: !pinned });
    // Ancrée, la note reste au premier plan : l'épingle sert alors à la garder ouverte.
    if (!docked) void getCurrentWindow().setAlwaysOnTop(!pinned);
  };

  const pinLabel = pinned
    ? docked ? "Ne plus garder ouverte" : "Désépingler (premier plan)"
    : docked ? "Garder ouverte" : "Épingler au premier plan";

  return (
    <div
      {...(docked
        ? {
            ...drag,
            // Partout sauf sur les boutons (couleurs, épingle, etc.).
            onPointerDown: (e: PointerEvent<HTMLElement>) => {
              if (!(e.target as HTMLElement).closest("button")) drag.onPointerDown(e);
            },
            title: "Glisser pour déplacer · déposer près du bord droit pour rester ancrée",
          }
        : { "data-tauri-drag-region": true })}
      className={`flex h-9 shrink-0 items-center justify-between px-2.5 ${docked ? "cursor-grab touch-none active:cursor-grabbing" : ""}`}
      style={{ borderBottom: "1px solid var(--hairline)" }}
    >
      <div className="flex items-center gap-1.5" role="radiogroup" aria-label="Couleur de la note">
        {NOTE_COLORS.map((c) => (
          <Tip key={c} label={COLOR_LABEL[c]} align="left">
            <button
              role="radio"
              aria-checked={color === c}
              aria-label={COLOR_LABEL[c]}
              onClick={() => patch({ color: c })}
              className="h-4 w-4 rounded-full transition hover:scale-125"
              style={{
                background: COLOR_SWATCH[c],
                boxShadow:
                  color === c ? "0 0 0 1.5px var(--bg), 0 0 0 3px var(--fg-muted)" : "inset 0 0 0 1px rgba(0,0,0,0.15)",
              }}
            />
          </Tip>
        ))}
      </div>

      <div className="flex items-center gap-0.5">
        <Tip label={pinLabel} align="right">
          <button
            className={iconBtn}
            onClick={togglePin}
            aria-label={pinLabel}
            aria-pressed={pinned}
            style={pinned ? { color: "var(--accent)" } : undefined}
          >
            <Pin size={16} fill={pinned ? "currentColor" : "none"} />
          </button>
        </Tip>
        <Tip label={docked ? "Détacher du bord de l'écran" : "Ranger en marque-page (bord droit)"} align="right">
          <button
            className={iconBtn}
            onClick={onToggleDock}
            aria-label={docked ? "Détacher du bord de l'écran" : "Ranger en marque-page"}
            aria-pressed={docked}
            style={docked ? { color: "var(--accent)" } : undefined}
          >
            <Bookmark size={16} fill={docked ? "currentColor" : "none"} />
          </button>
        </Tip>
        <Tip label={confirmDelete ? "Cliquer encore pour supprimer" : "Supprimer la note"} align="right">
          <button
            className={`${iconBtn} ${confirmDelete ? "!bg-red-500/80 !text-white" : ""}`}
            onClick={deleteNote}
            aria-label="Supprimer la note"
          >
            <Trash2 size={16} />
          </button>
        </Tip>
        {/* La note reste vivante dans le System Tray ; la rouvrir : clic sur l'icône. */}
        <Tip label="Masquer (réafficher via l'icône du tray)" align="right">
          <button className={iconBtn} onClick={() => void getCurrentWindow().hide()} aria-label="Masquer la note">
            <EyeOff size={16} />
          </button>
        </Tip>
      </div>
    </div>
  );
});

import { memo, useEffect, useState } from "react";
import { Bookmark, EyeOff, Pin, PinOff, Trash2 } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api } from "../api";
import { useNoteStore } from "../store";
import { COLOR_LABEL, COLOR_SWATCH, NOTE_COLORS } from "../lib/colors";

const iconBtn =
  "grid h-5 w-5 place-items-center rounded-md text-[var(--fg-muted)] transition hover:bg-[var(--hairline)] hover:text-[var(--fg)] disabled:opacity-30 disabled:hover:bg-transparent";

/** Barre de titre 28px : drag, pastilles de couleur, épingle (always on top), marque-page, fermeture. */
export const TitleBar = memo(function TitleBar({ onToggleDock }: { onToggleDock: () => void }) {
  const color = useNoteStore((s) => s.meta?.color);
  const pinned = useNoteStore((s) => s.meta?.pinned ?? false);
  const docked = useNoteStore((s) => s.meta?.docked_edge ?? false);
  const patch = useNoteStore((s) => s.patch);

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

  return (
    <div
      data-tauri-drag-region
      className="flex h-7 shrink-0 items-center justify-between px-2"
      style={{ borderBottom: "1px solid var(--hairline)" }}
    >
      <div className="flex items-center gap-1.5" role="radiogroup" aria-label="Couleur de la note">
        {NOTE_COLORS.map((c) => (
          <button
            key={c}
            role="radio"
            aria-checked={color === c}
            aria-label={COLOR_LABEL[c]}
            title={COLOR_LABEL[c]}
            onClick={() => patch({ color: c })}
            className="h-3 w-3 rounded-full transition hover:scale-125"
            style={{
              background: COLOR_SWATCH[c],
              boxShadow: color === c ? "0 0 0 1.5px var(--bg), 0 0 0 3px var(--fg-muted)" : "inset 0 0 0 1px rgba(0,0,0,0.15)",
            }}
          />
        ))}
      </div>

      <div className="flex items-center gap-0.5">
        <button className={iconBtn} onClick={togglePin} title={pinned ? (docked ? "Ne plus garder ouverte" : "Désépingler") : docked ? "Garder ouverte" : "Épingler au premier plan"}>
          {pinned ? <PinOff size={13} /> : <Pin size={13} />}
        </button>
        <button
          className={iconBtn}
          onClick={onToggleDock}
          aria-pressed={docked}
          style={docked ? { color: "var(--accent)" } : undefined}
          title={docked ? "Détacher du bord de l'écran" : "Ranger en marque-page sur le bord droit"}
        >
          <Bookmark size={13} fill={docked ? "currentColor" : "none"} />
        </button>
        <button
          className={`${iconBtn} ${confirmDelete ? "!bg-red-500/80 !text-white" : ""}`}
          onClick={deleteNote}
          title={confirmDelete ? "Cliquer à nouveau pour supprimer définitivement" : "Supprimer la note"}
        >
          <Trash2 size={13} />
        </button>
        {/* La note reste vivante dans le System Tray ; la rouvrir : clic sur l'icône. */}
        <button className={iconBtn} onClick={() => void getCurrentWindow().hide()} title="Masquer">
          <EyeOff size={13} />
        </button>
      </div>
    </div>
  );
});

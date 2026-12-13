import { memo } from "react";
import { Bookmark } from "lucide-react";
import { useNoteStore } from "../store";
import { formatDue } from "../lib/dates";
import { useDockDrag } from "../useDockDrag";

interface Props {
  onOpen: () => void;
  /** Appui sur la languette (avant de savoir s'il s'agit d'un clic ou d'un glissement). */
  onPress: () => void;
}

/**
 * Languette de 22px (+8px de marge d'ombre) affichée quand la note est rétractée sur le bord droit.
 * Clic = déployer ; glisser verticalement = déplacer la languette le long du bord (le backend suit le curseur).
 */
export const DockTab = memo(function DockTab({ onOpen, onPress }: Props) {
  const color = useNoteStore((s) => s.meta?.color);
  const label = useNoteStore((s) => s.meta?.project ?? s.meta?.title ?? "");
  const initial = label.trim().charAt(0).toUpperCase();
  const due = useNoteStore((s) => s.meta?.due_date ?? null);
  const urgency = useNoteStore((s) => s.urgency.urgency);
  const alert = urgency !== "none" && due ? `Échéance : ${formatDue(due).toLowerCase()}` : null;

  const drag = useDockDrag({ onPress, onClick: onOpen });

  return (
    <div className="h-full py-2 pl-2" data-color={color}>
      <button
        {...drag}
        title={`${alert ? `⚠ ${alert} — ` : ""}${label || "Note"} — clic : ouvrir · glisser : déplacer`}
        className="relative flex h-full w-full cursor-grab touch-none flex-col items-center justify-center gap-1 rounded-l-xl text-white active:cursor-grabbing"
        style={{
          background: "var(--accent)",
          border: "1px solid var(--border)",
          borderRight: 0,
          boxShadow: "var(--shadow)",
          textShadow: "0 1px 2px rgba(0,0,0,0.35)",
        }}
      >
        {alert && (
          <span
            aria-label={alert}
            className={`absolute left-1/2 top-2 grid -translate-x-1/2 h-4 w-4 place-items-center rounded-full text-[10px] font-extrabold leading-none text-white ring-2 ring-white ${
              urgency === "soon" ? "bg-amber-500" : "animate-pulse bg-red-600"
            }`}
          >
            !
          </span>
        )}
        {initial ? <span className="text-xs font-bold">{initial}</span> : <Bookmark size={12} />}
      </button>
    </div>
  );
});

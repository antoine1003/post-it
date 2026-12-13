import { memo, useRef } from "react";
import { CalendarClock, X } from "lucide-react";
import { useNoteStore } from "../store";
import { formatDue } from "../lib/dates";
import type { Urgency } from "../types";

// Fond + liseré par niveau d'urgence ; neutre quand il n'y a rien à signaler.
const TONE: Record<Urgency, string> = {
  none: "ring-black/5 dark:ring-white/10",
  soon: "bg-amber-500/25 text-amber-900 ring-amber-500/40 dark:text-amber-200",
  today: "bg-red-500/25 text-red-900 ring-red-500/40 dark:text-red-200",
  overdue: "bg-red-500/25 text-red-900 ring-red-500/40 dark:text-red-200",
};

/** Pastille d'échéance : sélecteur de date natif, colorée selon l'urgence calculée par le backend. */
export const DueDate = memo(function DueDate() {
  const due = useNoteStore((s) => s.meta?.due_date ?? null);
  const urgency = useNoteStore((s) => s.urgency.urgency);
  const patch = useNoteStore((s) => s.patch);
  const input = useRef<HTMLInputElement>(null);

  const open = () => {
    const el = input.current;
    if (!el) return;
    try {
      el.showPicker();
    } catch {
      el.focus(); // repli si showPicker est refusé
    }
  };

  return (
    // Une seule pastille : le libellé ouvre le calendrier, la croix (intégrée) retire l'échéance.
    <div
      className={`relative inline-flex h-6 shrink-0 items-center rounded-full text-xs font-medium ring-1 ring-inset transition ${TONE[urgency]}`}
      style={urgency === "none" ? { background: "var(--surface)", color: due ? "var(--fg)" : "var(--fg-muted)" } : undefined}
    >
      <button
        onClick={open}
        title={due ? "Modifier l'échéance des tâches" : "Ajouter une échéance"}
        className={`flex h-full items-center gap-1.5 rounded-full pl-2.5 transition hover:bg-black/5 dark:hover:bg-white/10 ${
          due ? "pr-1.5" : "pr-2.5"
        }`}
      >
        <CalendarClock size={12} />
        <span>{due ? formatDue(due) : "Échéance"}</span>
      </button>
      {due && (
        <button
          onClick={() => patch({ due_date: null })}
          aria-label="Retirer l'échéance"
          title="Retirer l'échéance"
          className="mr-1 grid h-4 w-4 place-items-center rounded-full opacity-60 transition hover:bg-black/15 hover:opacity-100 dark:hover:bg-white/20"
        >
          <X size={10} strokeWidth={2.5} />
        </button>
      )}
      {/* Champ date natif, invisible : il ne sert qu'à ouvrir le calendrier du système. */}
      <input
        ref={input}
        type="date"
        tabIndex={-1}
        aria-hidden
        value={due ?? ""}
        onChange={(e) => patch({ due_date: e.target.value || null })}
        className="pointer-events-none absolute left-0 top-full h-0 w-0 opacity-0"
      />
    </div>
  );
});

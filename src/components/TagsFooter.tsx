import { memo, useState } from "react";
import type { KeyboardEvent } from "react";
import { X } from "lucide-react";
import { useNoteStore } from "../store";

/** Pied de note : labels (#Urgent, #Idée…). Entrée ou virgule pour ajouter, Retour arrière pour retirer le dernier. */
export const TagsFooter = memo(function TagsFooter() {
  const labels = useNoteStore((s) => s.meta?.labels);
  const patch = useNoteStore((s) => s.patch);
  const [draft, setDraft] = useState("");

  const current = labels ?? [];

  const commit = () => {
    const tag = draft.trim().replace(/^#+/, "").trim();
    setDraft("");
    if (tag && !current.includes(tag)) patch({ labels: [...current, tag] });
  };

  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" || e.key === ",") {
      e.preventDefault();
      commit();
    } else if (e.key === "Backspace" && !draft && current.length) {
      patch({ labels: current.slice(0, -1) });
    }
  };

  return (
    <div
      className="flex min-h-7 shrink-0 flex-wrap items-center gap-1 px-2.5 py-1"
      style={{ borderTop: "1px solid var(--hairline)" }}
    >
      {current.map((tag) => (
        <span
          key={tag}
          className="group flex items-center gap-0.5 rounded-full px-1.5 py-px text-[11px] font-medium"
          style={{ background: "var(--surface)", color: "var(--accent)" }}
        >
          #{tag}
          <button
            onClick={() => patch({ labels: current.filter((t) => t !== tag) })}
            aria-label={`Retirer ${tag}`}
            className="grid place-items-center opacity-40 hover:opacity-100"
          >
            <X size={10} />
          </button>
        </span>
      ))}
      <input
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={onKey}
        onBlur={commit}
        placeholder={current.length ? "" : "+ tag"}
        className="min-w-12 flex-1 bg-transparent text-[11px] outline-none placeholder:text-[var(--fg-muted)]"
      />
    </div>
  );
});

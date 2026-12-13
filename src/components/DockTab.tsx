import { memo } from "react";
import { Bookmark } from "lucide-react";
import { useNoteStore } from "../store";

interface Props {
  onOpen: () => void;
}

/** Languette de 22px (+8px de marge d'ombre) affichée quand la note est rétractée sur le bord droit. */
export const DockTab = memo(function DockTab({ onOpen }: Props) {
  const color = useNoteStore((s) => s.meta?.color);
  const label = useNoteStore((s) => s.meta?.project ?? s.meta?.title ?? "");
  const initial = label.trim().charAt(0).toUpperCase();

  return (
    <div className="h-full py-2 pl-2" data-color={color}>
      <button
        onClick={onOpen}
        title={label || "Note"}
        className="flex h-full w-full cursor-pointer flex-col items-center justify-center gap-1 rounded-l-xl text-white"
        style={{
          background: "var(--accent)",
          border: "1px solid var(--border)",
          borderRight: 0,
          boxShadow: "var(--shadow)",
          textShadow: "0 1px 2px rgba(0,0,0,0.35)",
        }}
      >
        {initial ? <span className="text-xs font-bold">{initial}</span> : <Bookmark size={12} />}
      </button>
    </div>
  );
});

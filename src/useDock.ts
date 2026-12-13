import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api } from "./api";
import { useNoteStore } from "./store";

const HOVER_OPEN_DELAY_MS = 150; // anti-rebond avant le déploiement
const HOVER_CLOSE_DELAY_MS = 300; // anti-clignotement avant la rétraction

interface DockChanged {
  docked: boolean;
  expanded: boolean;
}

/** L'utilisateur est-il en train d'écrire dans cette fenêtre ? (focus actif dans un champ ou l'éditeur) */
function isEditing(): boolean {
  const el = document.activeElement;
  return document.hasFocus() && el instanceof HTMLElement && (el.isContentEditable || el.matches("input, textarea"));
}

/**
 * Comportement « marque-page » côté frontend. Le backend gère la géométrie et l'animation ;
 * ici on décide QUAND déployer / rétracter, et `expanded` suit les événements `dock-changed`.
 */
export function useDock() {
  const id = useNoteStore((s) => s.meta?.id ?? null);
  const docked = useNoteStore((s) => s.meta?.docked_edge ?? false);
  const pinned = useNoteStore((s) => s.meta?.pinned ?? false);
  const [expanded, setExpanded] = useState(false);

  // Valeurs courantes lues par les timers sans les recréer à chaque rendu.
  const live = useRef({ id, docked, pinned, expanded, hovering: false });
  live.current = { ...live.current, id, docked, pinned, expanded };
  const openTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const closeTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearTimers = () => {
    if (openTimer.current) clearTimeout(openTimer.current);
    if (closeTimer.current) clearTimeout(closeTimer.current);
    openTimer.current = closeTimer.current = null;
  };

  const request = useCallback((value: boolean) => {
    const { id: noteId } = live.current;
    if (noteId) void api.dockExpand(noteId, value).catch(() => undefined);
  }, []);

  const scheduleRetract = useCallback(() => {
    if (closeTimer.current) clearTimeout(closeTimer.current);
    closeTimer.current = setTimeout(() => {
      const s = live.current;
      // Pas de rétraction si la souris est revenue, si on édite, ou si la note ouverte est épinglée.
      if (!s.docked || !s.expanded || s.hovering || s.pinned || isEditing()) return;
      request(false);
    }, HOVER_CLOSE_DELAY_MS);
  }, [request]);

  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<DockChanged>("dock-changed", ({ payload }) => {
      setExpanded(payload.expanded);
      if (payload.docked !== live.current.docked) useNoteStore.getState().patch({ docked_edge: payload.docked });
    });
    // Perdre le focus (clic ailleurs) ou le champ actif => on réévalue la rétraction.
    const onLeaveFocus = () => scheduleRetract();
    window.addEventListener("blur", onLeaveFocus);
    document.addEventListener("focusout", onLeaveFocus);
    return () => {
      void unlisten.then((fn) => fn());
      window.removeEventListener("blur", onLeaveFocus);
      document.removeEventListener("focusout", onLeaveFocus);
      clearTimers();
    };
  }, [scheduleRetract]);

  const onMouseEnter = () => {
    live.current.hovering = true;
    if (closeTimer.current) clearTimeout(closeTimer.current);
    if (live.current.docked && !live.current.expanded) {
      if (openTimer.current) clearTimeout(openTimer.current);
      openTimer.current = setTimeout(() => request(true), HOVER_OPEN_DELAY_MS);
    }
  };

  const onMouseLeave = () => {
    live.current.hovering = false;
    if (openTimer.current) clearTimeout(openTimer.current);
    scheduleRetract();
  };

  /** Clic sur la languette : déploiement immédiat. */
  const openNow = () => {
    if (openTimer.current) clearTimeout(openTimer.current);
    request(true);
  };

  /** Ancre / détache la note du bord droit. */
  const toggleDock = () => {
    const meta = useNoteStore.getState().meta;
    if (meta) void api.dockNote(meta.id, !meta.docked_edge, meta.pinned).catch(() => undefined);
  };

  return { docked, expanded, handlers: { onMouseEnter, onMouseLeave }, openNow, toggleDock };
}

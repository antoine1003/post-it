import { useRef } from "react";
import type { PointerEvent } from "react";
import { api } from "./api";
import { useNoteStore } from "./store";

/** En dessous de ce déplacement (px), l'appui reste un simple clic. */
const DRAG_THRESHOLD_PX = 4;

/** Partagé avec useDock : tant qu'on glisse, la note ne doit pas se rétracter. */
export const dragState = { active: false };

interface Press {
  screenY: number;
  grabX: number;
  grabY: number;
  dragging: boolean;
  frame: number | null;
}

/**
 * Glissement d'une note ancrée : languette (le long du bord) ou barre de titre (déplacement libre).
 * Le backend suit lui-même le curseur ; ici on distingue clic / glissement et on cadence les envois.
 */
export function useDockDrag(options: { onPress?: () => void; onClick?: () => void } = {}) {
  const { onPress, onClick } = options;
  const press = useRef<Press | null>(null);

  const send = (finish: boolean) => {
    const id = useNoteStore.getState().meta?.id;
    const p = press.current;
    if (id && p) void api.dockDrag(id, p.grabX, p.grabY, finish).catch(() => undefined);
  };

  const end = () => {
    const p = press.current;
    if (p?.frame != null) cancelAnimationFrame(p.frame);
    press.current = null;
    dragState.active = false;
  };

  return {
    onPointerDown: (e: PointerEvent<HTMLElement>) => {
      if (e.button !== 0) return;
      e.currentTarget.setPointerCapture(e.pointerId); // on continue de recevoir les mouvements hors de la fenêtre
      // clientX / clientY = point saisi, mesuré depuis le coin haut-gauche de la fenêtre (px CSS).
      press.current = { screenY: e.screenY, grabX: e.clientX, grabY: e.clientY, dragging: false, frame: null };
      onPress?.();
    },
    onPointerMove: (e: PointerEvent<HTMLElement>) => {
      const p = press.current;
      if (!p || (!p.dragging && Math.abs(e.screenY - p.screenY) < DRAG_THRESHOLD_PX)) return;
      p.dragging = true;
      dragState.active = true;
      // Au plus un envoi par image.
      p.frame ??= requestAnimationFrame(() => {
        p.frame = null;
        send(false);
      });
    },
    onPointerUp: (e: PointerEvent<HTMLElement>) => {
      const p = press.current;
      if (!p) return;
      e.currentTarget.releasePointerCapture(e.pointerId);
      if (p.frame != null) cancelAnimationFrame(p.frame);
      p.frame = null;
      if (p.dragging) send(true);
      else onClick?.();
      end();
    },
    onPointerCancel: end,
  };
}

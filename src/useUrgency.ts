import { useEffect } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useNoteStore } from "./store";
import type { UrgencyInfo } from "./types";

/** Reçoit l'urgence de la note (recalculée par le backend à chaque sauvegarde et chaque minute). */
export function useUrgencyEvents(): void {
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<UrgencyInfo>("urgency-changed", ({ payload }) =>
      useNoteStore.getState().setUrgency(payload),
    );
    return () => void unlisten.then((fn) => fn());
  }, []);
}

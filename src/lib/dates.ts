/** Date locale `AAAA-MM-JJ` → minuit local (évite le décalage UTC de `new Date("2026-12-13")`). */
function parseLocal(iso: string): Date {
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d);
}

/** Jours entre aujourd'hui et la date (négatif = passé). Même calcul que le backend (jours calendaires locaux). */
export function daysUntil(iso: string, now: Date = new Date()): number {
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  return Math.round((parseLocal(iso).getTime() - today.getTime()) / 86_400_000);
}

const shortFormat = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "short" });

/** Libellé relatif court : « Aujourd'hui », « Demain », « Dans 3 j », « En retard · 2 j », « 12 déc. ». */
export function formatDue(iso: string): string {
  const d = daysUntil(iso);
  if (d < 0) return `En retard · ${-d} j`;
  if (d === 0) return "Aujourd'hui";
  if (d === 1) return "Demain";
  if (d <= 6) return `Dans ${d} j`;
  return shortFormat.format(parseLocal(iso));
}

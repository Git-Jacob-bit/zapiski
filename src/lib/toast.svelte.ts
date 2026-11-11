import { api } from "./api";

export type Toast = { id: number; text: string; undo?: () => void };

/** Komunikaty na dole ekranu. Ostatni z „Cofnij” obsługuje też Ctrl+Z. */
export const toasts = $state<Toast[]>([]);

let nextId = 1;

export function toast(text: string, undo?: () => void, ms = 6000) {
  const t = { id: nextId++, text, undo };
  toasts.push(t);
  setTimeout(() => dismiss(t.id), ms);
}

export function dismiss(id: number) {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

/** Cofa ostatnią operację, jeśli jakaś czeka. Zwraca, czy coś cofnięto. */
export function undoLast(): boolean {
  const t = [...toasts].reverse().find((t) => t.undo);
  if (!t) return false;
  t.undo!();
  dismiss(t.id);
  return true;
}

const short = (s: string) => (s.length > 40 ? s.slice(0, 40) + "…" : s) || "Bez tytułu";

/** Usuwa wpis bez pytania „na pewno?” — zamiast tego daje kilka sekund na cofnięcie. */
export async function removeEntry(id: number) {
  const removed = await api.remove(id);
  toast(`Usunięto „${short(removed.entry.title)}”`, () => {
    api.restore(removed).catch((e) => toast(`Nie udało się przywrócić: ${e}`));
  });
}

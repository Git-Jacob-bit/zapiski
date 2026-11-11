// Atrapa backendu do pracy nad wyglądem w zwykłej przeglądarce (`pnpm dev`).
// Odwzorowuje zapytania z src-tauri/src/db.rs w uproszczeniu. Dane giną po odświeżeniu.

import type { Counts, Day, Entry, Fields, Kind } from "./api";
import { addDays, iso, today } from "./dates";

const listeners = new Set<() => void>();

export function subscribe(cb: () => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

const pad = (n: number) => String(n).padStart(2, "0");
const stamp = (d = new Date()) => `${iso(d)} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
const rel = (n: number) => iso(addDays(new Date(), n));

let nextId = 1;
function make(kind: Kind, title: string, body: string, created: string, due: string | null = null, time: string | null = null): Entry {
  return { id: nextId++, kind, title, body, dueDate: due, dueTime: time, doneAt: null, createdAt: created, updatedAt: created };
}

const t = today();
const entries: Entry[] = [
  make("task", "Odpisać na maila od księgowości", "", `${rel(-2)} 15:20:00`, rel(-1)),
  make("task", "Zamówić nowy zasilacz do laptopa", "", `${rel(-3)} 10:00:00`),
  make("task", "Przeczytać dokumentację nowego API", "", `${rel(-6)} 12:00:00`),
  make("note", "VPN po aktualizacji Windowsa", "Po aktualizacji klient przestaje łączyć.\nPomaga `ipconfig /flushdns` i ponowne wybranie profilu „Biuro”.\nNie trzeba restartu.", `${t} 09:12:00`),
  make("task", "Zadzwonić do Marka w sprawie faktury", "", `${t} 09:30:00`, t, "10:00"),
  make("task", "Przegląd PR-a z migracją bazy", "", `${t} 10:40:00`, t, "13:30"),
  make("note", "Ustalenia ze spotkania: nowy formularz", "Pole NIP opcjonalne, walidacja dopiero przy zapisie.\nTermin: koniec miesiąca.", `${t} 11:48:00`),
  make("task", "Demo dla klienta", "", `${rel(-1)} 16:00:00`, rel(1), "11:00"),
  make("task", "Raport miesięczny", "Szablon z poprzedniego kwartału jest na dysku.", `${rel(-1)} 16:05:00`, rel(3)),
];

function changed() {
  queueMicrotask(() => listeners.forEach((cb) => cb()));
}

function find(id: number): Entry {
  const e = entries.find((x) => x.id === id);
  if (!e) throw new Error(`Brak wpisu ${id}`);
  return e;
}

const isTask = (e: Entry) => e.kind === "task";
const visibleToday = (e: Entry) => !e.doneAt || e.doneAt.slice(0, 10) === today();
const byDue = (a: Entry, b: Entry) =>
  Number(!!a.doneAt) - Number(!!b.doneAt) ||
  (a.dueDate ?? "").localeCompare(b.dueDate ?? "") ||
  (a.dueTime ?? "99").localeCompare(b.dueTime ?? "99") ||
  a.id - b.id;
const fold = (s: string) =>
  s.toLowerCase().replace(/[ąćęłńóśźż]/g, (c) => "acelnoszz"["ąćęłńóśźż".indexOf(c)]);

export function handle(cmd: string, a: Record<string, unknown>): unknown {
  const day = today();
  switch (cmd) {
    case "add_entry": {
      const f = a.fields as Fields;
      if (a.kind === "task" && !f.title.trim()) throw new Error("Zadanie musi mieć treść");
      const e = make(a.kind as Kind, f.title.trim(), f.body, stamp(), f.dueDate, f.dueTime);
      entries.push(e);
      changed();
      return e;
    }
    case "update_entry": {
      const e = Object.assign(find(a.id as number), a.fields as Fields, { updatedAt: stamp() });
      e.title = e.title.trim();
      changed();
      return e;
    }
    case "set_done": {
      const e = find(a.id as number);
      e.doneAt = a.done ? stamp() : null;
      changed();
      return e;
    }
    case "delete_entry":
      entries.splice(entries.indexOf(find(a.id as number)), 1);
      changed();
      return null;
    case "day": {
      const date = a.date as string;
      const tasks = entries
        .filter(isTask)
        .filter((e) => e.dueDate === date || (date === day && e.dueDate !== null && e.dueDate < date && (!e.doneAt || e.doneAt.slice(0, 10) === date)))
        .sort(byDue);
      const stream = entries.filter((e) => e.createdAt.slice(0, 10) === date).sort((x, y) => x.createdAt.localeCompare(y.createdAt));
      return { tasks, stream } satisfies Day;
    }
    case "upcoming":
      return entries.filter((e) => isTask(e) && e.dueDate !== null && e.dueDate > day && visibleToday(e)).sort(byDue);
    case "undated":
      return entries.filter((e) => isTask(e) && e.dueDate === null && visibleToday(e)).sort((x, y) => y.id - x.id);
    case "notes":
      return entries.filter((e) => e.kind === "note").sort((x, y) => y.updatedAt.localeCompare(x.updatedAt));
    case "search": {
      const words = fold(a.query as string).split(/\s+/).filter(Boolean);
      if (!words.length) return [];
      return entries.filter((e) => words.every((w) => fold(`${e.title} ${e.body}`).includes(w))).slice(0, 50);
    }
    case "counts": {
      const open = entries.filter((e) => isTask(e) && !e.doneAt);
      return {
        today: open.filter((e) => e.dueDate !== null && e.dueDate <= day).length,
        upcoming: open.filter((e) => e.dueDate !== null && e.dueDate > day).length,
        undated: open.filter((e) => e.dueDate === null).length,
        notes: entries.filter((e) => e.kind === "note").length,
      } satisfies Counts;
    }
    case "shortcut_ok":
      return true;
    default:
      throw new Error(`Nieznana komenda: ${cmd}`);
  }
}

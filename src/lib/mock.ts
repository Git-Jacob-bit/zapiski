// Atrapa backendu do pracy nad wyglądem w zwykłej przeglądarce (`pnpm dev`).
// Odwzorowuje zapytania z src-tauri/core w uproszczeniu. Dane giną po odświeżeniu.

import type { Counts, Day, Entry, Fields, Kind, MapNode, MapSummary, Settings } from "./api";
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
  make("note", "VPN po aktualizacji Windowsa", "Po aktualizacji klient przestaje łączyć.\n\n## Co pomaga\n\n1. Rozłączyć VPN.\n2. W terminalu:\n\n```\nipconfig /flushdns\n```\n\n3. Wybrać ponownie profil **Biuro**.\n\n- [x] sprawdzone na laptopie\n- [ ] sprawdzić na stacjonarnym", `${t} 09:12:00`),
  make("task", "Zadzwonić do Marka w sprawie faktury", "", `${t} 09:30:00`, t, "10:00"),
  make("task", "Przegląd PR-a z migracją bazy", "", `${t} 10:40:00`, t, "13:30"),
  make("note", "Ustalenia ze spotkania: nowy formularz", "Pole NIP opcjonalne, walidacja dopiero przy zapisie.\nTermin: koniec miesiąca.", `${t} 11:48:00`),
  make("task", "Demo dla klienta", "", `${rel(-1)} 16:00:00`, rel(1), "11:00"),
  make("task", "Raport miesięczny", "Szablon z poprzedniego kwartału jest na dysku.", `${rel(-1)} 16:05:00`, rel(3)),
];

type StoredNode = { id: number; mapId: number; parentId: number | null; position: number; text: string; entryId: number | null };
let nextMap = 1;
let nextNode = 1;
const maps: { id: number; updatedAt: string }[] = [];
let nodes: StoredNode[] = [];
let reminders = true;

function node(id: number): StoredNode {
  const n = nodes.find((x) => x.id === id);
  if (!n) throw new Error(`Brak węzła ${id}`);
  return n;
}
const root = (mapId: number) => nodes.find((n) => n.mapId === mapId && n.parentId === null)!;
function shift(parentId: number, from: number, by: number) {
  for (const n of nodes) if (n.parentId === parentId && n.position >= from) n.position += by;
}
function touch(mapId: number) {
  maps.find((m) => m.id === mapId)!.updatedAt = stamp();
  changed();
}

// Przykładowa mapa.
{
  maps.push({ id: nextMap++, updatedAt: `${t} 08:00:00` });
  const add = (parentId: number | null, position: number, text: string) => {
    nodes.push({ id: nextNode, mapId: 1, parentId, position, text, entryId: null });
    return nextNode++;
  };
  const r = add(null, 0, "Migracja serwera plików");
  const backup = add(r, 0, "Backup przed");
  add(backup, 0, "Pełny obraz dysku");
  add(backup, 1, "Sprawdzić odtworzenie");
  add(r, 1, "Uprawnienia grup");
  const risks = add(r, 2, "Ryzyka");
  add(risks, 0, "Długie ścieżki > 260 znaków");
  add(r, 3, "Kogo uprzedzić?");
}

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
    case "delete_entry": {
      const e = find(a.id as number);
      entries.splice(entries.indexOf(e), 1);
      const linked = nodes.filter((n) => n.entryId === e.id);
      for (const n of linked) n.entryId = null;
      changed();
      return { entry: { ...e }, nodes: linked.map((n) => n.id) };
    }
    case "restore_entry": {
      const r = a.removed as { entry: Entry; nodes: number[] };
      const e = { ...r.entry, id: entries.some((x) => x.id === r.entry.id) ? nextId++ : r.entry.id };
      entries.push(e);
      for (const n of nodes) if (r.nodes.includes(n.id) && n.entryId === null) n.entryId = e.id;
      changed();
      return e;
    }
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
        maps: maps.length,
      } satisfies Counts;
    }
    case "maps":
      return maps
        .map((m): MapSummary => ({ ...m, title: root(m.id).text, nodes: nodes.filter((n) => n.mapId === m.id).length }))
        .sort((x, y) => y.updatedAt.localeCompare(x.updatedAt));
    case "map_create": {
      const id = nextMap++;
      maps.push({ id, updatedAt: stamp() });
      nodes.push({ id: nextNode++, mapId: id, parentId: null, position: 0, text: (a.title as string).trim(), entryId: null });
      changed();
      return id;
    }
    case "map_delete":
      maps.splice(maps.findIndex((m) => m.id === a.id), 1);
      nodes = nodes.filter((n) => n.mapId !== a.id);
      changed();
      return null;
    case "map_nodes":
      return nodes
        .filter((n) => n.mapId === a.mapId)
        .map((n): MapNode => {
          const e = entries.find((x) => x.id === n.entryId);
          return { id: n.id, parentId: n.parentId, position: n.position, text: e?.title ?? n.text, entryId: e?.id ?? null, done: !!e?.doneAt, dueDate: e?.dueDate ?? null };
        })
        .sort((x, y) => Number(x.parentId !== null) - Number(y.parentId !== null) || (x.parentId ?? 0) - (y.parentId ?? 0) || x.position - y.position);
    case "node_add": {
      const parent = node(a.parentId as number);
      shift(parent.id, a.position as number, 1);
      const id = nextNode++;
      nodes.push({ id, mapId: parent.mapId, parentId: parent.id, position: a.position as number, text: a.text as string, entryId: null });
      touch(parent.mapId);
      return id;
    }
    case "node_set_text": {
      const n = node(a.id as number);
      n.text = a.text as string;
      const e = entries.find((x) => x.id === n.entryId);
      if (e) e.title = n.text.trim();
      touch(n.mapId);
      return null;
    }
    case "node_move": {
      const n = node(a.id as number);
      shift(n.parentId!, n.position + 1, -1);
      shift(a.parentId as number, a.position as number, 1);
      n.parentId = a.parentId as number;
      n.position = a.position as number;
      touch(n.mapId);
      return null;
    }
    case "node_delete": {
      const n = node(a.id as number);
      const doomed = new Set([n.id]);
      for (let grew = true; grew; ) {
        grew = false;
        for (const c of nodes) if (c.parentId !== null && doomed.has(c.parentId) && !doomed.has(c.id)) (doomed.add(c.id), (grew = true));
      }
      nodes = nodes.filter((x) => !doomed.has(x.id));
      shift(n.parentId!, n.position + 1, -1);
      touch(n.mapId);
      return null;
    }
    case "node_set_task": {
      const n = node(a.id as number);
      const f = a.task as Fields | null;
      if (f && n.entryId === null) {
        const e = make("task", f.title.trim(), f.body, stamp(), f.dueDate, f.dueTime);
        entries.push(e);
        n.entryId = e.id;
        n.text = e.title;
      } else if (!f && n.entryId !== null) {
        entries.splice(entries.findIndex((e) => e.id === n.entryId), 1);
        n.entryId = null;
      }
      touch(n.mapId);
      return null;
    }
    case "settings":
      return { reminders, dataDir: "/home/ty/.local/share/pl.zapiski.notes", backups: 3, lastBackup: today(), shortcutOk: true } satisfies Settings;
    case "set_reminders":
      reminders = a.on as boolean;
      return null;
    case "export_markdown":
      return `${a.dir}/Zapiski ${today()}`;
    case "open_folder":
      return null;
    default:
      throw new Error(`Nieznana komenda: ${cmd}`);
  }
}

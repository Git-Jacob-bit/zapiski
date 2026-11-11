import { invoke } from "@tauri-apps/api/core";
import { LogicalSize } from "@tauri-apps/api/dpi";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

export type Kind = "task" | "note";

export type Entry = {
  id: number;
  kind: Kind;
  title: string;
  body: string;
  dueDate: string | null;
  dueTime: string | null;
  doneAt: string | null;
  createdAt: string;
  updatedAt: string;
};

export type Fields = Pick<Entry, "title" | "body" | "dueDate" | "dueTime">;
export type Day = { tasks: Entry[]; stream: Entry[] };
export type Counts = { today: number; upcoming: number; undated: number; notes: number };

/** Poza Tauri (`pnpm dev` w zwykłej przeglądarce) działa atrapa z danymi w pamięci. */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (inTauri) return invoke<T>(cmd, args);
  const mock = await import("./mock");
  return mock.handle(cmd, args) as T;
}

export const api = {
  add: (kind: Kind, fields: Fields) => call<Entry>("add_entry", { kind, fields }),
  update: (id: number, fields: Fields) => call<Entry>("update_entry", { id, fields }),
  setDone: (id: number, done: boolean) => call<Entry>("set_done", { id, done }),
  remove: (id: number) => call<void>("delete_entry", { id }),
  day: (date: string) => call<Day>("day", { date }),
  upcoming: () => call<Entry[]>("upcoming"),
  undated: () => call<Entry[]>("undated"),
  notes: () => call<Entry[]>("notes"),
  search: (query: string) => call<Entry[]>("search", { query }),
  counts: () => call<Counts>("counts"),
  shortcutOk: () => call<boolean>("shortcut_ok"),
};

/** Wywołuje `cb` po każdej zmianie danych, także z innego okna. Zwraca funkcję odpinającą. */
export async function onChanged(cb: () => void): Promise<() => void> {
  if (inTauri) return listen("entries-changed", () => cb());
  return (await import("./mock")).subscribe(cb);
}

export const autostart = {
  async get(): Promise<boolean | null> {
    if (!inTauri) return null;
    try {
      return await (await import("@tauri-apps/plugin-autostart")).isEnabled();
    } catch {
      return null;
    }
  },
  async set(on: boolean): Promise<boolean> {
    const a = await import("@tauri-apps/plugin-autostart");
    await (on ? a.enable() : a.disable());
    return a.isEnabled();
  },
};

/** "main" albo "capture". W przeglądarce: `?window=capture`. */
export function windowLabel(): string {
  if (inTauri) return getCurrentWindow().label;
  return new URLSearchParams(location.search).get("window") ?? "main";
}

const CAPTURE_WIDTH = 560;
const noop = () => {};

export const captureWindow = {
  hide: () => (inTauri ? getCurrentWindow().hide() : Promise.resolve()),
  setHeight: (h: number) =>
    inTauri ? getCurrentWindow().setSize(new LogicalSize(CAPTURE_WIDTH, h)) : Promise.resolve(),
  onShown: (cb: () => void) =>
    inTauri ? listen("capture-shown", () => cb()) : Promise.resolve(noop),
  onBlur: (cb: () => void) =>
    inTauri
      ? getCurrentWindow().onFocusChanged(({ payload: focused }) => {
          if (!focused) cb();
        })
      : Promise.resolve(noop),
};

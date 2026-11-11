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
/** Usunięty wpis i węzły map, które na niego wskazywały — do „Cofnij”. */
export type Removed = { entry: Entry; nodes: number[] };
export type Day = { tasks: Entry[]; stream: Entry[] };
export type Counts = { today: number; upcoming: number; undated: number; notes: number; maps: number };

export type MapSummary = { id: number; title: string; nodes: number; updatedAt: string };
export type MapNode = {
  id: number;
  parentId: number | null;
  position: number;
  text: string;
  entryId: number | null;
  done: boolean;
  dueDate: string | null;
};

export type Settings = {
  reminders: boolean;
  dataDir: string;
  backups: number;
  lastBackup: string | null;
  shortcutOk: boolean;
};

/** Poza Tauri (`pnpm dev` w zwykłej przeglądarce) działa atrapa z danymi w pamięci. */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** Telefon albo wąskie okno — inny układ. */
export const isMobile = typeof navigator !== "undefined" && /Android|iPhone|iPad/i.test(navigator.userAgent);

async function call<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (inTauri) return invoke<T>(cmd, args);
  const mock = await import("./mock");
  return mock.handle(cmd, args) as T;
}

export const api = {
  add: (kind: Kind, fields: Fields) => call<Entry>("add_entry", { kind, fields }),
  update: (id: number, fields: Fields) => call<Entry>("update_entry", { id, fields }),
  setDone: (id: number, done: boolean) => call<Entry>("set_done", { id, done }),
  /** Zwraca usunięty wpis — do przycisku „Cofnij”. */
  remove: (id: number) => call<Removed>("delete_entry", { id }),
  restore: (removed: Removed) => call<Entry>("restore_entry", { removed }),
  day: (date: string) => call<Day>("day", { date }),
  upcoming: () => call<Entry[]>("upcoming"),
  undated: () => call<Entry[]>("undated"),
  notes: () => call<Entry[]>("notes"),
  search: (query: string) => call<Entry[]>("search", { query }),
  counts: () => call<Counts>("counts"),

  maps: () => call<MapSummary[]>("maps"),
  mapCreate: (title: string) => call<number>("map_create", { title }),
  mapDelete: (id: number) => call<void>("map_delete", { id }),
  mapNodes: (mapId: number) => call<MapNode[]>("map_nodes", { mapId }),
  nodeAdd: (parentId: number, position: number, text: string) => call<number>("node_add", { parentId, position, text }),
  nodeSetText: (id: number, text: string) => call<void>("node_set_text", { id, text }),
  nodeMove: (id: number, parentId: number, position: number) => call<void>("node_move", { id, parentId, position }),
  nodeDelete: (id: number) => call<void>("node_delete", { id }),
  nodeSetTask: (id: number, task: Fields | null) => call<void>("node_set_task", { id, task }),

  settings: () => call<Settings>("settings"),
  setReminders: (on: boolean) => call<void>("set_reminders", { on }),
  exportMarkdown: (dir: string) => call<string>("export_markdown", { dir }),
  openFolder: (which: "data" | "backups" | string) => call<void>("open_folder", { which }),
  openUrl: (url: string) => (inTauri ? call<void>("open_url", { url }) : Promise.resolve(void window.open(url, "_blank"))),
};

/** Wywołuje `cb` po każdej zmianie danych, także z innego okna. Zwraca funkcję odpinającą. */
export async function onChanged(cb: () => void): Promise<() => void> {
  if (inTauri) return listen("data-changed", () => cb());
  return (await import("./mock")).subscribe(cb);
}

export const autostart = {
  async get(): Promise<boolean | null> {
    if (!inTauri || isMobile) return null;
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

/** Pyta system o zgodę na powiadomienia (Android); na komputerze zwykle od razu jest. */
export async function ensureNotifications(): Promise<boolean> {
  if (!inTauri) return true;
  const n = await import("@tauri-apps/plugin-notification");
  if (await n.isPermissionGranted()) return true;
  return (await n.requestPermission()) === "granted";
}

/** Okno wyboru folderu. `null`, gdy anulowano. */
export async function pickFolder(): Promise<string | null> {
  if (!inTauri) return "/tmp/eksport";
  const { open } = await import("@tauri-apps/plugin-dialog");
  const dir = await open({ directory: true, title: "Gdzie zapisać eksport?" });
  return typeof dir === "string" ? dir : null;
}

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

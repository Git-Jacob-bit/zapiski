<script lang="ts">
  import { onMount } from "svelte";
  import { api, ensureNotifications, onChanged, type Counts, type Entry } from "./api";
  import { addDays, fromIso, iso, today } from "./dates";
  import DayView from "./DayView.svelte";
  import Icon from "./Icon.svelte";
  import MapsView from "./MapsView.svelte";
  import NotesView from "./NotesView.svelte";
  import Search from "./Search.svelte";
  import SettingsView from "./SettingsView.svelte";
  import TaskList from "./TaskList.svelte";
  import Toasts from "./Toasts.svelte";
  import { undoLast } from "./toast.svelte";

  type View =
    | { name: "day"; date: string }
    | { name: "upcoming" }
    | { name: "undated" }
    | { name: "notes"; id: number | null }
    | { name: "maps"; id: number | null }
    | { name: "settings" };

  let view = $state<View>({ name: "day", date: today() });
  /** Rośnie po każdej zmianie danych; widoki wtedy przeładowują listy. */
  let version = $state(0);
  let counts = $state<Counts>({ today: 0, upcoming: 0, undated: 0, notes: 0, maps: 0 });
  let searchOpen = $state(false);
  let knownToday = today();

  function refresh() {
    version++;
    api.counts().then((c) => (counts = c));
  }

  onMount(() => {
    refresh();
    const unlisten = onChanged(refresh);
    // Android 13+ wymaga zgody na powiadomienia; przypomnienia są domyślnie włączone.
    api.settings().then((s) => s.reminders && ensureNotifications()).catch(() => {});

    // Okno bywa otwarte całymi dniami: po północy „Dziś” przechodzi na nowy dzień.
    const onFocus = () => {
      const t = today();
      if (t !== knownToday) {
        if (view.name === "day" && view.date === knownToday) view = { name: "day", date: t };
        knownToday = t;
      }
      refresh();
    };
    window.addEventListener("focus", onFocus);
    return () => {
      unlisten.then((off) => off());
      window.removeEventListener("focus", onFocus);
    };
  });

  async function newNote() {
    const note = await api.add("note", { title: "", body: "", dueDate: null, dueTime: null });
    view = { name: "notes", id: note.id };
  }

  function open(e: Entry) {
    searchOpen = false;
    if (e.kind === "note") view = { name: "notes", id: e.id };
    else if (e.dueDate) view = { name: "day", date: e.dueDate };
    else view = { name: "undated" };
  }

  function isTyping(target: EventTarget | null) {
    return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;
  }

  function onkeydown(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    if (mod && key === "k") {
      e.preventDefault();
      searchOpen = true;
    } else if (mod && key === "z" && !isTyping(e.target)) {
      if (undoLast()) e.preventDefault();
    } else if (mod && key === "n") {
      e.preventDefault();
      newNote();
    } else if (e.altKey && view.name === "day" && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      view = { name: "day", date: iso(addDays(fromIso(view.date), e.key === "ArrowLeft" ? -1 : 1)) };
    }
  }

  const onToday = $derived(view.name === "day" && view.date === today());

  type NavItem = { label: string; short: string; icon: "today" | "next" | "inbox" | "note" | "map"; count: number; active: boolean; go: () => void };
  const nav = $derived<NavItem[]>([
    { label: "Dziś", short: "Dziś", icon: "today", count: counts.today, active: onToday, go: () => (view = { name: "day", date: today() }) },
    { label: "Nadchodzące", short: "Później", icon: "next", count: counts.upcoming, active: view.name === "upcoming", go: () => (view = { name: "upcoming" }) },
    { label: "Bez terminu", short: "Bez daty", icon: "inbox", count: counts.undated, active: view.name === "undated", go: () => (view = { name: "undated" }) },
    { label: "Notatki", short: "Notatki", icon: "note", count: counts.notes, active: view.name === "notes", go: () => (view = { name: "notes", id: null }) },
    { label: "Mapy myśli", short: "Mapy", icon: "map", count: counts.maps, active: view.name === "maps", go: () => (view = { name: "maps", id: null }) },
  ]);
</script>

<svelte:window {onkeydown} />

<div class="app">
  <aside>
    <button class="search" onclick={() => (searchOpen = true)}>
      <Icon name="search" /><span class="label">Szukaj</span><kbd>Ctrl K</kbd>
    </button>

    <nav>
      {#each nav as item, i (item.icon)}
        {#if i === 3}<div class="group">Wiedza</div>{/if}
        <button class:on={item.active} onclick={item.go}>
          <Icon name={item.icon} />
          <span class="label">{item.label}</span>
          <span class="short">{item.short}</span>
          {#if item.count}<span class="count">{item.count}</span>{/if}
        </button>
      {/each}
    </nav>

    <button class="settings" class:on={view.name === "settings"} onclick={() => (view = { name: "settings" })}>
      <Icon name="settings" /><span class="label">Ustawienia</span>
    </button>
  </aside>

  <!-- Na telefonie wyszukiwarka i ustawienia są u góry, a nawigacja na dole. -->
  <div class="topbar">
    <button class="ghost" onclick={() => (searchOpen = true)} aria-label="Szukaj"><Icon name="search" /></button>
    <button class="ghost" class:on={view.name === "settings"} onclick={() => (view = { name: "settings" })} aria-label="Ustawienia"><Icon name="settings" /></button>
  </div>

  <main>
    {#if view.name === "day"}
      <DayView
        date={view.date}
        {version}
        onnavigate={(date) => (view = { name: "day", date })}
        onopennote={(id) => (view = { name: "notes", id })}
      />
    {:else if view.name === "upcoming" || view.name === "undated"}
      <TaskList kind={view.name} {version} />
    {:else if view.name === "notes"}
      <NotesView selectedId={view.id} {version} onselect={(id) => (view = { name: "notes", id })} oncreate={newNote} />
    {:else if view.name === "maps"}
      <MapsView selectedId={view.id} {version} onselect={(id) => (view = { name: "maps", id })} />
    {:else}
      <SettingsView />
    {/if}
  </main>
</div>

<Toasts />

{#if searchOpen}
  <Search onclose={() => (searchOpen = false)} onpick={open} />
{/if}

<style>
  .app {
    height: 100vh;
    display: grid;
    grid-template-columns: 210px 1fr;
    grid-template-areas: "side main";
  }
  aside {
    grid-area: side;
    background: var(--side);
    border-right: 1px solid var(--line);
    padding: 12px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 0;
  }
  main {
    grid-area: main;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .topbar {
    display: none;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    margin-bottom: 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--bg);
    color: var(--faint);
    font-size: 13px;
  }
  .search kbd {
    margin-left: auto;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  nav button,
  .settings {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    text-align: left;
  }
  nav button:hover,
  .settings:hover {
    background: var(--hover);
  }
  nav button.on,
  .settings.on {
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 600;
  }
  .short {
    display: none;
  }
  .count {
    margin-left: auto;
    font-size: 12px;
    font-weight: 400;
    color: var(--faint);
  }
  .group {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--faint);
    padding: 14px 8px 4px;
  }
  .settings {
    margin-top: auto;
    color: var(--muted);
  }

  /* Telefon i wąskie okno: dolny pasek zakładek. */
  @media (max-width: 700px) {
    .app {
      grid-template-columns: 1fr;
      grid-template-rows: auto 1fr auto;
      grid-template-areas: "top" "main" "side";
    }
    .topbar {
      grid-area: top;
      display: flex;
      justify-content: flex-end;
      gap: 4px;
      padding: 6px 8px 0;
    }
    .topbar .ghost {
      display: flex;
      padding: 8px;
    }
    .topbar .on {
      color: var(--accent);
    }
    aside {
      flex-direction: row;
      padding: 4px 4px calc(4px + env(safe-area-inset-bottom));
      border-right: 0;
      border-top: 1px solid var(--line);
    }
    .search,
    .settings,
    .group,
    .label {
      display: none;
    }
    nav {
      flex: 1;
      flex-direction: row;
    }
    nav button {
      flex: 1;
      flex-direction: column;
      gap: 2px;
      padding: 6px 2px;
      font-size: 11px;
      position: relative;
      text-align: center;
    }
    .short {
      display: block;
    }
    .count {
      position: absolute;
      top: 2px;
      left: calc(50% + 8px);
      margin: 0;
      font-size: 10px;
    }
  }
</style>

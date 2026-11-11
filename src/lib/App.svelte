<script lang="ts">
  import { onMount } from "svelte";
  import { api, autostart, onChanged, type Counts, type Entry } from "./api";
  import { addDays, fromIso, iso, today } from "./dates";
  import DayView from "./DayView.svelte";
  import Icon from "./Icon.svelte";
  import NotesView from "./NotesView.svelte";
  import Search from "./Search.svelte";
  import TaskList from "./TaskList.svelte";

  type View =
    | { name: "day"; date: string }
    | { name: "upcoming" }
    | { name: "undated" }
    | { name: "notes"; id: number | null };

  let view = $state<View>({ name: "day", date: today() });
  /** Rośnie po każdej zmianie danych; widoki wtedy przeładowują listy. */
  let version = $state(0);
  let counts = $state<Counts>({ today: 0, upcoming: 0, undated: 0, notes: 0 });
  let searchOpen = $state(false);
  let shortcutOk = $state(true);
  let autostartOn = $state<boolean | null>(null);
  let knownToday = today();

  function refresh() {
    version++;
    api.counts().then((c) => (counts = c));
  }

  onMount(() => {
    refresh();
    api.shortcutOk().then((ok) => (shortcutOk = ok));
    autostart.get().then((on) => (autostartOn = on));
    const unlisten = onChanged(refresh);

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

  function onkeydown(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    if (mod && key === "k") {
      e.preventDefault();
      searchOpen = true;
    } else if (mod && key === "n") {
      e.preventDefault();
      newNote();
    } else if (e.altKey && view.name === "day" && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      view = { name: "day", date: iso(addDays(fromIso(view.date), e.key === "ArrowLeft" ? -1 : 1)) };
    }
  }

  async function toggleAutostart() {
    autostartOn = await autostart.set(!autostartOn);
  }

  const onToday = $derived(view.name === "day" && view.date === today());
</script>

<svelte:window {onkeydown} />

<div class="app">
  <aside>
    <button class="search" onclick={() => (searchOpen = true)}>
      <Icon name="search" />Szukaj<kbd>Ctrl K</kbd>
    </button>

    <nav>
      <button class:on={onToday} onclick={() => (view = { name: "day", date: today() })}>
        <Icon name="today" />Dziś
        {#if counts.today}<span class="count">{counts.today}</span>{/if}
      </button>
      <button class:on={view.name === "upcoming"} onclick={() => (view = { name: "upcoming" })}>
        <Icon name="next" />Nadchodzące
        {#if counts.upcoming}<span class="count">{counts.upcoming}</span>{/if}
      </button>
      <button class:on={view.name === "undated"} onclick={() => (view = { name: "undated" })}>
        <Icon name="inbox" />Bez terminu
        {#if counts.undated}<span class="count">{counts.undated}</span>{/if}
      </button>
      <div class="label">Wiedza</div>
      <button class:on={view.name === "notes"} onclick={() => (view = { name: "notes", id: null })}>
        <Icon name="note" />Notatki
        {#if counts.notes}<span class="count">{counts.notes}</span>{/if}
      </button>
    </nav>

    <footer>
      {#if shortcutOk}
        <p><kbd>Ctrl</kbd>+<kbd>Space</kbd> szybki zapis z każdego programu</p>
      {:else}
        <p class="warn">Skrót Ctrl+Space jest zajęty przez inny program. Szybki zapis działa z ikony w zasobniku.</p>
      {/if}
      {#if autostartOn !== null}
        <label><input type="checkbox" checked={autostartOn} onchange={toggleAutostart} /> Uruchamiaj z systemem</label>
      {/if}
    </footer>
  </aside>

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
    {:else}
      <NotesView
        selectedId={view.id}
        {version}
        onselect={(id) => (view = { name: "notes", id })}
        oncreate={newNote}
      />
    {/if}
  </main>
</div>

{#if searchOpen}
  <Search onclose={() => (searchOpen = false)} onpick={open} />
{/if}

<style>
  .app {
    height: 100vh;
    display: grid;
    grid-template-columns: 210px 1fr;
  }
  aside {
    background: var(--side);
    border-right: 1px solid var(--line);
    padding: 12px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 0;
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
  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    text-align: left;
  }
  nav button:hover {
    background: var(--hover);
  }
  nav button.on {
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 600;
  }
  .count {
    margin-left: auto;
    font-size: 12px;
    font-weight: 400;
    color: var(--faint);
  }
  .label {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--faint);
    padding: 14px 8px 4px;
  }
  footer {
    margin-top: auto;
    padding: 8px;
    font-size: 12px;
    color: var(--muted);
  }
  footer p {
    margin: 0 0 10px;
  }
  .warn {
    color: var(--late);
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  main {
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
</style>

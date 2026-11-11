<script lang="ts">
  import { api, type Entry } from "./api";
  import { addDays, dayShort, iso, parseTask, today } from "./dates";
  import Icon from "./Icon.svelte";
  import { removeEntry } from "./toast.svelte";

  type Props = {
    entry: Entry;
    /** Dzień, na którego stronie stoi wiersz — wtedy nie powtarzamy tej daty. */
    context?: string | null;
  };
  let { entry, context = null }: Props = $props();

  let editing = $state(false);
  let draft = $state("");

  const done = $derived(entry.doneAt !== null);
  const late = $derived(!done && entry.dueDate !== null && entry.dueDate < today());
  const when = $derived(
    [entry.dueDate && entry.dueDate !== context ? dayShort(entry.dueDate) : null, entry.dueTime]
      .filter(Boolean)
      .join(" · "),
  );
  // Liczone przy każdym użyciu — okno bywa otwarte przez północ.
  const tomorrow = () => iso(addDays(new Date(), 1));

  function startEdit() {
    draft = entry.title;
    editing = true;
  }

  /** Nowy termin można dopisać w treści, tak jak przy zapisie, np. „… jutro”. */
  async function commit() {
    if (!editing) return;
    editing = false;
    const p = parseTask(draft, new Date(), false);
    if (!p.title || (p.title === entry.title && !p.dueDate && !p.dueTime)) return;
    await api.update(entry.id, {
      title: p.title,
      body: entry.body,
      // Dopisana sama godzina zostaje w dotychczasowym dniu (albo dziś, gdy zadanie nie miało daty).
      dueDate: p.dueDate ?? (p.dueTime ? (entry.dueDate ?? today()) : entry.dueDate),
      dueTime: p.dueTime ?? (p.dueDate ? null : entry.dueTime),
    });
  }

  function moveTo(date: string | null) {
    api.update(entry.id, { title: entry.title, body: entry.body, dueDate: date, dueTime: date ? entry.dueTime : null });
  }

  function autofocus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<div class="task" class:done>
  <button
    class="check"
    role="checkbox"
    aria-checked={done}
    aria-label={done ? "Oznacz jako niezrobione" : "Oznacz jako zrobione"}
    onclick={() => api.setDone(entry.id, !done)}
  >
    <Icon name="check" />
  </button>

  <div class="main">
    {#if editing}
      <input
        class="edit"
        bind:value={draft}
        use:autofocus
        onblur={commit}
        onkeydown={(e) => {
          if (e.key === "Enter") commit();
          if (e.key === "Escape") editing = false;
        }}
      />
    {:else}
      <button class="title" onclick={startEdit} title="Kliknij, żeby zmienić. Termin dopisz w treści.">{entry.title}</button>
      {#if entry.body}<p class="body">{entry.body}</p>{/if}
    {/if}
  </div>

  <!-- Widoczne po najechaniu albo podczas edycji (na telefonie: po dotknięciu treści).
       mousedown nie zabiera fokusu z pola edycji, więc przyciski nie znikają spod palca. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="actions" onmousedown={(e) => e.preventDefault()}>
    {#if !done && entry.dueDate !== tomorrow()}
      <button class="ghost" onclick={() => moveTo(tomorrow())}>Na jutro</button>
    {/if}
    {#if !done && entry.dueDate !== null}
      <button class="ghost" onclick={() => moveTo(null)}>Bez terminu</button>
    {/if}
    <button class="ghost danger" onclick={() => removeEntry(entry.id)}>Usuń</button>
  </div>
  {#if when && !editing}<span class="when" class:late>{when}</span>{/if}
</div>

<style>
  .task {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 6px 4px;
    border-radius: 6px;
    min-height: 36px;
  }
  .task:hover {
    background: var(--hover);
  }

  .check {
    width: 18px;
    height: 18px;
    margin-top: 3px;
    padding: 0;
    flex: none;
    display: grid;
    place-items: center;
    border: 1.5px solid var(--faint);
    border-radius: 50%;
    background: none;
    color: transparent;
  }
  .check :global(.icon) {
    width: 12px;
    height: 12px;
    stroke-width: 2.2;
  }
  .check:hover {
    border-color: var(--accent);
    color: var(--faint);
  }
  .done .check {
    background: var(--faint);
    border-color: var(--faint);
    color: var(--bg);
  }

  .main {
    flex: 1;
    min-width: 0;
  }
  .title {
    border: 0;
    background: none;
    padding: 1px 0;
    text-align: left;
    width: 100%;
    cursor: text;
  }
  .done .title {
    color: var(--faint);
    text-decoration: line-through;
  }
  .body {
    margin: 2px 0 0;
    color: var(--muted);
    font-size: 13px;
    white-space: pre-wrap;
  }
  .edit {
    width: 100%;
    border: 0;
    border-bottom: 1px solid var(--accent);
    outline: 0;
    background: none;
    padding: 1px 0;
  }

  .actions {
    display: none;
    gap: 2px;
    margin-top: -1px;
  }
  .task:hover .actions,
  .task:focus-within .actions {
    display: flex;
  }
  .when {
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    padding-top: 3px;
  }
  .when.late {
    color: var(--late);
  }
</style>

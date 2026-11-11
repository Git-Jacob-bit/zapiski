<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { api, type Entry } from "./api";
  import { dayShort, timeOf } from "./dates";
  import Markdown from "./Markdown.svelte";
  import { removeEntry } from "./toast.svelte";

  // Rodzic tworzy edytor od nowa dla każdej notatki ({#key}), więc wartości
  // początkowe bierzemy raz. Odświeżenia listy nie nadpisują tego, co piszesz.
  let { entry, ondeleted }: { entry: Entry; ondeleted: () => void } = $props();

  let title = $state(untrack(() => entry.title));
  let body = $state(untrack(() => entry.body));
  /** Sformatowany podgląd albo surowy tekst do pisania. Pusta notatka od razu do pisania. */
  let editing = $state(untrack(() => !entry.body.trim()));
  let area: HTMLTextAreaElement | undefined = $state();
  let dirty = false;
  let deleted = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function schedule() {
    dirty = true;
    clearTimeout(timer);
    timer = setTimeout(save, 500);
  }

  function save() {
    clearTimeout(timer);
    if (!dirty || deleted) return;
    dirty = false;
    api.update(entry.id, { title: title.trim(), body, dueDate: null, dueTime: null });
  }

  async function edit() {
    editing = true;
    await tick();
    area?.focus();
  }

  function finish() {
    save();
    if (body.trim()) editing = false;
  }

  function remove() {
    deleted = true;
    removeEntry(entry.id);
    ondeleted();
  }

  // Okno chowane do zasobnika albo zamykane — zapisz od razu, nie czekaj na zegar.
  onMount(() => {
    window.addEventListener("blur", save);
    return () => window.removeEventListener("blur", save);
  });

  onDestroy(() => {
    // Pusta notatka, z której wyszedłeś, nie zaśmieca listy.
    if (!deleted && !title.trim() && !body.trim()) api.remove(entry.id);
    else save();
  });

  function autofocusIfEmpty(node: HTMLInputElement) {
    if (!title) node.focus();
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape" || ((e.ctrlKey || e.metaKey) && e.key === "Enter")) {
      e.preventDefault();
      finish();
    }
  }
</script>

<div class="editor">
  <div class="top">
    <span class="meta">Utworzona {dayShort(entry.createdAt.slice(0, 10))} {timeOf(entry.createdAt)}</span>
    <span class="tools">
      {#if editing}
        <button class="ghost" onclick={finish} title="Ctrl+Enter albo Esc">Gotowe</button>
      {:else}
        <button class="ghost" onclick={edit}>Edytuj</button>
      {/if}
      <button class="ghost danger" onclick={remove}>Usuń</button>
    </span>
  </div>

  <input class="title" placeholder="Tytuł" bind:value={title} oninput={schedule} onblur={save} use:autofocusIfEmpty />

  {#if editing}
    <textarea
      bind:this={area}
      bind:value={body}
      oninput={schedule}
      onblur={finish}
      {onkeydown}
      spellcheck="false"
      placeholder={"Treść. Możesz formatować:\n# Nagłówek    **pogrubienie**    `kod`\n- lista    - [ ] do odhaczenia\n```\nblok kodu\n```"}
    ></textarea>
  {:else}
    <div class="view" title="Kliknij, żeby edytować">
      <Markdown
        source={body}
        onclick={edit}
        onchange={(next) => {
          body = next;
          dirty = true;
          save();
        }}
      />
    </div>
  {/if}
</div>

<style>
  .editor {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: 20px var(--pad) 24px;
    max-width: 820px;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }
  .meta {
    font-size: 12px;
    color: var(--muted);
  }
  .tools {
    display: flex;
    gap: 2px;
  }
  .title {
    border: 0;
    outline: 0;
    background: none;
    font-size: 22px;
    font-weight: 600;
    padding: 0;
    margin-bottom: 12px;
  }
  textarea {
    flex: 1;
    border: 0;
    outline: 0;
    background: none;
    resize: none;
    padding: 0;
    line-height: 1.6;
    font-family: var(--mono);
    font-size: 13.5px;
  }
  .view {
    flex: 1;
    overflow: auto;
    cursor: text;
  }
</style>

<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { api, type Entry } from "./api";
  import { dayShort, timeOf } from "./dates";

  // Rodzic tworzy edytor od nowa dla każdej notatki ({#key}), więc wartości
  // początkowe bierzemy raz. Odświeżenia listy nie nadpisują tego, co piszesz.
  let { entry }: { entry: Entry } = $props();

  let title = $state(untrack(() => entry.title));
  let body = $state(untrack(() => entry.body));
  let dirty = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let confirmDelete = $state(false);
  let deleted = false;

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

  function remove() {
    if (!confirmDelete) {
      confirmDelete = true;
      setTimeout(() => (confirmDelete = false), 3000);
      return;
    }
    deleted = true;
    api.remove(entry.id);
  }

  onDestroy(() => {
    // Pusta notatka, z której wyszedłeś, nie zaśmieca listy.
    if (!deleted && !title.trim() && !body.trim()) api.remove(entry.id);
    else save();
  });

  function autofocusIfEmpty(node: HTMLInputElement) {
    if (!title) node.focus();
  }
</script>

<div class="editor">
  <div class="top">
    <span class="meta">
      Utworzona {dayShort(entry.createdAt.slice(0, 10))} {timeOf(entry.createdAt)}
    </span>
    <button class="ghost danger" onclick={remove}>{confirmDelete ? "Na pewno usunąć?" : "Usuń notatkę"}</button>
  </div>
  <input class="title" placeholder="Tytuł" bind:value={title} oninput={schedule} onblur={save} use:autofocusIfEmpty />
  <textarea
    placeholder="Treść. Zwykły tekst — pisz jak w notatniku."
    bind:value={body}
    oninput={schedule}
    onblur={save}
    spellcheck="false"
  ></textarea>
</div>

<style>
  .editor {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: 20px 40px 24px;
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
  }
</style>

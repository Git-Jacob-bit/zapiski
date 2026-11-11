<script lang="ts">
  import { api, type Entry } from "./api";
  import { dayShort } from "./dates";
  import Icon from "./Icon.svelte";
  import NoteEditor from "./NoteEditor.svelte";

  type Props = {
    selectedId: number | null;
    version: number;
    onselect: (id: number | null) => void;
    oncreate: () => void;
  };
  let { selectedId, version, onselect, oncreate }: Props = $props();

  let notes = $state<Entry[]>([]);

  $effect(() => {
    void version;
    api.notes().then((n) => (notes = n));
  });

  const selected = $derived(notes.find((n) => n.id === selectedId) ?? null);

  // Po usunięciu otwartej notatki wracamy do pustego widoku.
  $effect(() => {
    if (selectedId !== null && notes.length && !selected) onselect(null);
  });
</script>

<div class="notes" class:selected={selectedId !== null}>
  <div class="list">
    <button class="new" onclick={oncreate}><Icon name="plus" />Nowa notatka <kbd>Ctrl N</kbd></button>
    {#each notes as note (note.id)}
      <button class="item" class:on={note.id === selectedId} onclick={() => onselect(note.id)}>
        <span class="title">{note.title || "Bez tytułu"}</span>
        <span class="meta">{dayShort(note.updatedAt.slice(0, 10))} · {note.body.split("\n")[0] || "pusta"}</span>
      </button>
    {:else}
      <p class="empty">Jeszcze nie masz notatek.</p>
    {/each}
  </div>

  <div class="pane">
    {#if selected}
      {#key selected.id}
        <NoteEditor entry={selected} />
      {/key}
    {:else}
      <p class="empty hint">
        Wybierz notatkę z listy albo zapisz nową: <kbd>Ctrl</kbd>+<kbd>N</kbd> tutaj lub <kbd>Ctrl</kbd>+<kbd>Space</kbd>, potem <kbd>Tab</kbd>.
      </p>
    {/if}
  </div>
</div>

<style>
  .notes {
    height: 100%;
    display: grid;
    grid-template-columns: 260px 1fr;
  }
  .list {
    overflow: auto;
    border-right: 1px solid var(--line);
    padding: 12px 8px;
  }
  .new {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    border: 1px dashed var(--line);
    background: none;
    border-radius: 6px;
    padding: 7px 10px;
    margin-bottom: 8px;
    color: var(--muted);
  }
  .new:hover {
    color: var(--ink);
    border-color: var(--faint);
  }
  .new kbd {
    margin-left: auto;
  }
  .item {
    display: block;
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    border-radius: 6px;
    padding: 7px 10px;
  }
  .item:hover {
    background: var(--hover);
  }
  .item.on {
    background: var(--accent-soft);
  }
  .item .title {
    display: block;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item .meta {
    display: block;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @media (max-width: 700px) {
    .notes {
      grid-template-columns: 1fr;
    }
    .notes.selected .list,
    .notes:not(.selected) .pane {
      display: none;
    }
    .list {
      border-right: 0;
    }
  }
  .pane {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .pane > :global(.editor) {
    flex: 1;
    min-height: 0;
    height: auto;
  }
  .hint {
    padding: 28px var(--pad);
  }
</style>

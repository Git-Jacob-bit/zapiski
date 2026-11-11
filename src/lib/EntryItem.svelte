<script lang="ts">
  import type { Entry } from "./api";
  import { timeOf } from "./dates";
  import Markdown from "./Markdown.svelte";
  import TaskRow from "./TaskRow.svelte";

  let { entry, onopennote }: { entry: Entry; onopennote: (id: number) => void } = $props();
</script>

<div class="entry" class:note={entry.kind === "note"}>
  <div class="meta">
    {timeOf(entry.createdAt)} · {entry.kind === "note" ? "Notatka" : "Zadanie"}
  </div>
  {#if entry.kind === "note"}
    <!-- div zamiast button: w środku jest Markdown z blokami (nagłówki, listy). -->
    <div
      class="card"
      role="button"
      tabindex="0"
      title="Otwórz notatkę"
      onclick={() => onopennote(entry.id)}
      onkeydown={(e) => e.key === "Enter" && onopennote(entry.id)}
    >
      <span class="title">{entry.title || "Bez tytułu"}</span>
      {#if entry.body}<div class="preview"><Markdown source={entry.body} compact /></div>{/if}
    </div>
  {:else}
    <TaskRow {entry} context={entry.createdAt.slice(0, 10)} />
  {/if}
</div>

<style>
  .entry {
    position: relative;
    padding: 6px 0 10px;
  }
  .entry::before {
    content: "";
    position: absolute;
    left: -23px;
    top: 12px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--bg);
    border: 1.5px solid var(--faint);
  }
  .entry.note::before {
    background: var(--accent);
    border-color: var(--accent);
  }
  .meta {
    font-size: 12px;
    color: var(--muted);
    padding-left: 4px;
  }
  .card {
    padding: 4px;
    border-radius: 6px;
    cursor: pointer;
  }
  .card:hover {
    background: var(--hover);
  }
  .title {
    display: block;
    font-weight: 600;
  }
  .preview {
    margin-top: 2px;
    pointer-events: none;
  }
</style>

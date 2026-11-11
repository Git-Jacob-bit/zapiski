<script lang="ts">
  import { tick } from "svelte";
  import { api, type MapSummary } from "./api";
  import { dayShort } from "./dates";
  import Icon from "./Icon.svelte";
  import MapEditor from "./MapEditor.svelte";

  type Props = { selectedId: number | null; version: number; onselect: (id: number | null) => void };
  let { selectedId, version, onselect }: Props = $props();

  let maps = $state<MapSummary[]>([]);
  let editor: MapEditor | undefined = $state();

  $effect(() => {
    void version;
    api.maps().then((m) => (maps = m));
  });

  async function create() {
    const id = await api.mapCreate("");
    onselect(id);
    await tick();
    editor?.focusRoot();
  }
</script>

<div class="maps" class:selected={selectedId !== null}>
  <div class="list">
    <button class="new" onclick={create}><Icon name="plus" />Nowa mapa</button>
    {#each maps as map (map.id)}
      <button class="item" class:on={map.id === selectedId} onclick={() => onselect(map.id)}>
        <span class="title">{map.title || "Bez tytułu"}</span>
        <span class="meta">{dayShort(map.updatedAt.slice(0, 10))} · węzłów: {map.nodes}</span>
      </button>
    {:else}
      <p class="empty">Jeszcze nie masz map.</p>
    {/each}
  </div>

  <div class="pane">
    <button class="ghost back" onclick={() => onselect(null)}><Icon name="back" />Wszystkie</button>
    {#if selectedId !== null}
      {#key selectedId}
        <MapEditor bind:this={editor} mapId={selectedId} {version} ondeleted={() => onselect(null)} />
      {/key}
    {:else}
      <div class="hint">
        <p>Mapa to drzewo myśli wokół jednego tematu. Piszesz jak listę, a mapa układa się sama:</p>
        <ul>
          <li><kbd>Enter</kbd> dodaje myśl obok, <kbd>Tab</kbd> dodaje pod spodem.</li>
          <li><kbd>Ctrl</kbd>+<kbd>Enter</kbd> zamienia myśl w zadanie, które pojawi się w Dzienniku. Termin dopisz w treści, np. „pt”.</li>
        </ul>
        <button class="ghost" onclick={create}>Zacznij nową mapę</button>
      </div>
    {/if}
  </div>
</div>

<style>
  .maps {
    height: 100%;
    display: grid;
    grid-template-columns: 240px 1fr;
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
  .title {
    display: block;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .meta {
    display: block;
    font-size: 12px;
    color: var(--muted);
  }
  @media (max-width: 700px) {
    .maps {
      grid-template-columns: 1fr;
    }
    .maps.selected .list,
    .maps:not(.selected) .pane {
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
    min-width: 0;
  }
  .pane > :global(.editor) {
    flex: 1;
    min-height: 0;
    height: auto;
  }
  .hint {
    padding: 28px var(--pad);
    color: var(--muted);
    max-width: 560px;
  }
  .hint ul {
    padding-left: 20px;
  }
  .hint li {
    margin: 6px 0;
  }
  .hint .ghost {
    border: 1px solid var(--line);
    padding: 6px 12px;
  }
</style>

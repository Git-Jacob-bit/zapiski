<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { api, type MapNode } from "./api";
  import { dayShort, parseTask } from "./dates";
  import Icon from "./Icon.svelte";

  type Props = { mapId: number; version: number; ondeleted: () => void };
  let { mapId, version, ondeleted }: Props = $props();

  let nodes = $state<MapNode[]>([]);
  /** Tekst wpisany, ale jeszcze niezapisany — przeładowanie go nie nadpisze. */
  let drafts = $state(new Map<number, string>());
  let timers = new Map<number, ReturnType<typeof setTimeout>>();
  /** Węzeł, który ma dostać fokus po najbliższym przeładowaniu. */
  let focusId: number | null = null;
  const ROOT = -1;
  /** Trwa zmiana struktury — wtedy nie usuwamy pustych węzłów przy utracie fokusu. */
  let busy = false;
  let confirmDelete = $state<number | null>(null);
  let board: HTMLDivElement | undefined = $state();

  $effect(() => {
    void version;
    const requested = mapId;
    api.mapNodes(requested).then(async (n) => {
      if (requested !== mapId) return;
      nodes = n;
      await tick();
      if (focusId === ROOT && root) focus(root.id);
      else if (focusId !== null) focus(focusId);
      focusId = null;
      busy = false;
    });
  });

  const byId = $derived(new Map(nodes.map((n) => [n.id, n])));
  const children = $derived.by(() => {
    const m = new Map<number | null, MapNode[]>();
    for (const n of nodes) m.set(n.parentId, [...(m.get(n.parentId) ?? []), n]);
    for (const list of m.values()) list.sort((a, b) => a.position - b.position);
    return m;
  });
  const root = $derived(children.get(null)?.[0]);
  /** Kolejność „od góry do dołu”, do strzałek. */
  const order = $derived.by(() => {
    const out: MapNode[] = [];
    const walk = (n: MapNode) => {
      out.push(n);
      (children.get(n.id) ?? []).forEach(walk);
    };
    if (root) walk(root);
    return out;
  });

  const kids = (id: number) => children.get(id) ?? [];
  const text = (n: MapNode) => drafts.get(n.id) ?? n.text;

  function focus(id: number, caretAtEnd = true) {
    const el = board?.querySelector<HTMLInputElement>(`[data-node="${id}"]`);
    if (!el) return;
    el.focus();
    const at = caretAtEnd ? el.value.length : 0;
    el.setSelectionRange(at, at);
  }

  function edit(n: MapNode, value: string) {
    drafts.set(n.id, value);
    drafts = new Map(drafts);
    clearTimeout(timers.get(n.id));
    timers.set(n.id, setTimeout(() => flush(n.id), 400));
  }

  async function flush(id: number) {
    clearTimeout(timers.get(id));
    const value = drafts.get(id);
    if (value === undefined) return;
    await api.nodeSetText(id, value);
    if (drafts.get(id) === value) {
      drafts.delete(id);
      drafts = new Map(drafts);
    }
  }

  /** Zmiana struktury: zapisz tekst, wykonaj, ustaw fokus po przeładowaniu. */
  async function structural(n: MapNode, op: () => Promise<number | void>) {
    busy = true;
    try {
      await flush(n.id);
      const id = await op();
      focusId = typeof id === "number" ? id : n.id;
    } catch (e) {
      busy = false;
      throw e;
    }
    // `busy` zdejmuje przeładowanie, gdy nowy węzeł ma już fokus; na wszelki wypadek też zegar.
    setTimeout(() => (busy = false), 1500);
  }

  const addSibling = (n: MapNode) =>
    n.parentId === null ? addChild(n) : structural(n, () => api.nodeAdd(n.parentId!, n.position + 1, ""));
  const addChild = (n: MapNode) => structural(n, () => api.nodeAdd(n.id, kids(n.id).length, ""));

  function indent(n: MapNode) {
    const prev = n.parentId === null ? undefined : kids(n.parentId)[n.position - 1];
    if (prev) structural(n, () => api.nodeMove(n.id, prev.id, kids(prev.id).length));
  }

  function outdent(n: MapNode) {
    const parent = n.parentId === null ? undefined : byId.get(n.parentId);
    if (parent && parent.parentId !== null) structural(n, () => api.nodeMove(n.id, parent.parentId!, parent.position + 1));
  }

  function shift(n: MapNode, by: number) {
    if (n.parentId === null) return;
    const target = n.position + by;
    if (target >= 0 && target < kids(n.parentId).length) structural(n, () => api.nodeMove(n.id, n.parentId!, target));
  }

  async function remove(n: MapNode) {
    if (n.parentId === null) return;
    if (kids(n.id).length && confirmDelete !== n.id) {
      confirmDelete = n.id;
      setTimeout(() => (confirmDelete = null), 3000);
      return;
    }
    const i = order.findIndex((x) => x.id === n.id);
    busy = true;
    try {
      drafts.delete(n.id);
      await api.nodeDelete(n.id);
      focusId = order[i - 1]?.id ?? null;
    } finally {
      busy = false;
    }
  }

  /** Węzeł ↔ zadanie. Termin można dopisać w treści, np. „test na kopii pt”. */
  async function toggleTask(n: MapNode) {
    const value = text(n); // przed flush — potem szkic znika, a `n` ma jeszcze stary tekst
    await flush(n.id);
    if (n.entryId !== null) {
      await api.nodeSetTask(n.id, null);
    } else {
      const p = parseTask(value);
      if (!p.title) return;
      await api.nodeSetTask(n.id, { title: p.title, body: "", dueDate: p.dueDate, dueTime: p.dueTime });
    }
    focusId = n.id;
  }

  function onblur(n: MapNode) {
    flush(n.id);
    // Pusty liść po wyjściu znika, żeby nie zostawały puste pudełka.
    if (!busy && n.parentId !== null && !text(n).trim() && !kids(n.id).length) {
      api.nodeDelete(n.id);
    }
  }

  function onkeydown(e: KeyboardEvent, n: MapNode) {
    // Nowy węzeł jeszcze się tworzy — litery nie mogą trafić do starego.
    if (busy) {
      e.preventDefault();
      return;
    }
    const el = e.currentTarget as HTMLInputElement;
    const i = order.findIndex((x) => x.id === n.id);
    const mod = e.ctrlKey || e.metaKey;

    if (e.key === "Enter" && mod) toggleTask(n);
    else if (e.key === "Enter") addSibling(n);
    else if (e.key === "Tab" && e.shiftKey) outdent(n);
    else if (e.key === "Tab") addChild(n);
    else if (e.altKey && e.key === "ArrowUp") shift(n, -1);
    else if (e.altKey && e.key === "ArrowDown") shift(n, 1);
    else if (e.altKey && e.key === "ArrowRight") indent(n);
    else if (e.altKey && e.key === "ArrowLeft") outdent(n);
    else if (e.key === "ArrowUp" && order[i - 1]) focus(order[i - 1].id);
    else if (e.key === "ArrowDown" && order[i + 1]) focus(order[i + 1].id);
    else if (e.key === "ArrowLeft" && el.selectionStart === 0 && el.selectionEnd === 0 && n.parentId !== null) focus(n.parentId);
    else if (e.key === "ArrowRight" && el.selectionStart === el.value.length && kids(n.id)[0]) focus(kids(n.id)[0].id, false);
    else if (e.key === "Backspace" && !el.value && n.parentId !== null && !kids(n.id).length) remove(n);
    else if (mod && e.key === "Delete") remove(n);
    else if (e.key === "Escape") el.blur();
    else return;
    e.preventDefault();
  }

  // Mapa porzucona bez treści nie zostaje na liście.
  let mapDeleted = false;
  onDestroy(() => {
    if (mapDeleted) return;
    const draftRoot = root ? drafts.get(root.id) : undefined;
    if (nodes.length === 1 && root && !(draftRoot ?? root.text).trim()) api.mapDelete(mapId);
    else for (const id of drafts.keys()) flush(id);
  });

  async function deleteMap() {
    if (confirmDelete !== -1) {
      confirmDelete = -1;
      setTimeout(() => (confirmDelete = null), 3000);
      return;
    }
    mapDeleted = true;
    await api.mapDelete(mapId);
    ondeleted();
  }

  /** Nowa, pusta mapa: od razu można wpisać tytuł (także gdy węzły jeszcze się ładują). */
  export function focusRoot() {
    if (root) focus(root.id);
    else focusId = ROOT;
  }
</script>

{#snippet branch(n: MapNode)}
  <div class="branch">
    <div class="node" class:root={n.parentId === null} class:task={n.entryId !== null} class:done={n.done}>
      {#if n.entryId !== null}
        <button
          class="check"
          role="checkbox"
          aria-checked={n.done}
          aria-label={n.done ? "Oznacz jako niezrobione" : "Oznacz jako zrobione"}
          onclick={() => api.setDone(n.entryId!, !n.done)}><Icon name="check" /></button
        >
      {/if}
      <input
        data-node={n.id}
        value={text(n)}
        size={Math.max(4, text(n).length + 1)}
        placeholder={n.parentId === null ? "Temat mapy" : "…"}
        spellcheck="false"
        oninput={(e) => edit(n, e.currentTarget.value)}
        onkeydown={(e) => onkeydown(e, n)}
        onblur={() => onblur(n)}
      />
      {#if n.dueDate}<span class="due">{dayShort(n.dueDate)}</span>{/if}
      {#if n.parentId !== null}
        <!-- mousedown nie zabiera fokusu, więc pusty węzeł nie znika przed kliknięciem. -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span class="actions" onmousedown={(e) => e.preventDefault()}>
          <button class="mini" title="Zadanie ↔ zwykły węzeł (Ctrl+Enter)" onclick={() => toggleTask(n)}>
            {n.entryId !== null ? "Nie zadanie" : "Zadanie"}
          </button>
          <button class="mini danger" title="Usuń z gałęzią (Ctrl+Delete)" onclick={() => remove(n)}>
            {confirmDelete === n.id ? `Usunąć z ${kids(n.id).length} podrzędnymi?` : "Usuń"}
          </button>
        </span>
      {/if}
    </div>
    {#if kids(n.id).length}
      <div class="children">
        {#each kids(n.id) as child (child.id)}
          {@render branch(child)}
        {/each}
      </div>
    {/if}
  </div>
{/snippet}

<div class="editor">
  <div class="board" bind:this={board}>
    {#if root}{@render branch(root)}{/if}
  </div>
  <footer>
    <span><kbd>Enter</kbd> obok</span>
    <span><kbd>Tab</kbd> pod spodem</span>
    <span><kbd>Shift+Tab</kbd> poziom wyżej</span>
    <span><kbd>Alt+↑↓</kbd> przesuń</span>
    <span><kbd>Ctrl+Enter</kbd> zadanie</span>
    <span><kbd>Backspace</kbd> na pustym usuwa</span>
    <button class="ghost danger" onclick={deleteMap}>
      {confirmDelete === -1 ? "Na pewno usunąć całą mapę?" : "Usuń mapę"}
    </button>
  </footer>
</div>

<style>
  .editor {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .board {
    flex: 1;
    overflow: auto;
    padding: var(--pad);
    display: flex;
    align-items: flex-start;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 16px;
    padding: 8px 20px;
    border-top: 1px solid var(--line);
    font-size: 12px;
    color: var(--muted);
  }
  footer .ghost {
    margin-left: auto;
  }

  /* Drzewo w poziomie. Linie rysują pseudo-elementy, bez liczenia współrzędnych. */
  .branch {
    display: flex;
    align-items: center;
    position: relative;
  }
  .children {
    display: flex;
    flex-direction: column;
    padding-left: 18px;
    position: relative;
  }
  .children::before {
    content: "";
    position: absolute;
    left: 0;
    top: 50%;
    width: 18px;
    border-top: 1.5px solid var(--faint);
  }
  .children > .branch {
    padding: 4px 0 4px 18px;
  }
  .children > .branch::before {
    content: "";
    position: absolute;
    left: 0;
    top: 50%;
    width: 18px;
    border-top: 1.5px solid var(--faint);
  }
  .children > .branch::after {
    content: "";
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    border-left: 1.5px solid var(--faint);
  }
  .children > .branch:first-child::after {
    top: 50%;
  }
  .children > .branch:last-child::after {
    bottom: 50%;
  }
  .children > .branch:only-child::after {
    display: none;
  }

  .node {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: var(--bg);
    white-space: nowrap;
  }
  .node:focus-within {
    border-color: var(--accent);
  }
  .node.root {
    background: var(--accent-soft);
    border-color: var(--accent);
    padding: 8px 14px;
  }
  .node.root input {
    font-weight: 600;
    font-size: 15px;
    color: var(--accent);
  }
  .node input {
    border: 0;
    outline: 0;
    background: none;
    padding: 0;
    min-width: 2ch;
    field-sizing: content;
  }
  .node.done input {
    text-decoration: line-through;
    color: var(--faint);
  }
  .due {
    font-size: 11px;
    color: var(--muted);
  }
  .check {
    width: 16px;
    height: 16px;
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
    width: 11px;
    height: 11px;
    stroke-width: 2.2;
  }
  .done .check {
    background: var(--faint);
    border-color: var(--faint);
    color: var(--bg);
  }

  /* Akcje pokazuje tylko aktywny węzeł, w środku — nie zasłaniają sąsiadów. */
  .actions {
    display: none;
    gap: 2px;
    margin-left: 4px;
  }
  .node:focus-within .actions {
    display: flex;
  }
  .mini {
    border: 1px solid var(--line);
    background: var(--bg);
    border-radius: 5px;
    font-size: 11px;
    padding: 1px 6px;
    color: var(--muted);
  }
  .mini:hover {
    color: var(--ink);
  }
  .mini.danger:hover {
    color: var(--late);
  }
</style>

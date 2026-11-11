<script lang="ts">
  import { api, type Entry } from "./api";
  import { dayShort } from "./dates";
  import Icon from "./Icon.svelte";

  let { onclose, onpick }: { onclose: () => void; onpick: (e: Entry) => void } = $props();

  let query = $state("");
  let results = $state<Entry[]>([]);
  let active = $state(0);

  $effect(() => {
    const q = query;
    const t = setTimeout(() => {
      api.search(q).then((r) => {
        if (q === query) {
          results = r;
          active = 0;
        }
      });
    }, 100);
    return () => clearTimeout(t);
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape") onclose();
    else if (e.key === "ArrowDown") {
      e.preventDefault();
      active = Math.min(active + 1, results.length - 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      active = Math.max(active - 1, 0);
    } else if (e.key === "Enter" && results[active]) onpick(results[active]);
  }

  function snippet(e: Entry): string {
    const line = e.body.split("\n").find((l) => l.trim()) ?? "";
    return line.length > 90 ? line.slice(0, 90) + "…" : line;
  }

  function when(e: Entry): string {
    return dayShort((e.dueDate ?? e.createdAt).slice(0, 10));
  }

  function autofocus(node: HTMLInputElement) {
    node.focus();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="backdrop" onclick={onclose}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="dialog" role="dialog" aria-label="Szukaj" tabindex="-1" onclick={(e) => e.stopPropagation()}>
    <div class="field">
      <Icon name="search" />
      <input bind:value={query} {onkeydown} use:autofocus placeholder="Szukaj w zadaniach i notatkach" spellcheck="false" />
      <kbd>Esc</kbd>
    </div>
    {#if query.trim()}
      <div class="results">
        {#each results as r, i (r.id)}
          <button class="result" class:active={i === active} onmouseenter={() => (active = i)} onclick={() => onpick(r)}>
            <span class="kind">{r.kind === "note" ? "Notatka" : "Zadanie"}</span>
            <span class="text">
              <span class="title" class:done={r.doneAt}>{r.title || "Bez tytułu"}</span>
              {#if snippet(r)}<span class="snippet">{snippet(r)}</span>{/if}
            </span>
            <span class="when">{when(r)}</span>
          </button>
        {:else}
          <p class="empty none">Nic nie znaleziono.</p>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.25);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 12vh;
    z-index: 10;
  }
  .dialog {
    width: min(620px, 92vw);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 10px;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.2);
    overflow: hidden;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px;
    color: var(--muted);
  }
  input {
    flex: 1;
    border: 0;
    outline: 0;
    background: none;
    padding: 14px 0;
    font-size: 16px;
  }
  .results {
    border-top: 1px solid var(--line);
    max-height: 50vh;
    overflow: auto;
    padding: 6px;
  }
  .result {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    border-radius: 6px;
    padding: 8px 10px;
  }
  .result.active {
    background: var(--accent-soft);
  }
  .kind {
    width: 62px;
    flex: none;
    font-size: 12px;
    color: var(--muted);
    padding-top: 2px;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .title {
    display: block;
  }
  .title.done {
    text-decoration: line-through;
    color: var(--faint);
  }
  .snippet {
    display: block;
    font-size: 13px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .when {
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    padding-top: 2px;
  }
  .none {
    padding: 8px 10px;
  }
</style>

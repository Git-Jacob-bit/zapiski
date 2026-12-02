<script lang="ts">
  import { onMount, tick } from "svelte";
  import { api, isMobile, type Fields, type CaptureMode } from "./api";
  import Translator from "./Translator.svelte";
  import { dayFull, parseTask } from "./dates";

  type Props = {
    /** "popup" to osobne okno (Ctrl+Space), "inline" to pole na dole Dziennika. */
    variant?: "popup" | "inline";
    onsaved?: () => void;
    oncancel?: () => void;
    onmodechange?: (mode: CaptureMode) => void;
  };
  let { variant = "inline", onsaved, oncancel, onmodechange }: Props = $props();

  // Jedno pole tekstowe dla obu typów. Pierwsza linia to tytuł, reszta to treść.
  // Typ zmienia tylko działanie Entera i to, czy szukamy terminu.
  let mode = $state<CaptureMode>("task");
  let translator: Translator | undefined = $state();
  let text = $state("");
  let error = $state("");
  let field: HTMLTextAreaElement | undefined = $state();

  // Zegar co minutę: tekst może czekać w okienku przez północ, a „jutro” ma znaczyć jutro.
  let clock = $state(Date.now());
  onMount(() => {
    const t = setInterval(() => (clock = Date.now()), 60_000);
    return () => clearInterval(t);
  });

  const firstLine = $derived(text.split("\n")[0]);
  const parsed = $derived(parseTask(firstLine, new Date(clock)));
  const rows = $derived(mode === "note" ? 8 : Math.min(text.split("\n").length, 4));

  export function focus() {
    if (mode === "translate") translator?.focus();
    else field?.focus();
  }

  async function setMode(next: CaptureMode) {
    if (next === mode) return;
    mode = next;
    onmodechange?.(next);
    await tick();
    focus();
  }

  async function save() {
    if (mode === "translate") return;
    const [, ...rest] = text.split("\n");
    const body = rest.join("\n").trim();
    let fields: Fields;
    if (mode === "task") {
      const p = parseTask(firstLine);
      if (!p.title) return;
      fields = { title: p.title, body, dueDate: p.dueDate, dueTime: p.dueTime };
    } else {
      if (!firstLine.trim() && !body) return;
      fields = { title: firstLine.trim(), body, dueDate: null, dueTime: null };
    }
    // Czyścimy od razu, żeby to, co piszesz dalej, nie dokleiło się do zapisywanego wpisu.
    const kind = mode;
    const draft = text;
    text = "";
    error = "";
    await setMode("task");
    try {
      await api.add(kind, fields);
      onsaved?.();
    } catch (e) {
      text = draft;
      await setMode(kind);
      error = String(e);
    }
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Tab" && !e.shiftKey && !e.ctrlKey) {
      e.preventDefault();
      setMode(mode === "task" ? "note" : mode === "note" && variant === "popup" ? "translate" : "task");
    } else if (e.key === "Enter" && (mode === "task" ? !e.shiftKey : e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      save();
    } else if (e.key === "Escape") {
      e.preventDefault();
      if (variant === "inline") field?.blur();
      oncancel?.();
    }
  }
</script>

<div class="box {variant}" class:note={mode === "note"}>
  <div class="modes" role="tablist" aria-label="Typ wpisu">
    <button role="tab" aria-selected={mode === "task"} class:on={mode === "task"} onclick={() => setMode("task")}>Zadanie</button>
    <button role="tab" aria-selected={mode === "note"} class:on={mode === "note"} onclick={() => setMode("note")}>Notatka</button>
    {#if variant === "popup"}<button role="tab" aria-selected={mode === "translate"} class:on={mode === "translate"} onclick={() => setMode("translate")}>Tłumacz</button>{/if}
    {#if !isMobile}<span class="hint"><kbd>Tab</kbd> zmienia</span>{/if}
  </div>

  {#if mode === "translate"}
    <Translator bind:this={translator} onnext={() => setMode("task")} {oncancel} />
  {:else}
  <textarea
    bind:this={field}
    bind:value={text}
    {rows}
    {onkeydown}
    spellcheck="false"
    placeholder={mode === "task"
      ? isMobile
        ? "Co trzeba zrobić? np. „raport pt 10:00”"
        : "Co trzeba zrobić? Termin dopisz normalnie, np. „raport pt 10:00”"
      : "Tytuł w pierwszej linii\nNiżej treść…"}
  ></textarea>

  <div class="status">
    {#if error}
      <span class="error">{error}</span>
    {:else if mode === "task" && (parsed.dueDate || parsed.dueTime)}
      Termin:
      {#if parsed.dueDate}<span class="chip">{dayFull(parsed.dueDate)}</span>{/if}
      {#if parsed.dueTime}<span class="chip">{parsed.dueTime}</span>{/if}
    {:else if mode === "task" && firstLine.trim()}
      Bez terminu
    {/if}
    <span class="keys">
      {#if isMobile}
        <button class="save" onclick={save}>Zapisz</button>
      {:else if mode === "task"}
        <span><kbd>Enter</kbd> zapisz</span>
      {:else}
        <span><kbd>Ctrl</kbd>+<kbd>Enter</kbd> zapisz</span>
      {/if}
      {#if variant === "popup"}<span><kbd>Esc</kbd> zamknij</span>{/if}
    </span>
  </div>
  {/if}
</div>

<style>
  .box {
    background: var(--bg);
    display: flex;
    flex-direction: column;
  }
  .box.inline {
    border: 1px solid var(--line);
    border-radius: 8px;
  }
  .box.inline:focus-within {
    border-color: var(--faint);
  }
  .box.popup {
    height: 100vh;
    border: 1px solid var(--line);
  }

  .modes {
    display: flex;
    gap: 2px;
    padding: 8px 10px 0;
  }
  .modes button {
    border: 0;
    background: none;
    padding: 3px 10px;
    border-radius: 5px;
    color: var(--muted);
    font-size: 13px;
  }
  .modes button:hover {
    color: var(--ink);
  }
  .modes button.on {
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 600;
  }
  .hint {
    margin-left: auto;
    font-size: 12px;
    color: var(--faint);
    align-self: center;
  }

  textarea {
    border: 0;
    outline: 0;
    background: none;
    resize: none;
    padding: 8px 14px;
    font-size: 15px;
  }
  .popup textarea {
    font-size: 17px;
    flex: 1;
  }
  .popup.note textarea {
    font-size: 15px;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px 8px;
    font-size: 13px;
    color: var(--muted);
    min-height: 34px;
  }
  .popup .status {
    border-top: 1px solid var(--line);
    background: var(--side);
  }
  .chip {
    padding: 1px 8px;
    border-radius: 5px;
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 600;
  }
  .save {
    border: 0;
    border-radius: 6px;
    padding: 5px 14px;
    background: var(--accent);
    color: #fff;
    font-weight: 600;
  }
  .error {
    color: var(--late);
  }
  .keys {
    margin-left: auto;
    display: flex;
    gap: 12px;
    font-size: 12px;
  }
</style>

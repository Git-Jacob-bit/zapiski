<script lang="ts">
  import DOMPurify from "dompurify";
  import { marked } from "marked";
  import { api } from "./api";
  import { taskMarkers } from "./markdown";

  type Props = {
    source: string;
    /** Wywoływane po kliknięciu checkboxa „- [ ]” z nową treścią. Bez tego checkboxy są tylko do odczytu. */
    onchange?: (source: string) => void;
    /** Kliknięcie poza linkiem i checkboxem. */
    onclick?: () => void;
    compact?: boolean;
  };
  let { source, onchange, onclick, compact = false }: Props = $props();

  const html = $derived.by(() => {
    const clean = DOMPurify.sanitize(marked.parse(source, { gfm: true, breaks: true, async: false }));
    // marked wyłącza checkboxy; gdy można je przełączać, mają wyglądać na aktywne.
    return onchange ? clean.replace(/(<input[^>]*?) disabled=""/g, "$1") : clean;
  });

  /** Pozycje znaczników „[ ]”/„[x]” w źródle, w kolejności checkboxów na ekranie. */
  const markers = $derived(taskMarkers(source));

  function toggle(index: number) {
    const at = markers[index];
    if (at === undefined) return;
    const flipped = source[at + 1] === " " ? "x" : " ";
    onchange?.(source.slice(0, at + 1) + flipped + source.slice(at + 2));
  }

  function handleClick(e: MouseEvent) {
    const target = e.target as HTMLElement;
    const link = target.closest("a");
    if (link) {
      // Linki otwieramy w przeglądarce systemowej, nie w oknie aplikacji.
      e.preventDefault();
      const href = link.getAttribute("href") ?? "";
      if (/^(https?:|mailto:)/i.test(href)) api.openUrl(href);
      return;
    }
    if (target instanceof HTMLInputElement && target.type === "checkbox") {
      e.preventDefault();
      if (!onchange) return;
      const boxes = [...(e.currentTarget as HTMLElement).querySelectorAll('input[type="checkbox"]')];
      toggle(boxes.indexOf(target));
      return;
    }
    if (!window.getSelection()?.toString()) onclick?.();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="md" class:compact class:interactive={!!onchange} onclick={handleClick}>
  {@html html}
</div>

<style>
  .md {
    line-height: 1.6;
    overflow-wrap: anywhere;
  }
  .md :global(:first-child) {
    margin-top: 0;
  }
  .md :global(:last-child) {
    margin-bottom: 0;
  }
  .md :global(h1),
  .md :global(h2),
  .md :global(h3) {
    line-height: 1.3;
    margin: 1.2em 0 0.4em;
  }
  .md :global(h1) {
    font-size: 19px;
  }
  .md :global(h2) {
    font-size: 16px;
  }
  .md :global(h3) {
    font-size: 14px;
  }
  .md :global(p),
  .md :global(ul),
  .md :global(ol),
  .md :global(pre),
  .md :global(blockquote),
  .md :global(table) {
    margin: 0 0 0.7em;
  }
  .md :global(ul),
  .md :global(ol) {
    padding-left: 22px;
  }
  .md :global(li:has(> input[type="checkbox"])) {
    list-style: none;
    margin-left: -20px;
  }
  .md :global(input[type="checkbox"]) {
    margin: 0 6px 0 0;
    vertical-align: -2px;
    accent-color: var(--accent);
  }
  .md.interactive :global(input[type="checkbox"]) {
    cursor: pointer;
  }
  .md :global(code) {
    font: 12.5px var(--mono);
    background: var(--side);
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 0 4px;
  }
  .md :global(pre) {
    background: var(--side);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 10px 12px;
    overflow: auto;
  }
  .md :global(pre code) {
    border: 0;
    padding: 0;
    background: none;
  }
  .md :global(blockquote) {
    border-left: 3px solid var(--line);
    padding-left: 12px;
    color: var(--muted);
  }
  .md :global(a) {
    color: var(--accent);
  }
  .md :global(table) {
    border-collapse: collapse;
  }
  .md :global(th),
  .md :global(td) {
    border: 1px solid var(--line);
    padding: 4px 8px;
  }
  .md :global(hr) {
    border: 0;
    border-top: 1px solid var(--line);
  }

  .compact {
    max-height: 7.5em;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 70%, transparent);
  }
  .compact :global(h1),
  .compact :global(h2),
  .compact :global(h3) {
    font-size: 14px;
    margin: 0.3em 0 0.1em;
  }
</style>

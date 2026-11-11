import { marked, type Token, type Tokens } from "marked";

/**
 * Pozycje znaczników „[ ]” / „[x]” w źródle, w tej samej kolejności co checkboxy w HTML.
 * Idziemy po tokenach parsera, a nie wyrażeniem regularnym po liniach — dzięki temu
 * „- [ ]” wewnątrz bloku kodu nie liczy się, a lista w cytacie („> - [ ]”) tak.
 */
export function taskMarkers(source: string): number[] {
  const found: number[] = [];
  let cursor = 0;

  const walk = (tokens: Token[]) => {
    for (const t of tokens) {
      if (t.type === "code" || t.type === "codespan" || t.type === "html") {
        // Przeskocz kod, żeby szukanie znacznika nie trafiło w jego środek.
        const at = source.indexOf(t.raw, cursor);
        if (at >= 0) cursor = at + t.raw.length;
        continue;
      }
      if (t.type === "list_item" && (t as Tokens.ListItem).task) {
        const re = /\[[ xX]\]/g;
        re.lastIndex = cursor;
        const m = re.exec(source);
        if (m) {
          found.push(m.index);
          cursor = m.index + 3;
        }
      }
      if (t.type === "list") walk((t as Tokens.List).items);
      else if ("tokens" in t && t.tokens) walk(t.tokens);
    }
  };

  walk(marked.lexer(source, { gfm: true }));
  return found;
}

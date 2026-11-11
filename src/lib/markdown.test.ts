import { describe, expect, it } from "vitest";
import { taskMarkers } from "./markdown";

const marks = (src: string) => taskMarkers(src).map((i) => src.slice(i, i + 3));

describe("taskMarkers", () => {
  it("zwykła lista", () => {
    expect(marks("- [ ] a\n- [x] b\n- c")).toEqual(["[ ]", "[x]"]);
  });

  it("pomija kod, liczy cytat i zagnieżdżenia", () => {
    const src = "```\n- [ ] w kodzie\n```\n\n> - [x] w cytacie\n\n- [ ] góra\n  - [ ] dół";
    const at = taskMarkers(src);
    expect(at).toHaveLength(3);
    expect(src.slice(at[0] - 4, at[0] + 3)).toBe("> - [x]");
    expect(src.slice(at[1], at[1] + 8)).toBe("[ ] góra");
    expect(src.slice(at[2], at[2] + 7)).toBe("[ ] dół");
  });

  it("kod w linii przed listą", () => {
    const src = "Użyj `- [ ]` tak:\n\n- [ ] tu";
    expect(src.slice(taskMarkers(src)[0], taskMarkers(src)[0] + 6)).toBe("[ ] tu");
  });
});

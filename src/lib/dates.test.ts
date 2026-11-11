import { describe, expect, it } from "vitest";
import { dayFull, dayShort, dayTitle, parseTask } from "./dates";

// Środa, 11 listopada 2026, południe.
const now = new Date(2026, 10, 11, 12, 0);
const p = (text: string) => parseTask(text, now);

describe("parseTask", () => {
  it.each([
    ["zadzwonić do Marka jutro 10:00", "zadzwonić do Marka", "2026-11-12", "10:00"],
    ["raport pt", "raport", "2026-11-13", null],
    ["raport do pt", "raport", "2026-11-13", null],
    ["spotkanie w środę o 14:30", "spotkanie", "2026-11-18", "14:30"],
    ["wysłać ofertę za 3 dni o 9", "wysłać ofertę", "2026-11-14", "09:00"],
    ["urlop za tydzień", "urlop", "2026-11-18", null],
    ["przegląd umowy 20.11", "przegląd umowy", "2026-11-20", null],
    ["faktura 05.01", "faktura", "2027-01-05", null],
    ["przegląd 3.02.2028", "przegląd", "2028-02-03", null],
    ["backup 16:30", "backup", "2026-11-11", "16:30"],
    ["Pojutrze: kupić toner", "Pojutrze: kupić toner", null, null],
    ["zamknąć sprint pojutrze", "zamknąć sprint", "2026-11-13", null],
    ["kupić mleko", "kupić mleko", null, null],
    ["termin 31.11 nie istnieje", "termin 31.11 nie istnieje", null, null],
    ["spotkanie w biurze", "spotkanie w biurze", null, null],
  ])("%s", (text, title, dueDate, dueTime) => {
    expect(p(text)).toEqual({ title, dueDate, dueTime });
  });
});

it("sama godzina przy edycji nie zmienia dnia", () => {
  expect(parseTask("raport 10:00", now, false)).toEqual({ title: "raport", dueDate: null, dueTime: "10:00" });
});

describe("etykiety dni", () => {
  it("względne i liczbowe", () => {
    expect(dayShort("2026-11-11", now)).toBe("dziś");
    expect(dayShort("2026-11-10", now)).toBe("wczoraj");
    expect(dayShort("2026-11-20", now)).toBe("pt 20.11");
    expect(dayShort("2027-01-05", now)).toBe("wt 05.01.2027");
    expect(dayFull("2026-11-12", now)).toBe("jutro, czw 12.11");
    expect(dayTitle("2026-11-11", now)).toBe("Środa, 11 listopada");
  });
});

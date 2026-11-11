// Daty jako napisy RRRR-MM-DD w czasie lokalnym — tak samo jak w bazie.

const WD_SHORT = ["nd", "pon", "wt", "śr", "czw", "pt", "sob"];
const WD_LONG = ["niedziela", "poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota"];
const MONTHS = [
  "stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca",
  "lipca", "sierpnia", "września", "października", "listopada", "grudnia",
];

const WEEKDAYS: [RegExp, number][] = [
  [/^(nd|niedz|niedziela|niedzielę|niedziele)$/, 0],
  [/^(pon|poniedziałek|poniedzialek)$/, 1],
  [/^(wt|wtorek)$/, 2],
  [/^(śr|sr|środa|środę|sroda|srode)$/, 3],
  [/^(czw|czwartek)$/, 4],
  [/^(pt|piątek|piatek)$/, 5],
  [/^(sob|sobota|sobotę|sobote)$/, 6],
];

const RELATIVE: Record<number, string> = { [-1]: "wczoraj", 0: "dziś", 1: "jutro", 2: "pojutrze" };

const pad = (n: number) => String(n).padStart(2, "0");

export function iso(d: Date): string {
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function fromIso(date: string): Date {
  const [y, m, d] = date.split("-").map(Number);
  return new Date(y, m - 1, d);
}

export function addDays(d: Date, n: number): Date {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
}

export function today(now = new Date()): string {
  return iso(now);
}

/** „2026-11-11 09:12:00” → „09:12” */
export function timeOf(timestamp: string): string {
  return timestamp.slice(11, 16);
}

function daysFrom(date: string, now: Date): number {
  return Math.round((fromIso(date).getTime() - fromIso(iso(now)).getTime()) / 86_400_000);
}

function numeric(date: string, now: Date): string {
  const d = fromIso(date);
  const year = d.getFullYear() === now.getFullYear() ? "" : `.${d.getFullYear()}`;
  return `${WD_SHORT[d.getDay()]} ${pad(d.getDate())}.${pad(d.getMonth() + 1)}${year}`;
}

/** „jutro” albo „pt 13.11” — do list. */
export function dayShort(date: string, now = new Date()): string {
  return RELATIVE[daysFrom(date, now)] ?? numeric(date, now);
}

/** „jutro, czw 12.11” — gdy trzeba jednoznacznie. */
export function dayFull(date: string, now = new Date()): string {
  const rel = RELATIVE[daysFrom(date, now)];
  return rel ? `${rel}, ${numeric(date, now)}` : numeric(date, now);
}

/** „Środa, 11 listopada” */
export function dayTitle(date: string, now = new Date()): string {
  const d = fromIso(date);
  const name = WD_LONG[d.getDay()];
  const year = d.getFullYear() === now.getFullYear() ? "" : ` ${d.getFullYear()}`;
  return `${name[0].toUpperCase()}${name.slice(1)}, ${d.getDate()} ${MONTHS[d.getMonth()]}${year}`;
}

export type Parsed = { title: string; dueDate: string | null; dueTime: string | null };

/**
 * Wyciąga termin z treści zadania, np. „raport pt 10:00”.
 * Rozpoznane słowa znikają z tytułu. Rozumie: dziś, jutro, pojutrze, dni tygodnia
 * (z „w/we/do/na” przed nimi), „za N dni”, „za tydzień”, 20.11, 20.11.2027, 14:30, „o 9”.
 */
export function parseTask(text: string, now = new Date(), timeMeansToday = true): Parsed {
  const toks = text.trim().split(/\s+/).filter(Boolean);
  const used = new Set<number>();
  const base = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  let dueDate: string | null = null;
  let dueTime: string | null = null;

  const word = (i: number) => (toks[i] ?? "").toLowerCase().replace(/[,;]$/, "");
  const takePrefix = (i: number, prefixes: string[]) => {
    if (i > 0 && !used.has(i - 1) && prefixes.includes(word(i - 1))) used.add(i - 1);
  };
  const setDate = (d: Date, i: number) => {
    dueDate = iso(d);
    used.add(i);
    takePrefix(i, ["w", "we", "do", "na"]);
  };

  for (let i = 0; i < toks.length; i++) {
    const w = word(i);
    let m: RegExpMatchArray | null;

    if (w === "dziś" || w === "dzis" || w === "dzisiaj") {
      setDate(base, i);
    } else if (w === "jutro") {
      setDate(addDays(base, 1), i);
    } else if (w === "pojutrze") {
      setDate(addDays(base, 2), i);
    } else if (w === "za" && (word(i + 1) === "tydzień" || word(i + 1) === "tydzien")) {
      dueDate = iso(addDays(base, 7));
      used.add(i).add(i + 1);
      i++;
    } else if (w === "za" && /^\d{1,3}$/.test(word(i + 1)) && /^(dni|dzień|dzien)$/.test(word(i + 2))) {
      dueDate = iso(addDays(base, Number(word(i + 1))));
      used.add(i).add(i + 1).add(i + 2);
      i += 2;
    } else if ((m = w.match(/^(\d{1,2})\.(\d{1,2})(?:\.(\d{4}))?\.?$/))) {
      const [day, month] = [Number(m[1]), Number(m[2])];
      const d = new Date(m[3] ? Number(m[3]) : base.getFullYear(), month - 1, day);
      if (d.getMonth() !== month - 1 || d.getDate() !== day) continue; // np. 31.11
      if (!m[3] && d < base) d.setFullYear(d.getFullYear() + 1);
      setDate(d, i);
    } else if ((m = w.match(/^(\d{1,2}):(\d{2})$/)) && Number(m[1]) < 24 && Number(m[2]) < 60) {
      dueTime = `${pad(Number(m[1]))}:${m[2]}`;
      used.add(i);
      takePrefix(i, ["o"]);
    } else if (w === "o" && (m = word(i + 1).match(/^(\d{1,2})$/)) && Number(m[1]) < 24) {
      dueTime = `${pad(Number(m[1]))}:00`;
      used.add(i).add(i + 1);
      i++;
    } else {
      const wd = WEEKDAYS.find(([re]) => re.test(w));
      if (wd) setDate(addDays(base, (wd[1] - base.getDay() + 7) % 7 || 7), i);
    }
  }

  // Sama godzina przy nowym zadaniu znaczy „dziś”. Przy edycji (`timeMeansToday = false`)
  // zostawiamy datę pustą, żeby wywołujący zachował dotychczasowy dzień.
  if (dueTime && !dueDate && timeMeansToday) dueDate = iso(base);
  return { title: toks.filter((_, i) => !used.has(i)).join(" "), dueDate, dueTime };
}

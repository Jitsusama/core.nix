// How the network page says figures, times and names in words, and makes
// a record's words safe to put in markup. Nothing here touches the page,
// so each is proven in node.

import type { Device } from "./model.ts";

/** The minus sign, rather than a hyphen, before a figure below zero. */
const MINUS = "\u2212";

const KILO = 1e3;
/** A cable's speed comes in whole hundreds of megabits. */
const HUNDRED = 100;
const MEGA = 1e6;
const SIXTY = 60;
const HOURS_A_DAY = 24;
/** Under two days, hours say it; from two on, days do. */
const HOURS_SAID = 48;
/** A year's days and a month's, each the mean, which is near enough for a span said whole. */
const DAYS_A_YEAR = 365.25;
const DAYS_A_MONTH = DAYS_A_YEAR / 12;
/** Under two months, days say it; under two years, months; from two on, years do. */
const SAID_FROM = 2;
/** Under two minutes, a moment says it. */
const A_MOMENT_S = 120;

/** A trailing zero, or a point with only zeros after it. */
const TRAILING_ZEROS = /\.0+$|(?<kept>\.\d*?)0+$/u;
const IPV4 = /^\d+\.\d+\.\d+\.\d+$/u;
const TOP_FLOOR = /attic|upstairs|upper|second|top|loft/u;
const LOW_FLOOR = /basement|cellar|lower|garage/u;
const MAIN_FLOOR = /main|ground|first|living|kitchen/u;

/** `words` made safe to put in markup, in an element or an attribute. */
function escaped(words: string): string {
  return words
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

/** `n` of `one`, made plural past one. */
function plural(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** A signal in dBm, its minus a minus sign. */
function dbm(n: number): string {
  return `${n < 0 ? MINUS : ""}${Math.abs(n)}`;
}

/**
 * A temperature in degrees Celsius, to the tenth a thermostat reads it
 * to, its minus a minus sign, and none on a figure that rounds to nothing.
 */
function degrees(c: number): string {
  const fixed = Math.abs(c).toFixed(1);
  return `${c < 0 && Number(fixed) !== 0 ? MINUS : ""}${fixed}\u00b0`;
}

/** How many significant digits a measured rate keeps, as the design asks. */
const DIGITS = 3;
/** The smallest unit a rate given in Mb/s is said in, whatever its size. */
const BITS: readonly [number, string] = [1 / MEGA, "b/s"];
/** Each unit a rate given in Mb/s may be said in, the largest first. */
const RATES: readonly (readonly [number, string])[] = [
  [KILO, "Gb/s"],
  [1, "Mb/s"],
  [1 / KILO, "kb/s"],
  BITS,
];

/**
 * A measured rate given in Mb/s, in three figures, in the largest unit it
 * is at least one of once rounded: 370 Mb/s, 1.20 Gb/s, 400 kb/s, and
 * 0 b/s for none, as under a bit a second is. net's figures.rs says them
 * the same way, held to the same cases (tests/rates.json).
 */
function rate(mbps: number): string {
  const rounded = (value: number): number => Number(value.toPrecision(DIGITS));
  const [bit] = BITS;
  if (!(Number.isFinite(mbps) && rounded(mbps / bit) >= 1)) {
    return "0 b/s";
  }
  const [scale, unit] = RATES.find(([s]) => rounded(mbps / s) >= 1) ?? BITS;
  const near = rounded(mbps / scale);
  // toFixed rather than toPrecision, which writes 1000 as "1.00e+3".
  const power = Number(near.toExponential().split("e")[1]);
  return `${near.toFixed(Math.max(0, DIGITS - 1 - power))} ${unit}`;
}

/**
 * A link's speed given in Mb/s, which names the link rather than measures
 * it, so it keeps the digits it's named by. A cable's come in hundreds of
 * megabits and read 1 Gb/s or 2.5 Gb/s; Wi-Fi's read as they're named,
 * 866, 1201 or 72.2 Mb/s.
 */
function linkSpeed(mbps: number): string {
  const near = Number(mbps.toFixed(2));
  const trim = (n: number): string => n.toFixed(2).replace(TRAILING_ZEROS, "$<kept>");
  return near >= KILO && near % HUNDRED === 0 ? `${trim(near / KILO)} Gb/s` : `${trim(near)} Mb/s`;
}

/**
 * A span of `s` seconds as its largest whole unit: its count, and the unit's one word. A long
 * one is said as a person would, in months and then years, since eero first saw some devices
 * years ago and thousands of days read as no age at all.
 */
function spanOf(s: number): readonly [number, string] {
  const minutes = Math.floor(Math.max(0, s) / SIXTY);
  if (minutes < SIXTY) {
    return [Math.max(1, minutes), "minute"];
  }
  const hours = Math.floor(minutes / SIXTY);
  if (hours < HOURS_SAID) {
    return [hours, "hour"];
  }
  const days = Math.floor(hours / HOURS_A_DAY);
  const [months, years] = [Math.floor(days / DAYS_A_MONTH), Math.floor(days / DAYS_A_YEAR)];
  if (months < SAID_FROM) {
    return [days, "day"];
  }
  return years < SAID_FROM ? [months, "month"] : [years, "year"];
}

/** How long `s` seconds is, in the largest unit that says it: 3 years, 12 days, 1 minute. */
function lasted(s: number): string {
  const [count, unit] = spanOf(s);
  return plural(count, unit);
}

/**
 * How long before `now` the moment `at` was, both in seconds: a moment ago
 * under two minutes, so the words move at most once a minute, then in the
 * largest unit that says it.
 */
function ago(at: number, now: number): string {
  const gap = Math.max(0, now - at);
  return gap < A_MOMENT_S ? "a moment ago" : `${lasted(gap)} ago`;
}

/** What an age told from `at` says at `now`: how long ago, or, as `for`, how long since. */
function ageSaid(at: number, now: number, form: "ago" | "for"): string {
  return form === "for" ? lasted(now - at) : ago(at, now);
}

/**
 * An age as markup that holds the moment it is told from, so the page tells it again each
 * minute in place, drawing nothing else: how long ago `at` was, or, as `for`, how long it has
 * been since. Its words are the page's own, so nothing in them needs making safe.
 */
function age(at: number, now: number, form: "ago" | "for" = "ago"): string {
  const how = form === "for" ? " data-for" : "";
  return `<span class="age" data-at="${at}"${how}>${ageSaid(at, now, form)}</span>`;
}

/**
 * An age in a drawing: its element, the moment it holds, how it is said, then what it says.
 * The moment is whatever `age` wrote, one below zero or between seconds too, so every age a
 * drawing holds is one of these, in the order the page finds them drawn.
 */
const AGES = /(?<held><span class="age") data-at="(?<at>[^"]*)"(?<how>(?: data-for)?>)[^<]*/gu;

/**
 * `drawing` with each age's moment and what it says taken out: two drawings alike but for the
 * minute they were made in, or for when net last read what they draw, read the same, so one
 * isn't written over the other. Each round of net reads the modem anew and tells when eero
 * last read its devices, so those moments move though no word of a row does.
 */
function ageless(drawing: string): string {
  return drawing.replaceAll(AGES, "$<held>$<how>");
}

/** The moment each age in `drawing` is told from, in the order they stand. */
function momentsOf(drawing: string): readonly string[] {
  return [...drawing.matchAll(AGES)].map((each) => each.groups?.["at"] ?? "");
}

/** `words` joined as a list is said, the last with "and". */
function listed(words: readonly string[]): string {
  return words.length < 2
    ? words.join("")
    : `${words.slice(0, -1).join(", ")} and ${words.at(-1) ?? ""}`;
}

/** A device's first IPv4 address, the one a person types. */
function v4(device: Device): string | undefined {
  return device.addresses.find((address) => IPV4.test(address));
}

/** A name as an address's fragment: plain letters and digits, dashed. */
function slug(name: string): string {
  return name
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, "-")
    .replace(/^-|-$/gu, "");
}

/** The floors a name can say, top first, and mid-house for none. */
const FLOORS = { top: 0, main: 1, mid: 2, low: 3 } as const;

/**
 * A floor's place from the words its eero's name holds, top floor first;
 * a name with none of them sits mid-house.
 */
function rank(name: string): number {
  const n = name.toLowerCase();
  if (TOP_FLOOR.test(n)) {
    return FLOORS.top;
  }
  if (LOW_FLOOR.test(n)) {
    return FLOORS.low;
  }
  if (MAIN_FLOOR.test(n)) {
    return FLOORS.main;
  }
  return FLOORS.mid;
}

/** Whether a floor of `name` is under the ground, by the same words. */
function underGround(name: string): boolean {
  return rank(name) === FLOORS.low;
}

export {
  age,
  ageless,
  ageSaid,
  ago,
  dbm,
  degrees,
  escaped,
  lasted,
  linkSpeed,
  listed,
  momentsOf,
  plural,
  rank,
  rate,
  slug,
  underGround,
  v4,
};

// How things stand, as the page says it: how full a cell's context is, a
// verdict of well, watch or tend for a machine with the words that say why,
// and the realm's balance in the words `mycelium balance` says it in.
// Decided from the reading alone, apart from the drawing, which only sets
// each in its row.

import { JOINED, leftWords } from "./when.ts";
import { type Cell, type Machine, NUMBER, plural } from "./words.ts";

// Percent of a machine's cpu or memory worth a look.
const PRESSURE_WATCH = 85;
// Percent of battery left that wants tending.
const CHARGE_TEND = 20;
// A sandbox this near its end is worth a look.
const LEASE_WATCH_MS = 30 * 60_000;
// A lease this far out is no provider's: the machine is the person's to keep.
const KEPT_MS = 100 * 365 * 86_400_000;
const PERCENT = 100;
const GIB = 2 ** 30;
const THOUSAND = 1000;
const MILLION = 1e6;

/** How a thing stands: well, watch or tend, as 0, 1 and 2. */
export type Verdict = 0 | 1 | 2;

/** A verdict and the words saying why. */
export interface Health {
  readonly v: Verdict;
  readonly words: string;
}

/** How full a cell's context is, from 0 to 1, or 0 where it says nothing. */
export const contextShare = (s: Cell): number => {
  const c = s.usage?.context;
  return c?.limit ? c.used / c.limit : 0;
};

/** A count of tokens, in thousands or millions. */
export const compactCount = (n: number): string =>
  n >= MILLION
    ? `${NUMBER.format(Number((n / MILLION).toFixed(1)))}M`
    : `${NUMBER.format(Math.round(n / THOUSAND))}k`;

/** How full a cell's context is, in words, or nothing where it says nothing. */
export const contextWords = (s: Cell): string => {
  const c = s.usage?.context;
  return c?.limit
    ? `context ${Math.round(contextShare(s) * PERCENT)}% of ${compactCount(c.limit)}`
    : "";
};

/** A machine as the map's reading holds it, of what its health reads. */
export interface MachineFacts extends Machine {
  readonly leaves_at?: string | null | undefined;
  readonly declared?: { readonly leaves_at?: string | null | undefined } | null | undefined;
  /** How pressed it is, as a peer's node says it, so in no shape for sure. */
  readonly pressure?: unknown;
  readonly power?:
    | { readonly on_battery?: boolean | null | undefined; readonly charge?: number | null }
    | null
    | undefined;
  /** The resources it runs short of, as a peer's node says them. */
  readonly over?: unknown;
  readonly available?: number | null | undefined;
  readonly disk?: number | null | undefined;
  readonly disk_free?: number | null | undefined;
  readonly disk_band?: string | null | undefined;
}

/**
 * When a machine a provider lent leaves, as it declares: at its lease's end.
 * Bare metal never does, so the map tells them apart by what each machine
 * says of itself, never by its name or its provider's.
 */
export const leavesAt = (x: MachineFacts | null | undefined): string | null =>
  x?.leaves_at || x?.declared?.leaves_at || null;

/** Bytes, in whole gibibytes, the figure kept with its unit, or nothing where there are none. */
export const gib = (bytes: number | null | undefined): string =>
  bytes === null || bytes === undefined ? "" : `${(bytes / GIB).toFixed(0)}${JOINED}GiB`;

/**
 * Whether a lease ending at `end` is one the person keeps rather than one
 * that runs out: a cloud machine made for him to keep declares its end in
 * the year 9999, so it is never said as so many thousand days left. A
 * century is far past any lease a provider lends, so a real one, however
 * long, still counts down.
 */
const kept = (end: string, at: string): boolean => Date.parse(end) - Date.parse(at) >= KEPT_MS;

/** How long a lease has left, or that it is kept. */
const leaseWords = (end: string, at: string): string =>
  kept(end, at) ? "kept until you let it go" : leftWords(end, at);

/** A machine's pressure, only where each share of it is a number. */
interface Pressure {
  readonly cpu: number;
  readonly memory: number;
  readonly io: number;
}

const SHARES = ["cpu", "memory", "io"] as const;

/** A machine's pressure where its node said all of it, as a number each. */
const pressureOf = (x: MachineFacts): Pressure | null => {
  const p = x.pressure;
  if (typeof p !== "object" || p === null) {
    return null;
  }
  const said: Record<string, unknown> = { ...p };
  const [cpu, memory, io] = SHARES.map((share) => said[share]);
  return typeof cpu === "number" && typeof memory === "number" && typeof io === "number"
    ? { cpu, memory, io }
    : null;
};

/** What a machine runs short of, as names, whatever else its node sent. */
const overOf = (x: MachineFacts): string[] =>
  Array.isArray(x.over) ? x.over.filter((name) => typeof name === "string") : [];

const leaseShort = (x: MachineFacts, at: string): boolean => {
  const end = leavesAt(x);
  return end !== null && Date.parse(end) - Date.parse(at) < LEASE_WATCH_MS;
};

/** The disk guard's bands past filling, each said after a machine's free disk. */
const FULL: Readonly<Record<string, string>> = {
  "nearly-full": ", nearly full",
  "critically-full": ", critically full",
};

/** Every band the disk guard says that a machine's free disk is said with. */
const BAND_WORDS: Readonly<Record<string, string>> = { filling: ", filling", ...FULL };

/**
 * Why a machine wants tending, each reason short, or none where it doesn't:
 * it isn't ready, it runs short of something, its battery is nearly out, or
 * its disk is nearly or critically full. The foot's one line says these, and
 * the machine's own row everything else beside them.
 */
export const machineTrouble = (x: MachineFacts): readonly string[] => {
  const over = overOf(x);
  const charge = x.power?.on_battery ? x.power.charge : null;
  const low = charge !== null && charge !== undefined && charge < CHARGE_TEND;
  const band = typeof x.disk_band === "string" ? x.disk_band : "";
  return [
    x.state === "ready" ? "" : x.state || "not ready",
    over.length > 0 ? `${over.join(" and ")} short` : "",
    low ? `battery at ${charge}%` : "",
    Object.hasOwn(FULL, band) ? `disk ${band.replaceAll("-", " ")}` : "",
  ].filter(Boolean);
};

const machineVerdict = (x: MachineFacts, at: string): Verdict => {
  const p = pressureOf(x);
  if (machineTrouble(x).length > 0) {
    return 2;
  }
  const pressed = p && (p.cpu >= PRESSURE_WATCH || p.memory >= PRESSURE_WATCH);
  // A filling disk is said but never watched, as the system page has it: the
  // band calls a disk filling under a quarter free, and the disk guard, where
  // one runs, takes back what regenerates by itself, so only a nearly full
  // one wants the reader.
  return pressed || leaseShort(x, at) ? 1 : 0;
};

/**
 * What a machine says of itself, each fact alone and in its order: its
 * state where it isn't ready, its pressure, what it runs short of, its
 * memory, disk and battery, and a lent one's time left. A machine's row
 * in the outline shows them once it is open, each a thing a line breaks
 * before and never inside.
 */
export const machineFacts = (x: MachineFacts, at: string): readonly string[] => {
  const p = pressureOf(x);
  const over = overOf(x);
  const charge = x.power?.on_battery ? x.power.charge : null;
  const end = leavesAt(x);
  const band =
    typeof x.disk_band === "string" && Object.hasOwn(BAND_WORDS, x.disk_band)
      ? BAND_WORDS[x.disk_band]
      : "";
  const disk = x.disk ? `${gib(x.disk_free)} of ${gib(x.disk)} disk free${band}` : "";
  return [
    x.state === "ready" ? "" : (x.state ?? ""),
    p ? `cpu ${Math.round(p.cpu)}%, memory ${Math.round(p.memory)}%, io ${Math.round(p.io)}%` : "",
    over.length > 0 ? `${over.join(" and ")} short` : "",
    x.available === null || x.available === undefined ? "" : `${gib(x.available)} memory free`,
    disk,
    charge === null || charge === undefined ? "" : `on battery, ${charge}%`,
    end === null ? "" : leaseWords(end, at),
  ].filter(Boolean);
};

/**
 * How a machine stands, and why: a verdict, and in one sentence whatever
 * `lead` says first, then each of its facts.
 */
export const machineHealth = (
  x: MachineFacts,
  at: string,
  lead: readonly string[] = [],
): Health => ({
  v: machineVerdict(x, at),
  words: [...lead, ...machineFacts(x, at)].join("; ") || "nothing said",
});

/** A machine's share of the realm's work, as the balance service reads it. */
export interface Share {
  readonly load?: number | null | undefined;
  readonly over?: boolean | null | undefined;
  readonly room?: boolean | null | undefined;
  readonly busy?: number | null | undefined;
  readonly idle?: number | null | undefined;
  readonly busy_per_core?: number | null | undefined;
}

/** What the balance holds wrong over most of the last ten minutes. */
export interface Flag {
  readonly flag: string;
  readonly hot?: string | null | undefined;
  readonly cool?: string | null | undefined;
  readonly machine?: string | null | undefined;
  readonly spent?: string | null | undefined;
}

/** How loaded a machine is, as a percentage, or nothing where it doesn't say. */
export const loadWords = (load: unknown): string =>
  typeof load === "number" ? `${Math.round(load * PERCENT)}%` : "";

const STANDS_WORDS = {
  over: "over its limits",
  room: "with room for more",
  full: "with no room for more",
} as const;

const standsOf = (share: Share): string => {
  if (share.over) {
    return STANDS_WORDS.over;
  }
  return share.room ? STANDS_WORDS.room : STANDS_WORDS.full;
};

/** A machine's share of the realm's work, in the words `mycelium balance` says it in. */
export const shareWords = (share: Share): string => {
  const load = loadWords(share.load);
  const each =
    typeof share.busy_per_core === "number"
      ? `, ${Number(share.busy_per_core.toFixed(2))} busy a core`
      : "";
  const sessions =
    typeof share.busy === "number"
      ? `; ${plural(share.busy, "cell")} busy and ${NUMBER.format(share.idle || 0)} idle${each}`
      : "";
  return `${load ? `${load} loaded, ` : ""}${standsOf(share)}${sessions}`;
};

/** The flags the balance holds, those that say what they are. */
export const heldFlags = (balance: unknown): readonly Flag[] => {
  const held =
    typeof balance === "object" && balance !== null && "held" in balance ? balance.held : null;
  return Array.isArray(held) ? held.filter((f): f is Flag => typeof f?.flag === "string") : [];
};

/** The machines a flag names. */
export const flagNames = (f: Flag): readonly string[] =>
  [f.hot, f.cool, f.machine].filter((name): name is string => Boolean(name));

/**
 * What a flag says, as `mycelium balance` says it. In a machine's own
 * drawer, `self` is that machine, said as "it". A held flag is worth
 * watching, never a fault: placing is the realm's, not the machine's.
 */
export const flagWords = (f: Flag, self: string | null = null): string => {
  const its = (name: string | null | undefined): string => (name === self ? "its" : `${name}'s`);
  if (f.flag === "hot_while_cool") {
    if (f.hot === self) {
      return `it is over while ${f.cool} has room, so new work should go to ${f.cool}`;
    }
    if (f.cool === self) {
      return `${f.hot} is over while this has room, so new work should come here`;
    }
    return `${f.hot} is over while ${f.cool} has room, so new work should go to ${f.cool}`;
  }
  if (f.flag === "stranded") {
    return f.spent === "memory"
      ? `${its(f.machine)} memory is nearly all used while its processors idle`
      : `${its(f.machine)} processors are spent while half its memory or more is free`;
  }
  if (f.flag === "stale") {
    return `${its(f.machine)} facts are too old to place by`;
  }
  if (f.flag === "imbalanced") {
    return "the machines' loads are uneven, so new work leans to the least loaded";
  }
  return f.flag.replace(/_/gu, " ");
};

// What the outline reads of one machine, whichever row it falls in: how it stands, the cells
// it holds, its processor, memory, disk and battery on one scale and which of them is nearest
// full, each look it carries with the reading it names, the last digits a cloud machine goes
// by and the part a row's names share, and the days machines out of reach were last heard
// over. Which row a machine falls in is outline.ts's. Nothing here touches the page, so each
// case is tried in Node (tests/readings.test.ts).

import type { Health, Thing, ThingLook } from "./model.ts";

/** How a thing stands, as the page draws it: well, worth a look, in trouble or not read. */
type Tone = "well" | "look" | "trouble" | "unread";

/** A day's milliseconds, and the most days out of reach drawn a bar each. */
const DAY = 86_400_000;
const DAYS_DRAWN = 14;

/** How each health is drawn. */
const TONES: { readonly [health in Health]: Tone } = {
  good: "well",
  watch: "look",
  bad: "trouble",
  unread: "unread",
};

/** How each tone ranks, the one most worth Joel's eye first. */
const RANK: readonly Tone[] = ["trouble", "look", "unread", "well"];

/** The tone `health` is drawn in. */
function toneOf(health: Health): Tone {
  return TONES[health];
}

/** The worse of two tones, as RANK orders them. */
function worse(one: Tone, other: Tone): Tone {
  return RANK.indexOf(other) < RANK.indexOf(one) ? other : one;
}

/** The cells a machine holds, busy and idle, or none where the mycelium's health wasn't read. */
function cellsOn(thing: Thing): number | undefined {
  const { cells } = thing.ties;
  return cells === undefined ? undefined : cells.busy + cells.idle;
}

/** A machine's readings as shares of the whole, each none where its node didn't say. */
interface Readings {
  /** How busy its processor is. */
  readonly processor: number | undefined;
  /** How much of its memory is in use. */
  readonly memory: number | undefined;
  /** How much of its disk is full. */
  readonly disk: number | undefined;
  /** How far its battery is charged, where it has one. */
  readonly battery: number | undefined;
}

/** `share` held to what a meter can draw: none to all. */
function onScale(share: number): number {
  return Math.max(0, Math.min(1, share));
}

/** The share of `whole` that isn't `free`, held to what a meter can draw. */
function usedOf(whole: number | undefined, free: number | undefined): number | undefined {
  if (whole === undefined || free === undefined || whole <= 0) {
    return undefined;
  }
  return onScale(1 - free / whole);
}

/** The readings of `thing`, each on the one scale every meter is drawn to: none to all. */
function readingsOf(thing: Thing): Readings {
  const { cpuBusy, memory, memoryAvailable, disk, diskFree, charge } = thing.ties.figures;
  return {
    processor: cpuBusy === undefined ? undefined : onScale(cpuBusy),
    memory: usedOf(memory, memoryAvailable),
    disk: usedOf(disk, diskFree),
    battery: charge === undefined ? undefined : onScale(charge / 100),
  };
}

/** The three every machine has, in the order they are drawn and said. */
const THREE = ["processor", "memory", "disk"] as const;

/**
 * Which of a machine's three is nearest full, the one its row says and draws brightest; the
 * first of them where two stand alike, and none where none was read.
 */
function nearestOf(readings: Readings): (typeof THREE)[number] | undefined {
  return THREE.reduce<(typeof THREE)[number] | undefined>((nearest, each) => {
    const share = readings[each];
    const most = nearest === undefined ? undefined : readings[nearest];
    return share !== undefined && (most === undefined || share > most) ? each : nearest;
  }, undefined);
}

/** The readings a look may name, in the words the daemon's looks say them in. */
const READINGS = ["processor", "memory", "disk", "battery"] as const;
type Reading = (typeof READINGS)[number];

/** One look of a machine: what it says, why it matters, how bad, and the reading it names. */
interface Asked {
  readonly side: string;
  readonly matters: string;
  readonly tone: Tone;
  /** The reading its words name, which is drawn in its tone; none for a look that names none. */
  readonly reading: Reading | undefined;
}

/** What a machine's side says when the node can't reach it, which its row already says. */
const OUT_OF_REACH = "out of reach";

/**
 * Every look of `thing`, the worst first as the daemon lists them, each with the reading its
 * words name. Being out of reach is no look here, since the row a machine is in says it.
 */
function asksOf(thing: Thing): readonly Asked[] {
  const looks: readonly ThingLook[] =
    thing.looks ?? thing.side.map((side) => ({ side, matters: "" }));
  return looks
    .filter((look) => look.side !== OUT_OF_REACH)
    .map((look) => ({
      side: look.side,
      matters: look.matters,
      tone: toneOf(look.health ?? thing.health),
      reading: READINGS.find((each) => look.side.includes(each)),
    }));
}

/** The tone each reading of `thing` is drawn in, where a look names it. */
function goldOf(thing: Thing): ReadonlyMap<Reading, Tone> {
  const named = new Map<Reading, Tone>();
  for (const { reading, tone } of asksOf(thing)) {
    if (reading !== undefined) {
      named.set(reading, worse(named.get(reading) ?? "well", tone));
    }
  }
  return named;
}

/** The digits a cloud machine goes by: the last six of its name. */
const TAIL_DIGITS = 6;
const TAIL = /\d{6}$/u;

/** The most of a name with no such digits that is shown before it's cut. */
const SHORT_NAME = 14;

/** What a cloud machine goes by in a row, and whether more of its name came before it. */
interface Tail {
  readonly said: string;
  readonly cut: boolean;
}

/**
 * What a cloud machine goes by in a row: the last six digits of its name; a name that doesn't
 * end in six digits whole when it's short, and its last letters otherwise. Its whole name is
 * in its opened row.
 */
function tailOf(name: string): Tail {
  const digits = TAIL.exec(name)?.[0];
  if (digits !== undefined) {
    return { said: digits, cut: digits.length < name.length };
  }
  return name.length <= SHORT_NAME
    ? { said: name, cut: false }
    : { said: name.slice(-SHORT_NAME), cut: true };
}

/** The part every name of a row shares, and whether the digits shown are all that follows it. */
interface Shared {
  readonly lead: string;
  /** Whether each name is the lead and then exactly the digits its row shows. */
  readonly whole: boolean;
}

/**
 * The part every one of `names` opens with, said once under their rows, or none where there
 * are fewer than two names, they share nothing, or one of them isn't told by its last digits.
 */
function sharedOf(names: readonly string[]): Shared | undefined {
  const [first, ...rest] = names;
  if (first === undefined || rest.length === 0 || !names.every((name) => TAIL.test(name))) {
    return undefined;
  }
  // It stops short of the digits shown, so it never says a digit twice.
  const shortest = Math.min(...names.map((name) => name.length - TAIL_DIGITS));
  const lead = rest.reduce(
    (shared, name) => {
      let alike = 0;
      while (alike < shared.length && name[alike] === shared[alike]) {
        alike += 1;
      }
      return shared.slice(0, alike);
    },
    first.slice(0, shortest),
  );
  if (lead === "") {
    return undefined;
  }
  return {
    lead,
    whole: names.every((name) => name.length === lead.length + TAIL_DIGITS),
  };
}

/** When the machines out of reach were last heard, counted by the day. */
interface Heard {
  /** How many were last heard on each day, the oldest day first and today last. */
  readonly days: readonly number[];
  /** The first day drawn, which holds every machine heard before it too when `earlier`. */
  readonly from: number;
  readonly earlier: boolean;
  /** When the one longest unheard was last heard. */
  readonly oldest: number | undefined;
  /** How many the node never heard, which no day holds. */
  readonly never: number;
}

/** The start of the local day `time` falls in. */
function dayOf(time: number): number {
  const day = new Date(time);
  day.setHours(0, 0, 0, 0);
  return day.getTime();
}

/**
 * The start of the local day `ago` days before the one starting at `today`, or after it for a
 * day to come: half a day past the step, so a day of 23 or 25 hours still lands on its own. The
 * one place the page steps by the local day, for the times it says and the bars it draws.
 */
function daysBack(today: number, ago: number): number {
  return dayOf(today - ago * DAY + DAY / 2);
}

/**
 * When each of `away` was last heard, a count for each day up to `now`, fourteen at most: a
 * machine heard before the first of them is counted on it. A machine never heard is counted
 * apart.
 */
function heardOf(away: readonly Thing[], now: number): Heard {
  const times = away
    .map((each) => Date.parse(each.ties.heardAt ?? ""))
    .filter((time) => !Number.isNaN(time));
  const today = dayOf(now);
  const oldest = times.length === 0 ? undefined : Math.min(...times);
  // Rounded, since the days between two midnights are an hour short or long of whole ones
  // across a day of 23 or 25 hours.
  const span = oldest === undefined ? 0 : Math.round((today - dayOf(oldest)) / DAY);
  const drawn = Math.min(DAYS_DRAWN, Math.max(0, span) + 1);
  const starts = Array.from({ length: drawn }, (_, at) => daysBack(today, drawn - 1 - at));
  const days = starts.map(() => 0);
  for (const time of times) {
    const at = starts.findLastIndex((start) => time >= start);
    days[Math.max(0, at)] = (days[Math.max(0, at)] ?? 0) + 1;
  }
  return {
    days: times.length === 0 ? [] : days,
    from: starts[0] ?? today,
    earlier: span + 1 > DAYS_DRAWN,
    oldest,
    never: away.length - times.length,
  };
}

export type { Asked, Heard, Reading, Readings, Shared, Tail, Tone };
export {
  asksOf,
  cellsOn,
  dayOf,
  daysBack,
  goldOf,
  heardOf,
  nearestOf,
  RANK,
  readingsOf,
  sharedOf,
  THREE,
  tailOf,
  toneOf,
  worse,
};

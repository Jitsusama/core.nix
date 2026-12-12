// Which row of the outline each machine falls in, and what each row says before it's opened. A
// machine at hand is a row of its own, eight of them at most and the rest folded into one; the
// cloud's machines, the ones lent or paid for, are three rows between them: at work (holding
// cells), idle (ready, holding none) and out of reach. Those stopped on purpose are one quiet
// line, and the parts across the machines the last row. A row with nothing in it isn't listed.
// Nothing here touches the page, so each case is tried in Node (tests/outline.test.ts).

import { type Health, isHere, type System, type Thing, type ThingLook, thingsOf } from "./model.ts";
import { lost } from "./ties.ts";

/** How a thing stands, as the page draws it: well, worth a look, in trouble or not read. */
type Tone = "well" | "look" | "trouble" | "unread";

/** The rows that stand for many machines, and the two that stand for none, as each is named. */
const MORE = "more";
const WORK = "work";
const IDLE = "idle";
const AWAY = "away";
const STOPPED = "stopped";
const ACROSS = "across";

/** The most idle machines named, the rest counted, and the most stopped ones said by name. */
const IDLE_NAMED = 9;
const STOPPED_NAMED = 9;

/** The most machines at hand drawn whole, the rest folded into one row, so thousands stay short. */
const HAND_WHOLE = 8;

/** A day's milliseconds, and the most days out of reach drawn a bar each. */
const DAY = 86_400_000;
const DAYS_DRAWN = 14;

/** How busy a processor is before its machine's square is drawn bright. */
const BUSY = 0.1;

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

/** Where a machine falls in the outline. */
type InRow = "hand" | typeof WORK | typeof IDLE | typeof AWAY | typeof STOPPED;

/**
 * The row `thing` falls in, read on the machine `here` names. One stopped on purpose is named
 * with the others stopped, whatever it is. The machine the page is read on is at hand, and so
 * is any its node's entry doesn't say is lent: the daemon reads that by the three signs the
 * launcher and cadence read, so the three say one thing of a machine, and one from a daemon
 * that tells no such word yet is at hand until it does. The cloud's fall by whether the node
 * reaches them and whether they hold cells; one whose cells weren't read is with the idle, said
 * not read there.
 */
function placeOf(thing: Thing, here: string): InRow {
  if (thing.ties.stopped) {
    return STOPPED;
  }
  if (thing.ties.figures.lent !== true || isHere(thing, here)) {
    return "hand";
  }
  if (lost(thing.ties)) {
    return AWAY;
  }
  return (cellsOn(thing) ?? 0) > 0 ? WORK : IDLE;
}

/** The machines as the outline lists them, each in one row and in the order it's drawn there. */
interface Listed {
  /** The machines at hand drawn whole, eight at most, the one the page is read on first. */
  readonly hand: readonly Thing[];
  /** The machines at hand past those, folded into one row, in the order they were told. */
  readonly more: readonly Thing[];
  /** The cloud's machines holding cells: what is worth a look first, then the most cells. */
  readonly work: readonly Thing[];
  /** The cloud's machines ready and holding none, what is worth a look first. */
  readonly idle: readonly Thing[];
  /** The cloud's machines the node can't reach: those still holding cells first, the most first. */
  readonly away: readonly Thing[];
  /** Every machine stopped on purpose, at hand or the cloud's. */
  readonly stopped: readonly Thing[];
}

/** The machines of `system`, each in the row it falls in. */
function listedOf(system: System): Listed {
  const machines = thingsOf(
    system.parts.find((part) => part.part === "machines"),
    "machine",
  );
  const here = system.machine;
  const of = (place: InRow): Thing[] => machines.filter((each) => placeOf(each, here) === place);
  const byCells = (one: Thing, other: Thing): number =>
    (cellsOn(other) ?? 0) - (cellsOn(one) ?? 0) || one.name.localeCompare(other.name);
  const byTone = (one: Thing, other: Thing): number =>
    RANK.indexOf(toneOf(one.health)) - RANK.indexOf(toneOf(other.health));
  const hereFirst = (one: Thing, other: Thing): number =>
    Number(isHere(other, here)) - Number(isHere(one, here));
  const hand = of("hand").sort(hereFirst);
  // Past eight at hand, those drawn whole are this machine and then those in reach, since the
  // daemon tells the worst first and a fleet gone quiet would take every row.
  const whole = new Set(
    [...hand]
      .sort(
        (one, other) => hereFirst(one, other) || Number(lost(one.ties)) - Number(lost(other.ties)),
      )
      .slice(0, HAND_WHOLE),
  );
  return {
    hand: hand.filter((each) => whole.has(each)),
    more: hand.filter((each) => !whole.has(each)),
    work: of(WORK).sort((one, other) => byTone(one, other) || byCells(one, other)),
    idle: of(IDLE).sort((one, other) => byTone(one, other) || byCells(one, other)),
    away: of(AWAY).sort(byCells),
    stopped: of(STOPPED),
  };
}

/** The rows the outline draws at its first level, in order: one with nothing in it is left out. */
function rowsOf(listed: Listed): readonly string[] {
  const groups: readonly (readonly [string, readonly Thing[]])[] = [
    [MORE, listed.more],
    [WORK, listed.work],
    [IDLE, listed.idle],
    [AWAY, listed.away],
    [STOPPED, listed.stopped],
  ];
  return [
    ...listed.hand.map((each) => each.key),
    ...groups.filter(([, machines]) => machines.length > 0).map(([id]) => id),
    ACROSS,
  ];
}

/**
 * Whether `thing` asks something of Joel: a look of its own, or cells left on it out of reach.
 * What the tab counts, so a row says each one that does.
 */
function asking(thing: Thing): boolean {
  return asksOf(thing).length > 0 || (lost(thing.ties) && (cellsOn(thing) ?? 0) > 0);
}

/**
 * The idle machines named once their row is open: nine, any in `kept`, which are open, and any
 * that asks, so none worth a look is only counted.
 */
function idleNamed(idle: readonly Thing[], kept: ReadonlySet<string>): readonly Thing[] {
  return idle.filter((each, at) => at < IDLE_NAMED || kept.has(each.key) || asking(each));
}

/**
 * The machines out of reach that are named, the rest only counted: those that still hold cells
 * and those that carry a look of their own, a disk nearly full when they went quiet.
 */
function namedAway(away: readonly Thing[]): readonly Thing[] {
  return away.filter(asking);
}

/** How one machine's square is drawn in its row's heap. */
type Square = "trouble" | "look" | "busy" | "lit" | "dim" | "hollow";

/**
 * The square of `thing` in its row's heap. Out of reach it is hollow, gold when it still holds
 * cells, and in the tone of any look of its own it still carries. In reach it is its trouble or
 * its look before anything, then dim when it holds no cells, bright when its processor is busy
 * and lit otherwise.
 */
function squareOf(thing: Thing): Square {
  const away = lost(thing.ties);
  const tone = away
    ? asksOf(thing).reduce<Tone>((worst, each) => worse(worst, each.tone), "well")
    : toneOf(thing.health);
  if (tone === "trouble" || tone === "look") {
    return tone;
  }
  const held = (cellsOn(thing) ?? 0) > 0;
  if (away) {
    return held ? "look" : "hollow";
  }
  if (!held) {
    return "dim";
  }
  return (thing.ties.figures.cpuBusy ?? 0) > BUSY ? "busy" : "lit";
}

/** The squares of the machines of one row, by name, so each keeps its place between readings. */
function squaresOf(machines: readonly Thing[]): readonly Square[] {
  return [...machines].sort((one, other) => one.key.localeCompare(other.key)).map(squareOf);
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

export type { Asked, Heard, Listed, InRow, Reading, Readings, Shared, Square, Tail, Tone };
export {
  ACROSS,
  AWAY,
  asking,
  asksOf,
  cellsOn,
  dayOf,
  daysBack,
  goldOf,
  HAND_WHOLE,
  heardOf,
  IDLE,
  idleNamed,
  listedOf,
  MORE,
  namedAway,
  placeOf,
  readingsOf,
  rowsOf,
  STOPPED,
  STOPPED_NAMED,
  sharedOf,
  squaresOf,
  tailOf,
  toneOf,
  WORK,
  worse,
};

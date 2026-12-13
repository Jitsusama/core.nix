// Which row of the outline each machine falls in, and what each row says before it's opened. A
// machine at hand is a row of its own, eight of them at most and the rest folded into one; the
// cloud's machines, the ones lent or paid for, are three rows between them: at work (holding
// cells), idle (ready, holding none) and out of reach. Those stopped on purpose are one quiet
// line, and the parts across the machines the last row. A row with nothing in it isn't listed.
// Rows stand by name, at hand and inside each part of the cloud, so a reading that tells the
// machines in another order, or another machine's cells or trouble, moves none; and a row the
// reader has open or is on stays in the row that listed it through a reading, whatever the
// reading makes of it, but one stopped on purpose, which is named with those stopped.
// What is read of one machine is readings.ts's. Nothing here touches the page, so each case is
// tried in Node (tests/outline.test.ts).

import { isHere, type System, type Thing, thingsOf } from "./model.ts";
import { asksOf, cellsOn, type Tone, toneOf, worse } from "./readings.ts";
import { lost } from "./ties.ts";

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

/** How busy a processor is before its machine's square is drawn bright. */
const BUSY = 0.1;

/** Where a machine falls in the outline. */
type InRow = "hand" | typeof WORK | typeof IDLE | typeof AWAY | typeof STOPPED;

/**
 * The row `thing` falls in, read on the machine `here` names. One stopped on purpose is named
 * with the others stopped, whatever it is. The machine the page is read on is at hand, and so
 * is any its node's entry doesn't say is lent: the daemon reads that by the three signs the
 * launcher and cadence read, so the three say one thing of a machine, and one whose entry
 * can't say is at hand, folded and said not told from the cloud's. The cloud's fall by
 * whether the node reaches them and whether they hold cells; one whose cells weren't read is
 * with the idle, said not read there.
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

/**
 * Whether `thing` isn't told from the cloud's, read on the machine `here` names: its node's
 * entry couldn't say whether it is lent, so it is at hand only for want of the word.
 */
function untold(thing: Thing, here: string): boolean {
  return thing.ties.figures.lent === undefined && !isHere(thing, here);
}

/** The machines as the outline lists them, each in one row and in the order it's drawn there. */
interface Listed {
  /**
   * The machines at hand drawn whole, the one the page is read on first and the rest by name:
   * eight at most of those told to be Joel's own, and any the reader holds.
   */
  readonly hand: readonly Thing[];
  /**
   * The machines at hand folded into one row, by name: those past the eight, and every one
   * not told from the cloud's, which never stands whole as one of his own.
   */
  readonly more: readonly Thing[];
  /** The cloud's machines holding cells, by name. */
  readonly work: readonly Thing[];
  /** The cloud's machines ready and holding none, by name. */
  readonly idle: readonly Thing[];
  /** The cloud's machines the node can't reach, by name. */
  readonly away: readonly Thing[];
  /** Every machine stopped on purpose, at hand or the cloud's. */
  readonly stopped: readonly Thing[];
  /** The machines listed where the reader holds them, by key, whatever a reading made of them. */
  readonly held: ReadonlySet<string>;
  /** Those of them a reading would list in another row, which the row keeping them isn't about. */
  readonly strays: ReadonlySet<string>;
}

/** A row a machine the reader holds may be kept in: at hand whole, or one of the rows for many. */
type Kept = "hand" | typeof MORE | typeof WORK | typeof IDLE | typeof AWAY;

/**
 * The machines the reader holds through a reading, each by its key with the row that listed
 * it, where it stays whatever the reading would make of it.
 */
type Stays = ReadonlyMap<string, Kept>;

/**
 * The machines a reading leaves where they are: each of `rows`, the rows the reader has open
 * and the one the cursor is on, in the row `before` listed it in. So no reading folds away
 * the row they are reading, lifts one out of the fold they opened, or takes a machine out of
 * the part of the cloud they are reading it in.
 */
function staysOf(before: Listed | undefined, rows: readonly (string | null)[]): Stays {
  const kept = new Map<string, Kept>();
  if (before !== undefined) {
    const { hand, more, work, idle, away } = before;
    for (const [row, machines] of [
      ["hand", hand],
      [MORE, more],
      [WORK, work],
      [IDLE, idle],
      [AWAY, away],
    ] as const) {
      for (const { key } of machines.filter((each) => rows.includes(each.key))) {
        kept.set(key, row);
      }
    }
  }
  return kept;
}

/**
 * The machines of `system`, each in the row it falls in, by name, those `stays` names kept
 * in the row they were in. One stopped on purpose is never kept: it is named with those
 * stopped, since no row for many can say of one of its machines that it was stopped.
 */
function listedOf(system: System, stays: Stays = new Map()): Listed {
  const machines = thingsOf(
    system.parts.find((part) => part.part === "machines"),
    "machine",
  );
  const here = system.machine;
  const keptIn = (each: Thing): Kept | undefined =>
    placeOf(each, here) === STOPPED ? undefined : stays.get(each.key);
  // By name, never as told or by what a machine holds: the daemon tells the worst first, so a
  // machine whose health turned, or whose cells came or went, would move every row under it.
  const hereFirst = (one: Thing, other: Thing): number =>
    Number(isHere(other, here)) - Number(isHere(one, here));
  const named = [...machines].sort(
    (one, other) =>
      hereFirst(one, other) ||
      one.name.localeCompare(other.name) ||
      one.key.localeCompare(other.key),
  );
  const of = (row: InRow): Thing[] =>
    named.filter((each) => {
      const kept = keptIn(each);
      return (kept === MORE ? "hand" : (kept ?? placeOf(each, here))) === row;
    });
  const hand = of("hand");
  // Past eight, those drawn whole are this machine and then those in reach, since a fleet gone
  // quiet would take every row.
  const first = new Set(
    hand
      .filter((each) => !untold(each, here))
      .sort((one, other) => Number(lost(one.ties)) - Number(lost(other.ties)))
      .slice(0, HAND_WHOLE),
  );
  const whole = (each: Thing): boolean =>
    keptIn(each) === "hand" || (first.has(each) && keptIn(each) !== MORE);
  const kept = machines.filter((each) => keptIn(each) !== undefined);
  const strayed = (each: Thing): boolean =>
    (keptIn(each) === MORE ? "hand" : keptIn(each)) !== placeOf(each, here);
  return {
    hand: hand.filter(whole),
    more: hand.filter((each) => !whole(each)),
    work: of(WORK),
    idle: of(IDLE),
    away: of(AWAY),
    stopped: of(STOPPED),
    held: new Set(kept.map((each) => each.key)),
    strays: new Set(kept.filter(strayed).map((each) => each.key)),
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
 * The machines of a row of those out of reach that are named, the rest only counted: those
 * that still hold cells, those that carry a look of their own, a disk nearly full when they
 * went quiet, and any in `kept`, which the reader holds, one back in reach among them.
 */
function namedAway(away: readonly Thing[], kept: ReadonlySet<string> = new Set()): Thing[] {
  return away.filter((each) => asking(each) || kept.has(each.key) || !lost(each.ties));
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

export type { InRow, Kept, Listed, Square, Stays };
export {
  ACROSS,
  AWAY,
  asking,
  HAND_WHOLE,
  IDLE,
  idleNamed,
  listedOf,
  MORE,
  namedAway,
  placeOf,
  rowsOf,
  STOPPED,
  STOPPED_NAMED,
  squaresOf,
  staysOf,
  untold,
  WORK,
};

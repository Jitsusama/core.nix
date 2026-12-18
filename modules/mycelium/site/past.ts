// A reading as it stood at an earlier moment of the day, made of the
// reading now and the day's talk as the node tells it (talked.ts), so the
// map is drawn of it as of any reading. Only what the node's record says
// of then is said of then:
//
// - A cell is there from when its record says it began. One that has
//   ended since has no record now: it stands from its first talk of the
//   day to its last, named by its address, the one word left of it.
// - How a cell stood then, what it asked and what its turn did, the node
//   keeps of no moment but this one, so none is said: a cell that said
//   something to another in the ten minutes shown is drawn at work, every
//   other as waiting, and none needs him or is stuck, since nothing of
//   then is his to act on.
// - The ties, the questions waiting and the strains are the span's own;
//   the caps are the landings by then, and a bud is a cell made in the
//   ten minutes before.
//
// A receptor's feedings, his looks and his talks are of now alone, and a
// past reading says none. It says it is of then, so a cell opened in it
// offers no act, which would act on the cell as it stands now.

import { type Fields, text } from "../../local-sites/kit/records.ts";
import type { Landing } from "./landed.ts";
import type { Now } from "./model.ts";
import { type Lived, livedOf, type Span, spokeAt, tiesAt, waitsAt } from "./talked.ts";

/** What a cell's record says of how it stands now, which a past reading says none of. */
const OF_NOW = [
  "asks",
  "asked",
  "want",
  "raised",
  "choices",
  "other",
  "doing",
  "paused",
  "parked",
  "unreachable_since",
  "usage",
] as const;

/** A name the node gives a session: letters and digits alone, as an address is. */
const ADDRESS = /^[A-Z0-9]{4,12}$/u;

/** What the day told beside the reading now: its talk, and the work landed by a moment. */
interface Day {
  readonly spans: readonly Span[];
  /** The work each cell had landed on the day of `at` by then; none where the node tells none. */
  readonly landed: (at: string) => readonly Landing[] | null;
}

/**
 * The record of a cell that has ended since, of which the day's talk keeps its address
 * alone: that is its title too, so it is named by it and not by where it runs, which
 * would name every one of them alike.
 */
const endedCell = (name: string): Fields => ({ kind: "cell", type: "session", name, title: name });

/** `record` as it is drawn of then: nothing of how it stands now, at work only where it `spoke`. */
function asThen(record: Fields, spoke: boolean): Fields {
  const kept = Object.fromEntries(
    Object.entries(record).filter(([field]) => !(OF_NOW as readonly string[]).includes(field)),
  );
  return record["type"] === "receptor"
    ? { ...kept, state: "listening" }
    : { ...kept, standing: spoke ? "moving" : "quiet" };
}

/**
 * The cells of `now` that were there at `at`, and each that has ended since
 * and talked across it, as their records read of then. A cell whose record
 * says it began later was there all the same where it had talked by then:
 * a session begun again says when it last began.
 */
function cellsAt(now: Pick<Now, "cells">, spans: readonly Span[], at: number): Fields[] {
  const lived = livedOf(spans);
  const spoke = spokeAt(spans, at);
  const living = new Set<string>();
  const cells: Fields[] = [];
  for (const record of now.cells) {
    const name = text(record, "name");
    if (name === undefined) {
      continue;
    }
    living.add(name);
    const began = Date.parse(text(record, "since") ?? "");
    const talked = lived.get(name);
    if (Number.isNaN(began) || began <= at || (talked !== undefined && talked.from < at)) {
      cells.push(asThen(record, spoke.has(name)));
    }
  }
  for (const [name, { from, to }] of lived) {
    if (!living.has(name) && ADDRESS.test(name) && from < at && at <= to) {
      cells.push(asThen(endedCell(name), spoke.has(name)));
    }
  }
  return cells;
}

/** The reading `now` as it stood at `at` (milliseconds since the epoch), by what `day` told. */
function pastOf(now: Now, day: Day, at: number): Now {
  const iso = new Date(at).toISOString();
  const cells = cellsAt(now, day.spans, at);
  const there = new Set(cells.map((cell) => text(cell, "name")));
  return {
    ...now,
    at: iso,
    cells,
    ties: tiesAt(day.spans, at),
    fed: [],
    made: now.made.filter((made) => there.has(made.cell)),
    looks: [],
    talks: [],
    waits: waitsAt(day.spans, at),
    landed: day.landed(iso),
    past: true,
  };
}

/**
 * When each cell that has ended since `now` stood in the day `spans` tell: from its first
 * talk to its last, as `cellsAt` draws it. Two of them that never stood at one moment are
 * never drawn together, so the page may lend both the same ground (lent.ts).
 */
function endedOf(now: Pick<Now, "cells">, spans: readonly Span[]): Map<string, Lived> {
  const living = new Set(now.cells.map((cell) => text(cell, "name")));
  return new Map([...livedOf(spans)].filter(([name]) => !living.has(name) && ADDRESS.test(name)));
}

/**
 * Every cell the day's playing may draw, in one reading: each cell of `now`
 * and each that has ended since and talked in the day told, with the ties
 * of the whole day. It is drawn at no moment: the page settles a place for
 * each of its marks once, so none moves as the day is played.
 */
function wholeDayOf(now: Now, day: Day): Now {
  const ended = [...endedOf(now, day.spans).keys()].map(endedCell);
  return {
    ...now,
    cells: [...now.cells, ...ended],
    ties: tiesAt(day.spans, Date.parse(now.at)),
    fed: [],
  };
}

export type { Day };
export { cellsAt, endedOf, pastOf, wholeDayOf };

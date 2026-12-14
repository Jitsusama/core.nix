// What the cases of where names stand (said.test.ts, hairs.test.ts and
// fleet-names.test.ts) share: a desk's and a phone's window, a name to
// place, open ground to place it in, a web's dense middle as lines, and the
// plain geometry a hair is judged by from outside, apart from the page's
// own (hairs.ts), so a fault there is not also a fault here.

import type { Box, Frame } from "../layout.ts";
import type { Run } from "../lines.ts";
import type { Among } from "../said.ts";
import type { Naming } from "../spots.ts";

/** A hair as a name carries one: its two ends. */
type Hair = readonly [readonly [number, number], readonly [number, number]];

/** The longest a hair may run, in px, as hairs.ts names it. */
const HAIR_MOST = 120;
/** How near a name may come to a name, or to the hair of one, across and down, in px: a line's room. */
const NAME_ROOM = [19, 19] as const;
/** How near two hairs may come, in px. */
const HAIR_ROOM = 4;

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 520, bottom: 165 },
};
const PHONE: Frame = { ...DESK, width: 390, height: 844, phone: true };

/** A quiet name 100 px wide for a mark of radius 5 at `at`. */
const naming = (id: string, at: readonly [number, number], more: Partial<Naming> = {}): Naming => ({
  id,
  width: 100,
  at,
  r: 5,
  ringed: false,
  here: false,
  sub: 0,
  ...more,
});

/** Open ground at a desk: nothing to keep clear of but what `more` says. */
const among = (more: Partial<Among> = {}): Among => ({
  frame: DESK,
  marks: [],
  lines: [],
  room: null,
  ...more,
});

/** Heavy lines down the window, 40 px apart from 500 to 900 across: a web's dense middle. */
const middle: Run[] = Array.from(
  { length: 11 },
  (_, at): Run => [500 + at * 40, 200, 500 + at * 40, 800],
);

/** Whether `box` lies clear of every one of `lines`, each of which runs straight down. */
const clearOf = (box: { x0: number; x1: number }, lines: readonly Run[]): boolean =>
  lines.every(([x]) => box.x1 < x - 2 || box.x0 > x + 2);

/** How long `hair` runs, in px. */
const longOf = ([[x0, y0], [x1, y1]]: Hair): number => Math.hypot(x1 - x0, y1 - y0);

/** Whether the run `[x0, y0, x1, y1]` passes through `box`, or within `across` and `down` of it. */
function crosses([x0, y0, x1, y1]: Run, box: Box, across = 0, down = 0): boolean {
  let [from, to] = [0, 1];
  for (const [start, by, least, most] of [
    [x0, x1 - x0, box.x0 - across, box.x1 + across],
    [y0, y1 - y0, box.y0 - down, box.y1 + down],
  ] as const) {
    if (by === 0) {
      if (start < least || start > most) {
        return false;
      }
    } else {
      const [one, other] = [(least - start) / by, (most - start) / by];
      from = Math.max(from, Math.min(one, other));
      to = Math.min(to, Math.max(one, other));
    }
  }
  return from <= to;
}

/** Whether `hair` runs through `box`, or within the room a name keeps from a name. */
const pierces = ([[x0, y0], [x1, y1]]: Hair, box: Box): boolean =>
  crosses([x0, y0, x1, y1], box, ...NAME_ROOM);

/** How far the point (`px`, `py`) is from `hair` at its nearest. */
function farFrom([px, py]: readonly [number, number], [[x0, y0], [x1, y1]]: Hair): number {
  const [dx, dy] = [x1 - x0, y1 - y0];
  const long = dx * dx + dy * dy;
  const along = long === 0 ? 0 : Math.max(0, Math.min(1, ((px - x0) * dx + (py - y0) * dy) / long));
  return Math.hypot(px - x0 - along * dx, py - y0 - along * dy);
}

/** How near two hairs come, in px: nothing where they cross. */
function between(one: Hair, other: Hair): number {
  const side = (hair: Hair, [px, py]: readonly [number, number]): number =>
    Math.sign(
      (hair[1][0] - hair[0][0]) * (py - hair[0][1]) - (hair[1][1] - hair[0][1]) * (px - hair[0][0]),
    );
  const cut =
    side(one, other[0]) !== side(one, other[1]) && side(other, one[0]) !== side(other, one[1]);
  return cut
    ? 0
    : Math.min(
        farFrom(one[0], other),
        farFrom(one[1], other),
        farFrom(other[0], one),
        farFrom(other[1], one),
      );
}

/** A name as it stands: whose, the box its words take, and its hair where it has one. */
interface Stood {
  readonly id: string;
  readonly box: Box;
  readonly lead?: Hair;
}

/**
 * Each way the names `stood` break what a hair is held to: one past the
 * longest a hair runs, one through another name's box, a name's box over
 * another's hair, which is the same fault seen from the other side, and
 * two that cross or touch.
 */
function hairFaults(stood: readonly Stood[]): string[] {
  const faults: string[] = [];
  for (const [at, one] of stood.entries()) {
    if (one.lead !== undefined && longOf(one.lead) > HAIR_MOST) {
      faults.push(`the hair to ${one.id} runs ${Math.round(longOf(one.lead))} px`);
    }
    for (const other of stood.slice(at + 1)) {
      for (const [led, under] of [
        [one, other],
        [other, one],
      ] as const) {
        if (led.lead !== undefined && pierces(led.lead, under.box)) {
          faults.push(`the hair to ${led.id} runs through the name of ${under.id}`);
        }
      }
      if (
        one.lead !== undefined &&
        other.lead !== undefined &&
        between(one.lead, other.lead) < HAIR_ROOM
      ) {
        faults.push(`the hairs to ${one.id} and ${other.id} cross or touch`);
      }
    }
  }
  return faults;
}

export type { Hair, Stood };
export {
  among,
  between,
  clearOf,
  crosses,
  DESK,
  farFrom,
  HAIR_MOST,
  hairFaults,
  longOf,
  middle,
  naming,
  PHONE,
  pierces,
};

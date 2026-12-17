// Whether a place is clear for a name: what a name keeps off, and by how
// much. A name's box lies on the ground, over no mark and no line plain to
// see, a line's room from every other name, and neither starts nor ends by
// a mark that is not its own. Judged from the box and what is drawn alone,
// apart from which names are said and where each is tried, which said.ts
// decides.

import { roundsNear, runsNear } from "./grid.ts";
import { type Hair, type Led, tangled } from "./hairs.ts";
import type { Box, Frame } from "./layout.ts";
import { groundOf, keepOf } from "./layout.ts";
import { type Point, type Run, steadied, stretchIn } from "./lines.ts";
import { type Naming, SPRIG, type Spot } from "./spots.ts";

/** How near a line or a mark may come to a name's box, in px. */
const LINE_ROOM = 2;
const MARK_ROOM = 2;
/**
 * How near a name may come to a name, or to the hair of one, across and
 * down, in px: a line's room, as tall as a name stands, so two never read
 * as the two lines of one name stacked under a mark, nor as one line where
 * they stand in a row.
 */
const NAME_ROOM = 19;
/**
 * How far a name's first letters keep from every mark but its own, in px:
 * a name is read as the mark's that stands where it starts, so no other
 * mark stands within this of its start, as far along it as this again.
 * It is past where a name at rest first stands off its own mark.
 */
const START_ROOM = 16;
/**
 * How far a name's last letters keep from every mark but its own, across,
 * in px: as far as a mark's own name ever stands from it, a ring's room
 * and the furthest of its spots, so a name that ends beside a mark is that
 * mark's and no other's.
 */
const END_ROOM = 24;
/**
 * How far above the ground's foot the map starts to thin out under the foot's line
 * (site.css), in px: a name stands above it, where its letters are whole.
 */
const THINS = 22;
/** How many heavy lines a mark under a name counts as, where a name must lie over something. */
const MARK_WEIGHS = 5;

/** A name placed: where its words start, on their baseline, and the box they take. */
interface Named {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  readonly box: Box;
  /** Which of its spots it took, so it can keep it. */
  readonly spot: number;
  /** The hair from its mark's ring to it, where it stands off its mark. */
  readonly lead?: Hair;
  /** Which cut of its words it stands as, where a shorter one than its first was taken. */
  readonly cut?: number;
}

/** A mark as a name must keep clear of it: where it is on screen, and its radius there. */
interface Obstacle {
  readonly at: Point;
  readonly r: number;
}

/** What names are placed among. */
interface Among {
  readonly frame: Frame;
  readonly marks: readonly Obstacle[];
  /** Marks so faint a name may lie over them, as the cursor's own may; a hair still passes none. */
  readonly faint?: readonly Obstacle[];
  /** The heavy lines and the makings, which a name keeps off. */
  readonly lines: readonly Run[];
  /** The cursor's lit ties, which its own name keeps off too where it stands by its mark. */
  readonly lit?: readonly Run[];
  /**
   * The corners of the window the head keeps, from its top left, where they are other than
   * the ground the web was laid out clear of: closer, only what the head's ink takes.
   */
  readonly head?: readonly Box[];
  /** Where an opened cell's outline hangs, which no name may lie under. */
  readonly room: Box | null;
}

/** Whether two boxes lie over each other, or nearer than a name keeps from a name. */
function crowds(one: Box, other: Box): boolean {
  const across = Math.min(one.x1, other.x1) - Math.max(one.x0, other.x0);
  const down = Math.min(one.y1, other.y1) - Math.max(one.y0, other.y0);
  return across > -NAME_ROOM && down > -NAME_ROOM;
}

/**
 * Whether two names meet: their boxes crowd, the hair of either runs
 * through the other's box, or their hairs cross (hairs.ts's tangled).
 */
function meets(one: Led, other: Led): boolean {
  return crowds(one.box, other.box) || tangled(one, other, NAME_ROOM, NAME_ROOM);
}

/** Whether `run` passes through `box`, or within a line's room of it. */
function through(run: Run, { x0, y0, x1, y1 }: Box): boolean {
  const reach: Run = [x0 - LINE_ROOM, y0 - LINE_ROOM, x1 + LINE_ROOM, y1 + LINE_ROOM];
  return stretchIn(run, reach) !== undefined;
}

/** Whether `mark` lies under `box`, or within a mark's room of it. */
function under({ at: [x, y], r }: Obstacle, box: Box): boolean {
  const reach = r + MARK_ROOM;
  return x + reach > box.x0 && x - reach < box.x1 && y + reach > box.y0 && y - reach < box.y1;
}

/**
 * Whether `mark` stands by the start of `box`: within a start's room of
 * its first `span` px, the sprig before the keys' own name and its first
 * letters.
 */
function leads({ at: [x, y], r }: Obstacle, box: Box, span: number): boolean {
  const reach = r + START_ROOM;
  return x + reach > box.x0 && x - r < box.x0 + span && y + reach > box.y0 && y - reach < box.y1;
}

/**
 * Whether `mark` stands by the end of `box`: within an end's room past
 * its last letters, or over the last of them, on the name's own line.
 */
function trails({ at: [x, y], r }: Obstacle, box: Box): boolean {
  const reach = r + START_ROOM;
  return (
    x - r - END_ROOM < box.x1 &&
    x + r > box.x1 - START_ROOM &&
    y + reach > box.y0 &&
    y - reach < box.y1
  );
}

/** The ground a name is judged against, read once for all its spots. */
interface Judged {
  readonly among: Among;
  readonly ground: Box;
  /**
   * The ground a name or a hair may not enter: the corners the head keeps, and an opened
   * cell's outline. No name's box lies on one and no hair runs through one.
   */
  readonly shut: readonly Box[];
  /** Every mark a hair passes clear of, the faint ones too. */
  readonly passed: readonly Obstacle[];
}

/** Each `among` as judged, kept so a drawing that asks again is given the same lists. */
const judgings = new WeakMap<Among, Judged>();

/**
 * `among` as a name is judged against it: the same each time it is asked
 * of the same `among`, so the grids laid over its lists (grid.ts) are laid
 * once for a drawing however many names it places.
 */
function judgedOf(among: Among): Judged {
  const kept = judgings.get(among);
  if (kept !== undefined) {
    return kept;
  }
  const head = among.head ?? [keepOf(among.frame)];
  const shut = among.room === null ? head : [...head, among.room];
  const passed = among.faint === undefined ? among.marks : [...among.marks, ...among.faint];
  // The same heavy lines as the drawing before are the same list, so what is laid over them stands.
  const steady = { ...among, lines: steadied(among.lines) };
  const judged = { among: steady, ground: groundOf(among.frame), shut, passed };
  judgings.set(among, judged);
  return judged;
}

/** How far past a box a mark that may start or end it reaches: a start's room, an end's. */
const READ_ROOM = START_ROOM + SPRIG + END_ROOM;

/**
 * Whether `box` is off the ground: outside it, on ground that is shut, or,
 * for a name's box, down where the map `thins` out.
 */
function off(box: Box, { ground, shut }: Judged, thins = THINS): boolean {
  const outside =
    box.x0 < ground.x0 - 4 ||
    box.x1 > ground.x1 + 4 ||
    box.y0 < ground.y0 - 6 ||
    box.y1 > ground.y1 - thins;
  return (
    outside ||
    shut.some(({ x0, y0, x1, y1 }) => box.x1 > x0 && box.x0 < x1 && box.y1 > y0 && box.y0 < y1)
  );
}

/**
 * Whether `box`, where `naming` would stand, starts or ends by a mark
 * that is not its own: a name is read as the mark's it starts beside, and
 * as the mark's it ends at, where a mark's own name stands left of it.
 * The keys' own may start by a faint mark, as it may lie over one, and
 * end by any: it wears its sprig where it starts, and open ground is where
 * a long name finds room.
 */
function misread(
  box: Box,
  { among }: Judged,
  { at: [gx, gy], here }: Naming,
  ends = true,
): boolean {
  const span = START_ROOM + (here ? SPRIG : 0);
  return roundsNear(among.marks)(
    box,
    READ_ROOM,
    (mark) =>
      (mark.at[0] !== gx || mark.at[1] !== gy) &&
      (leads(mark, box, span) || (ends && !here && trails(mark, box))),
  );
}

/**
 * Whether `box`, where `naming` would stand, is on the ground and over
 * none of the web, no mark and no heavy line, and is read as no mark's
 * but its own (`misread`).
 */
function open(box: Box, judged: Judged, naming: Naming): boolean {
  const { marks, lines } = judged.among;
  return !(
    off(box, judged) ||
    roundsNear(marks)(box, MARK_ROOM, (mark) => under(mark, box)) ||
    misread(box, judged, naming) ||
    runsNear(lines)(box, LINE_ROOM, (run) => through(run, box))
  );
}

/**
 * Whether `box`, where `naming` would stand, is on the ground, over no
 * mark and read as no mark's but its own, whatever lines run under it.
 * `loosely`, it may end by a mark not its own: the last place of a name
 * that must be said, which starts by none.
 */
function bare(box: Box, judged: Judged, naming: Naming, loosely = false): boolean {
  const covers = roundsNear(judged.among.marks)(box, MARK_ROOM, (mark) => under(mark, box));
  return !(off(box, judged) || covers || misread(box, judged, naming, !loosely));
}

/**
 * How much of the web lies under `box`, each heavy line and each mark as
 * several, counted no further than `most`: past it the box is no better.
 */
function lying(box: Box, { marks, lines }: Among, most: number): number {
  let web = 0;
  const past = roundsNear(marks)(box, MARK_ROOM, (mark) => {
    web += under(mark, box) ? MARK_WEIGHS : 0;
    return web > most;
  });
  if (!past) {
    runsNear(lines)(box, LINE_ROOM, (run) => {
      web += through(run, box) ? 1 : 0;
      return web > most;
    });
  }
  return web;
}

/** `spot` of `naming`'s as a name placed there. */
function namedAt(naming: Naming, spot: number, { x, y, box, lead }: Spot): Named {
  return lead === undefined
    ? { id: naming.id, x, y, box, spot }
    : { id: naming.id, x, y, box, spot, lead };
}

/** What a place is asked before a name takes it: of its box, which is cheap, then of it whole. */
interface Asks {
  readonly wanted: (box: Box) => boolean;
  readonly takes: (found: Named) => boolean;
}

/** What a name asks of a place among the names `placed`: that it meets none of them. */
function apartFrom(placed: readonly Named[]): Asks {
  return {
    wanted: (box) => !placed.some((other) => crowds(box, other.box)),
    takes: (found) => !placed.some((other) => tangled(found, other, NAME_ROOM, NAME_ROOM)),
  };
}

export type { Among, Asks, Judged, Named, Obstacle };
export {
  apartFrom,
  bare,
  crowds,
  judgedOf,
  LINE_ROOM,
  lying,
  meets,
  NAME_ROOM,
  namedAt,
  off,
  open,
  through,
};

// A hair: the thin leader from a mark to its name, where the name stands off
// the mark for want of clear ground beside it. A hair is short, so the eye
// goes from a name to its mark without tracing a line across the web, and
// it crosses nothing that is said: it runs through no other name, meets no
// other hair and passes over no mark but its own, which it would seem to
// tie its own to. It does cross the web's lines, as anything leaving a mark
// in the web's middle must; being short is what keeps those few. What a
// hair may cross, apart from which names stand where, which said.ts decides.

import { roundsNear } from "./grid.ts";
import type { Box } from "./layout.ts";
import { type Point, stretchIn } from "./lines.ts";

/** A hair: from just past its mark's ring to just short of its name. */
type Hair = readonly [Point, Point];

/**
 * How far off its mark a name may stand, in px, from the mark's middle to
 * the nearest point of the name's box; the hair between them starts past
 * the mark's ring and ends short of the box, so it is shorter still. It is
 * about what the eye follows home at a glance: a fleet's marks stand 50 to
 * 70 px apart, so a name this far off is at most two marks away and still
 * reads as its own mark's, where at three marks off and more, 160 px, the
 * hair has to be traced past marks that are not its own. Nearer, at 96 px,
 * a fleet's names find too little clear ground to choose from, and more of
 * them go unsaid.
 */
const HAIR_MOST = 120;

/** How near two hairs may come before they read as one that forks, in px. */
const HAIR_ROOM = 4;

/**
 * How near a hair may pass a mark that isn't its own, in px past the
 * mark's edge: clear of any ring a mark may wear, the keys' the widest at
 * 8.4 px, so a hair is never taken for a tie to that mark.
 */
const MARK_ROOM = 9;

/** A name as a hair meets it: the box its words take, and its own hair where it stands on one. */
interface Led {
  readonly box: Box;
  readonly lead?: Hair;
}

/** A mark as a hair passes it: its middle on screen, and its radius there. */
interface Passed {
  readonly at: Point;
  readonly r: number;
}

/** How far the point (`px`, `py`) is from `hair` at its nearest. */
function farFrom([px, py]: Point, [[x0, y0], [x1, y1]]: Hair): number {
  const [dx, dy] = [x1 - x0, y1 - y0];
  const long = dx * dx + dy * dy;
  const along = long === 0 ? 0 : Math.min(1, Math.max(0, ((px - x0) * dx + (py - y0) * dy) / long));
  return Math.hypot(px - x0 - along * dx, py - y0 - along * dy);
}

/** Which side of the run from `from` to `to` the point `at` lies: its sign, or 0 on it. */
function sideOf(from: Point, to: Point, at: Point): number {
  return Math.sign((to[0] - from[0]) * (at[1] - from[1]) - (to[1] - from[1]) * (at[0] - from[0]));
}

/** Whether `hair` runs through `box`, or within `across` and `down` px of it. */
function pierces([[x0, y0], [x1, y1]]: Hair, box: Box, across = 0, down = 0): boolean {
  const reach = [box.x0 - across, box.y0 - down, box.x1 + across, box.y1 + down] as const;
  return stretchIn([x0, y0, x1, y1], reach) !== undefined;
}

/** Whether two hairs cross, touch, or come nearer than hairs keep from each other. */
function crossed(one: Hair, other: Hair): boolean {
  const cut =
    sideOf(one[0], one[1], other[0]) * sideOf(one[0], one[1], other[1]) < 0 &&
    sideOf(other[0], other[1], one[0]) * sideOf(other[0], other[1], one[1]) < 0;
  return (
    cut ||
    Math.min(
      farFrom(one[0], other),
      farFrom(one[1], other),
      farFrom(other[0], one),
      farFrom(other[1], one),
    ) < HAIR_ROOM
  );
}

/**
 * Whether two names tangle: the hair of either runs through the other's
 * box, or within the room a name keeps from a name, `across` and `down`,
 * or their two hairs cross. Two names with no hair between them never do.
 */
function tangled(one: Led, other: Led, across: number, down: number): boolean {
  const [mine, theirs] = [one.lead, other.lead];
  return (
    (mine !== undefined && pierces(mine, other.box, across, down)) ||
    (theirs !== undefined && pierces(theirs, one.box, across, down)) ||
    (mine !== undefined && theirs !== undefined && crossed(mine, theirs))
  );
}

/**
 * Whether `hair` runs clear of the ground it crosses: over none of `marks`
 * but any standing at `own`, its own mark's place, and through none of
 * `kept`, the corners the head keeps and an opened cell's outline. Only the
 * marks near it are asked (grid.ts), since a hair is short and a map large.
 */
function runsClear(
  hair: Hair,
  marks: readonly Passed[],
  kept: readonly Box[],
  own?: Point,
): boolean {
  const [[x0, y0], [x1, y1]] = hair;
  const box = {
    x0: Math.min(x0, x1),
    y0: Math.min(y0, y1),
    x1: Math.max(x0, x1),
    y1: Math.max(y0, y1),
  };
  const mine = ({ at: [x, y] }: Passed): boolean =>
    own !== undefined && x === own[0] && y === own[1];
  return !(
    kept.some((each) => pierces(hair, each)) ||
    roundsNear(marks)(
      box,
      MARK_ROOM,
      (mark) => !mine(mark) && farFrom(mark.at, hair) < mark.r + MARK_ROOM,
    )
  );
}

export type { Hair, Led };
export { HAIR_MOST, runsClear, tangled };

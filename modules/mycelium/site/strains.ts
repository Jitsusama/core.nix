// A cell put more in the last hour than one cell can take, as the node's
// ties say it, and the embers on the ties that put it there. Each tie says
// how many messages each end sent the other in the last hour; a cell is
// read as overloaded by the bar a cell's own harness reads itself by
// (harness/lib/mesh/strain.ts): put at least sixty by five cells or more,
// no sender counting past twelve, and four times what the median other
// cell was put. The map draws it as two small chevrons on each tie into
// that cell, pointing at it, just outside any ring a question waiting
// stands in (waits.ts): many lines pressing on one, the busiest first and
// none crowding another round the cell. A tie counts every
// message one end sent the other, so where the harness counts only those
// put by address, the map may read a little more.

import type { Point } from "./lines.ts";
import type { Tie } from "./model.ts";
import type { Strain } from "./words.ts";

/** Messages put to a cell in an hour from which it may stand overloaded. */
const OVERLOADED_FROM = 60;
/** How many cells must have put them: a strain is many asks meeting at one. */
const OVERLOADED_BY = 5;
/** How many times the median other cell's count it must also be put. */
const OVERLOADED_TIMES = 4;
/** The most of one sender's messages that count toward the bar. */
const MOST_FROM_ONE = OVERLOADED_FROM / OVERLOADED_BY;

/**
 * What each end of `tie` sent the other in the last hour, in the order of
 * its ends: none where it says other than two counts.
 */
function hourOf(tie: Pick<Tie, "hour">): readonly [number, number] {
  const pair = Array.isArray(tie.hour) && tie.hour.length === 2;
  const [a, b] = pair ? (tie.hour as unknown[]) : [];
  const count = (sent: unknown): number =>
    typeof sent === "number" && Number.isFinite(sent) ? Math.max(0, sent) : 0;
  return [count(a), count(b)];
}

/** What the median of `counts` is, of those above none: the upper middle, and one where none. */
function medianOf(counts: readonly number[]): number {
  const some = counts.filter((count) => count > 0).sort((one, other) => one - other);
  return Math.max(1, some[Math.floor(some.length / 2)] ?? 1);
}

/**
 * Each cell of `ties` that stands overloaded, with what it was put in the
 * last hour. Only a cell that is `living` is weighed, and the median is of
 * the other living cells alone: a cell that ended takes nothing more, and
 * what it was put before it ended sets no bar for those still here.
 */
function strainsOf(
  ties: readonly Pick<Tie, "ends" | "hour">[],
  living: (id: string) => boolean = () => true,
): Map<string, Strain> {
  const put = new Map<string, number[]>();
  const heard = (cell: string, sent: number): void => {
    if (sent > 0 && living(cell)) {
      put.set(cell, [...(put.get(cell) ?? []), sent]);
    }
  };
  for (const tie of ties) {
    const [a, b] = tie.ends;
    const [fromA, fromB] = hourOf(tie);
    heard(b, fromA);
    heard(a, fromB);
  }
  const totals = new Map([...put].map(([cell, each]) => [cell, sum(each)]));
  const strains = new Map<string, Strain>();
  for (const [cell, each] of put) {
    const spread = sum(each.map((sent) => Math.min(sent, MOST_FROM_ONE)));
    const median = medianOf([...totals].filter(([other]) => other !== cell).map(([, n]) => n));
    const over = spread >= OVERLOADED_FROM && each.length >= OVERLOADED_BY;
    if (over && spread >= OVERLOADED_TIMES * median) {
      strains.set(cell, { heard: totals.get(cell) ?? 0, by: each.length });
    }
  }
  return strains;
}

const sum = (counts: readonly number[]): number => counts.reduce((all, n) => all + n, 0);

/** One chevron to paint: its point, the way it points, as a unit, and its stroke. */
interface Barb {
  readonly tip: Point;
  readonly toward: Point;
  readonly arm: number;
  readonly width: number;
  readonly alpha: number;
}

/** A mark as it falls on screen, as far as a chevron is placed by it. */
interface Placed {
  readonly x: number;
  readonly y: number;
  readonly r: number;
}

/**
 * How far past the edge of the cell put upon the nearer chevron's point
 * stands, in px: past the ring of a question waiting, which reaches 13 px
 * out at a desk (waits.ts), so the two are never drawn as one.
 */
const BARB_GAP = 16;
const PHONE_BARB_GAP = 12;
/**
 * How long either arm of a chevron is, in px, and how wide its stroke: long
 * enough that a chevron spans more than 5 px across and reads as pointing at
 * the whole view, where a shorter one read as a dot.
 */
const BARB_ARM = 5;
const PHONE_BARB_ARM = 4;
const BARB_WIDTH = 1.4;
const PHONE_BARB_WIDTH = 1.2;
/** How far either arm of a chevron turns off the tie it stands on, in radians. */
const BARB_TURN = (35 * Math.PI) / 180;
/**
 * How far apart a tie's two chevrons stand, along it, in px: past the depth
 * of one and its stroke, so the two are seen as two and never as one blot.
 */
const BARB_STEP = 6;
/** How bright a chevron is drawn whose tie stepped back, as talk that steps back is. */
const RECEDED_BARB = 0.22;
/**
 * How far apart, in arms, two ties' chevrons on one cell stand at the least,
 * round it: a chevron's width, and as much clear beside it.
 */
const BARB_ROOM = 3;

/** A tie's chevrons as they would stand, before the room round its cell is shared. */
interface Pressing {
  readonly on: string;
  readonly sent: number;
  readonly at: Point;
  readonly barbs: readonly Barb[];
}

/**
 * The chevrons on each tie into a cell that is `strained`, from a cell that put it
 * something this hour, two to a tie and pointing at the cell put upon; none
 * where the two marks stand too close to hold them clear of either. One
 * whose tie `recedes` is drawn as faintly as a line that stepped back.
 * Round one cell the busiest senders' come first, lit before stepped back,
 * and a tie's whose chevrons would crowd one already standing is left out,
 * so hundreds of senders read as many chevrons and never as one ember band.
 */
function barbsOf(
  ties: readonly Pick<Tie, "ends" | "hour">[],
  strained: (id: string) => boolean,
  shown: ReadonlyMap<string, Placed>,
  how: { readonly phone: boolean; readonly recedes: (a: string, b: string) => boolean },
): Barb[] {
  const gap = how.phone ? PHONE_BARB_GAP : BARB_GAP;
  const arm = how.phone ? PHONE_BARB_ARM : BARB_ARM;
  const width = how.phone ? PHONE_BARB_WIDTH : BARB_WIDTH;
  const pressings: Pressing[] = [];
  // Read as the keys walk a web of thousands of ties, so a tie with neither end strained
  // costs two lookups and nothing more.
  const into = (tie: Pick<Tie, "ends" | "hour">, from: string, on: string, sent: number) => {
    const [p, q] = [shown.get(from), shown.get(on)];
    if (sent === 0 || p === undefined || q === undefined) {
      return;
    }
    const [dx, dy] = [p.x - q.x, p.y - q.y];
    const apart = Math.hypot(dx, dy);
    const near = q.r + gap;
    if (apart <= near + BARB_STEP + arm + p.r) {
      return;
    }
    const toward: Point = [-dx / apart, -dy / apart];
    const alpha = how.recedes(...tie.ends) ? RECEDED_BARB : 1;
    const barbs = [near, near + BARB_STEP].map(
      (out): Barb => ({
        tip: [q.x - toward[0] * out, q.y - toward[1] * out],
        toward,
        arm,
        width,
        alpha,
      }),
    );
    pressings.push({ on, sent, at: barbs[0]?.tip ?? [q.x, q.y], barbs });
  };
  for (const tie of ties) {
    const [a, b] = tie.ends;
    const [intoA, intoB] = [strained(a), strained(b)];
    if (intoA || intoB) {
      const [fromA, fromB] = hourOf(tie);
      if (intoB) {
        into(tie, a, b, fromA);
      }
      if (intoA) {
        into(tie, b, a, fromB);
      }
    }
  }
  return roomedOf(pressings, arm * BARB_ROOM);
}

/**
 * The chevrons of `pressings` that stand `room` px clear of one another
 * round each cell, the busiest sender's first, lit before stepped back.
 */
function roomedOf(pressings: readonly Pressing[], room: number): Barb[] {
  const lit = (one: Pressing): number => one.barbs[0]?.alpha ?? 0;
  const order = [...pressings].sort((one, other) => lit(other) - lit(one) || other.sent - one.sent);
  const standing = new Map<string, Point[]>();
  const barbs: Barb[] = [];
  for (const { on, at, barbs: its } of order) {
    const near = standing.get(on) ?? [];
    if (near.some(([x, y]) => Math.hypot(x - at[0], y - at[1]) < room)) {
      continue;
    }
    near.push(at);
    standing.set(on, near);
    barbs.push(...its);
  }
  return barbs;
}

export type { Barb };
export { BARB_TURN, barbsOf, strainsOf };

// Which mark a pointer is on, where the marks are painted and so are no
// elements for the browser to hit: the mark whose round the point falls
// in, and of several the one painted last, which is the one seen there.
// Asked of a grid laid once for each drawing, so a pointer moving over ten
// thousand marks asks the few under it.

import { type Round, roundsNear } from "./grid.ts";

/** How near a mark's edge a pointer counts as on it, in px, and the least a mark is hit at. */
const HIT_ROOM = 4;
const HIT_LEAST = 9;

/** How far from its middle a mark may be pointed at: its ring's reach, a finger's at least. */
const hitOf = (r: number): number => Math.max(r + HIT_ROOM, HIT_LEAST);

/** A mark as it stands on screen, as far as pointing at it asks. */
interface Stood {
  readonly mark: { readonly id: string };
  readonly x: number;
  readonly y: number;
  readonly r: number;
  /** Its radius at the whole web, by which the marks are painted: the smallest first. */
  readonly own: number;
}

/** A mark as it is pointed at: its round, and how it lies among the others. */
interface Target extends Round {
  readonly id: string;
  readonly own: number;
  readonly nth: number;
}

/** Whether `one` is painted over `other`: the busier, and of two as busy the later. */
const over = (one: Target, other: Target): boolean =>
  one.own > other.own || (one.own === other.own && one.nth > other.nth);

/**
 * What answers which of `marks` the point `x`, `y` is on, by its id: the
 * topmost of those it falls in, or none on open ground.
 */
function pointedAt(marks: Iterable<Stood>): (x: number, y: number) => string | undefined {
  const all = [...marks].map(
    (each, nth): Target => ({
      id: each.mark.id,
      at: [each.x, each.y],
      r: hitOf(each.r),
      own: each.own,
      nth,
    }),
  );
  // The grid gives back the rounds it was given, so each is the target it was laid as.
  const targets = new Map<Round, Target>(all.map((each) => [each, each]));
  const near = roundsNear(all);
  return (x, y) => {
    let top: Target | undefined;
    near({ x0: x, y0: y, x1: x, y1: y }, 0, (round) => {
      const each = targets.get(round);
      const on = each !== undefined && Math.hypot(each.at[0] - x, each.at[1] - y) <= each.r;
      if (on && (top === undefined || over(each, top))) {
        top = each;
      }
      return false;
    });
    return top?.id;
  };
}

export type { Stood };
export { hitOf, pointedAt };

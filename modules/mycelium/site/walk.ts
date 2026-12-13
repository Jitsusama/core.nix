// How the keys walk the map, decided apart from the drawing that then moves
// the cursor: an arrow, or h, j, k or l, lands on the nearest mark whose
// middle lies within 45 degrees of it, by how far along the arrow it is, or
// stays where it is; and the opposite arrow comes straight back, even to a
// mark outside its own cone, so a step is never a trap. With a cell open
// the keys land only on a mark a person can see: one off the window, or
// under the opened cell's outline, is walked past, though a find or an
// address may still put the keys on it, and they walk on from there. With
// nothing open the view follows the keys, and where no mark in sight lies
// an arrow's way they step on to one out of it (follow.ts).

/** A step across the map, as columns and rows. */
type Way = readonly [number, number];

/** A mark the keys walk among: its id and where its middle is on screen. */
interface Reached {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  /** Whether it can't be seen, so the keys walk from it and never land on it. */
  readonly unseen?: boolean;
}

/** The step last taken: which way, from where and to where. */
interface Step {
  readonly key: string;
  readonly from: string;
  readonly to: string;
}

/** Each key that walks, and the way it goes. */
const WAYS: Readonly<Record<string, Way>> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
  h: [-1, 0],
  l: [1, 0],
  k: [0, -1],
  j: [0, 1],
};

/** Each way in words, as the page says a way with nothing along it. */
const WAY_WORDS: readonly (readonly [Way, string])[] = [
  [[-1, 0], "to the left of"],
  [[1, 0], "to the right of"],
  [[0, -1], "above"],
  [[0, 1], "below"],
];

/** A mark within the cone of a way: 45 degrees either side of it. */
const CONE = Math.cos(Math.PI / 4) - 1e-6;

/** The way `key` walks, or none for a key that doesn't. */
function wayOf(key: string): Way | undefined {
  return Object.hasOwn(WAYS, key) ? WAYS[key] : undefined;
}

/** A way in words, to follow "Nothing" and come before a name. */
function wayWords(way: Way): string {
  return WAY_WORDS.find(([each]) => each[0] === way[0] && each[1] === way[1])?.[1] ?? "beside";
}

/** Whether `one` and `other` walk opposite ways. */
function opposite(one: Way, other: Way): boolean {
  return one[0] === -other[0] && one[1] === -other[1];
}

/**
 * The mark of `marks` a step `way` from the mark `from` lands on: the one
 * least far along the way among those in sight within 45 degrees of it, or
 * none.
 */
function nearestThatWay(from: Reached, way: Way, marks: Iterable<Reached>): string | null {
  let pick: string | null = null;
  let along = Number.POSITIVE_INFINITY;
  for (const mark of marks) {
    const [vx, vy] = [mark.x - from.x, mark.y - from.y];
    const reach = Math.hypot(vx, vy);
    const distance = vx * way[0] + vy * way[1];
    const ahead = mark.id !== from.id && reach > 0 && distance / reach >= CONE;
    if (ahead && mark.unseen !== true && distance < along) {
      along = distance;
      pick = mark.id;
    }
  }
  return pick;
}

/**
 * The mark the step `last` left, where `way` is that step's opposite and
 * the cursor, on `from`, still stands where it landed: the step a press of
 * the opposite arrow retraces.
 */
function retraced(way: Way, from: string, last: Step | undefined): string | undefined {
  const before = last === undefined ? undefined : wayOf(last.key);
  const back = before !== undefined && opposite(way, before) && last?.to === from;
  return back ? last?.from : undefined;
}

/**
 * Where `key` takes the cursor from `from` among `marks`: back along the
 * step `last` took where `key` is its opposite, the cursor still stands
 * where that step landed and the mark it left is in sight, else the nearest
 * mark that way, else nowhere.
 */
function walked(
  key: string,
  from: string,
  marks: readonly Reached[],
  last: Step | undefined,
): string | null {
  const way = wayOf(key);
  const here = marks.find((mark) => mark.id === from);
  if (way === undefined || here === undefined) {
    return null;
  }
  const back = retraced(way, from, last);
  if (marks.some((mark) => mark.id === back && mark.unseen !== true)) {
    return back ?? null;
  }
  return nearestThatWay(here, way, marks);
}

export type { Reached, Step, Way };
export { nearestThatWay, retraced, walked, wayOf, wayWords };

// The geometry of the map's lines, each painted on one canvas: how a line is
// knocked out round a name, so no name sits over one, where a straight run
// of one passes through a box, and the lines as the page says them to
// whoever checks it from outside, since a canvas has no element for each. The painting itself is the drawing's; what it decides
// is here, where it can be tried without a canvas.

/** A place, in CSS px of the window. */
export type Point = readonly [number, number];

/** A box: its left, its top, its width and its height. */
export type Box = readonly [number, number, number, number];

/** A bowed line: where it starts, its control point and where it ends. */
export type Line = readonly [Point, Point, Point];

/** A straight run of a line on screen: where it starts and where it ends, across and down. */
export type Run = readonly [number, number, number, number];

/** Px of room a line keeps from a name it is knocked out round. */
export const KNOCK_PX = 3;
/** The fewest points a line is said as. */
export const LINE_STEPS = 8;
/** The most a said line moves between two of its points, in px. */
export const LINE_STEP_PX = 3;

/** Whether two boxes overlap. */
export const overlap = (a: Box, b: Box): boolean =>
  a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];

/** The straight line between two places, as a bowed one whose control lies midway. */
export const straight = (p: Point, q: Point): Line => [
  p,
  [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2],
  q,
];

/**
 * The line of a making from `p` to `q`, bent off the straight by `bend` of
 * its length, one way or the other, so it reads apart from the talk it
 * crosses.
 */
export const bowed = (p: Point, q: Point, bend: number): Line => [
  p,
  [(p[0] + q[0]) / 2 + (q[1] - p[1]) * bend, (p[1] + q[1]) / 2 - (q[0] - p[0]) * bend],
  q,
];

/** The point a fraction `t` along a bowed line. */
export const quadAt = ([p, c, q]: Line, t: number): Point => {
  const u = 1 - t;
  return [
    u * u * p[0] + 2 * u * t * c[0] + t * t * q[0],
    u * u * p[1] + 2 * u * t * c[1] + t * t * q[1],
  ];
};

/** Whether a point lies in a name's plate, or within a knock-out's room of it. */
export const knockedOut = ([x, y, bw, bh]: Box, px: number, py: number): boolean =>
  px > x - KNOCK_PX && px < x + bw + KNOCK_PX && py > y - KNOCK_PX && py < y + bh + KNOCK_PX;

/**
 * The holes the names' plates knock in the lines, each with its room, in
 * clips that each hold only holes overlapping none of each other: an
 * even-odd hole inside a hole would draw again, and clips intersect, so
 * painting through every clip leaves only what lies outside every plate.
 */
export const holeClips = (plates: readonly Box[]): Box[][] => {
  const clips: Box[][] = [];
  for (const [x, y, bw, bh] of plates) {
    const hole: Box = [x - KNOCK_PX, y - KNOCK_PX, bw + 2 * KNOCK_PX, bh + 2 * KNOCK_PX];
    const free = clips.find((clip) => !clip.some((other) => overlap(other, hole)));
    if (free) {
      free.push(hole);
    } else {
      clips.push([hole]);
    }
  }
  return clips;
};

/** How many points a line is said as, so no step between two passes `LINE_STEP_PX`. */
export const lineSteps = ([p, c, q]: Line): number =>
  Math.max(
    LINE_STEPS,
    Math.ceil(
      (Math.hypot(c[0] - p[0], c[1] - p[1]) + Math.hypot(q[0] - c[0], q[1] - c[1])) / LINE_STEP_PX,
    ),
  );

/**
 * The lines on a `w` by `h` canvas as polylines in its px: each on screen
 * at all, and each knocked out round a plate said as two, ending either
 * side, since nothing is drawn there. With no plates a line is said in the
 * fewest points, since nothing on it needs finding.
 */
export const saidLines = (
  lines: readonly Line[],
  w: number,
  h: number,
  plates: readonly Box[],
): Point[][] => {
  const out: Point[][] = [];
  for (const line of lines) {
    const xs = line.map(([x]) => x);
    const ys = line.map(([, y]) => y);
    if (Math.max(...xs) < 0 || Math.max(...ys) < 0 || Math.min(...xs) > w || Math.min(...ys) > h) {
      continue;
    }
    // Only a plate the line's own box reaches can knock it out.
    const near = plates.filter(
      ([x, y, bw, bh]) =>
        x - KNOCK_PX < Math.max(...xs) &&
        x + bw + KNOCK_PX > Math.min(...xs) &&
        y - KNOCK_PX < Math.max(...ys) &&
        y + bh + KNOCK_PX > Math.min(...ys),
    );
    const steps = near.length ? lineSteps(line) : LINE_STEPS;
    let said: Point[] = [];
    for (let i = 0; i <= steps; i++) {
      const [x, y] = quadAt(line, i / steps);
      if (near.some((plate) => knockedOut(plate, x, y))) {
        if (said.length > 1) {
          out.push(said);
        }
        said = [];
      } else {
        said.push([x, y]);
      }
    }
    if (said.length > 1) {
      out.push(said);
    }
  }
  return out;
};

/**
 * The stretch of `run` inside the box from (`left`, `top`) to (`right`,
 * `foot`), as the shares of its length where it enters and leaves; nothing
 * where it passes the box by. Exact, where points read along a line can
 * miss a corner it clips.
 */
export const stretchIn = (
  [x0, y0, x1, y1]: Run,
  [left, top, right, foot]: Run,
): readonly [number, number] | undefined => {
  // Most runs lie nowhere near: one wholly to a side of the box is passed by at once.
  if (
    (x0 < left && x1 < left) ||
    (x0 > right && x1 > right) ||
    (y0 < top && y1 < top) ||
    (y0 > foot && y1 > foot)
  ) {
    return undefined;
  }
  let [from, to] = [0, 1];
  const sides = [
    [x0, x1 - x0, left, right],
    [y0, y1 - y0, top, foot],
  ] as const;
  for (const [start, by, least, most] of sides) {
    if (by !== 0) {
      const [one, other] = [(least - start) / by, (most - start) / by];
      from = Math.max(from, Math.min(one, other));
      to = Math.min(to, Math.max(one, other));
    }
  }
  return from <= to ? [from, to] : undefined;
};

/** How wide a cell of a ground read coarsely is, in px: a little more than a line's room. */
const CELL = 4;

/** Whether a box, by its two corners, lies over a cell of a ground that a run touches. */
type Taken = (x0: number, y0: number, x1: number, y1: number) => boolean;

/** A ground `width` by `height` read coarsely, as `coarse` answers it. */
const coarsely = (width: number, height: number, runs: readonly Run[], room: number): Taken => {
  const [columns, rows] = [Math.ceil(width / CELL) + 1, Math.ceil(height / CELL) + 1];
  // One more row and column than the grid, so a cell's sum is of all above and left of it.
  const wide = columns + 1;
  const sums = new Int32Array(wide * (rows + 1));
  const cell = (at: number, most: number): number =>
    Math.min(most - 1, Math.max(0, Math.floor(at / CELL)));
  for (const run of runs) {
    const [from, to] = stretchIn(run, [0, 0, width, height]) ?? [0, -1];
    const [x0, y0, x1, y1] = run;
    const steps = Math.ceil((Math.hypot(x1 - x0, y1 - y0) * (to - from)) / CELL);
    for (let step = 0; step <= steps; step += 1) {
      const along = from + ((to - from) * step) / Math.max(1, steps);
      const [x, y] = [x0 + (x1 - x0) * along, y0 + (y1 - y0) * along];
      for (let row = cell(y - room, rows); row <= cell(y + room, rows); row += 1) {
        for (let column = cell(x - room, columns); column <= cell(x + room, columns); column += 1) {
          sums[(row + 1) * wide + column + 1] = 1;
        }
      }
    }
  }
  for (let row = 1; row <= rows; row += 1) {
    for (let column = 1; column <= columns; column += 1) {
      const at = row * wide + column;
      sums[at] =
        (sums[at] ?? 0) + (sums[at - 1] ?? 0) + (sums[at - wide] ?? 0) - (sums[at - wide - 1] ?? 0);
    }
  }
  return (x0, y0, x1, y1) => {
    const [top, left] = [cell(y0, rows) * wide, cell(x0, columns)];
    const [foot, right] = [(cell(y1, rows) + 1) * wide, cell(x1, columns) + 1];
    const touched =
      (sums[foot + right] ?? 0) -
      (sums[top + right] ?? 0) -
      (sums[foot + left] ?? 0) +
      (sums[top + left] ?? 0);
    return touched > 0;
  };
};

/** The ground last read coarsely: its window, its runs and their room, and the reading. */
let read:
  | { readonly key: string; readonly runs: readonly Run[]; readonly taken: Taken }
  | undefined;

/**
 * Whether two lists hold the same runs, in the same order. Read in a plain
 * loop, since at fifty thousand runs a function called for each end cost
 * more than the reading it saved.
 */
const sameRuns = (one: readonly Run[], other: readonly Run[]): boolean => {
  if (one === other) {
    return true;
  }
  if (one.length !== other.length) {
    return false;
  }
  for (const [at, run] of one.entries()) {
    const like = other[at];
    if (
      run !== like &&
      (run[0] !== like?.[0] || run[1] !== like[1] || run[2] !== like[2] || run[3] !== like[3])
    ) {
      return false;
    }
  }
  return true;
};

/** The heavy lines last steadied, given back while a drawing's are the same. */
let steady: readonly Run[] = [];

/**
 * `runs`, or the list given before it when that held the same runs. Each
 * drawing filters its heavy lines afresh, and what is laid over a list (a
 * coarse ground, a grid of what lies near) is kept while the list is, so
 * the same runs given as the same list are not laid again at each key.
 */
export const steadied = (runs: readonly Run[]): readonly Run[] => {
  if (!sameRuns(steady, runs)) {
    steady = runs;
  }
  return steady;
};

/**
 * A ground `width` by `height` read coarsely: which cells of a grid over it
 * one of `runs` touches, each with `room` round it. Answers whether a box, by its two
 * corners, lies over a touched cell, in four readings however large the
 * box, since the cells are summed across and down once. One over none may
 * still be clipped: a run can cross a cell's corner between two of the
 * points it is read at, so what this passes is still judged whole, and what
 * it refuses, within a cell of something, is not. The last ground read is
 * held, and answered again while its window and its runs are the same,
 * however many drawings ask: the map draws again at each move of the
 * pointer, and its heavy lines move only as the view or the web does.
 */
export const coarse = (
  { width, height }: { readonly width: number; readonly height: number },
  runs: readonly Run[],
  room: number,
): Taken => {
  const key = `${width} ${height} ${room}`;
  if (read?.key === key && sameRuns(read.runs, runs)) {
    return read.taken;
  }
  const taken = coarsely(width, height, runs, room);
  read = { key, runs, taken };
  return taken;
};

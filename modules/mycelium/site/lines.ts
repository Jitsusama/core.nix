// The geometry of the map's lines, each painted on one canvas: how a line is
// knocked out round a name, so no name sits over one, and the lines as the
// page says them to whoever checks it from outside, since a canvas has no
// element for each. The painting itself is the drawing's; what it decides
// is here, where it can be tried without a canvas.

/** A place, in CSS px of the window. */
export type Point = readonly [number, number];

/** A box: its left, its top, its width and its height. */
export type Box = readonly [number, number, number, number];

/** A bowed line: where it starts, its control point and where it ends. */
export type Line = readonly [Point, Point, Point];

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

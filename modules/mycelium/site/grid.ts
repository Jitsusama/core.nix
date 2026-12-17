// What lies near a box, read from a grid laid over the ground once. A name
// is tried at many places at each drawing, and each place used to ask every
// mark and every heavy line on the map whether it lay there: at ten thousand
// cells and fifty thousand ties that was most of a second for each key
// pressed. A grid answers from the few cells under a box, and is laid once
// for each list it is asked of, so a drawing lays it once and asks it many
// times. What it gives is only what may lie near: whoever asks still
// judges each thing it is given, exactly as before, and may stop at the
// first that answers, as a busy middle has thousands of lines in a cell.

import type { Point, Run } from "./lines.ts";

/** How wide a cell of the grid is, in px: about a name's height, so a box reads a few cells. */
const CELL = 32;

/** A box by its corners, as a grid is asked of it. */
interface Corners {
  readonly x0: number;
  readonly y0: number;
  readonly x1: number;
  readonly y1: number;
}

/**
 * Gives `visit` each thing that may lie within `pad` px of a box, by its
 * corners, once each and in no order, until `visit` answers true; answers
 * whether one did.
 */
type Near<T> = (box: Corners, pad: number, visit: (item: T) => boolean) => boolean;

/** A thing drawn round a point: a mark, by where it stands and its radius. */
interface Round {
  readonly at: Point;
  readonly r: number;
}

/** The cell of the grid that `at` px falls in, along one side. */
const cellOf = (at: number): number => Math.floor(at / CELL);

/** The key of the cell at `column` and `row`, one number, as a map is quickest keyed. */
const keyOf = (column: number, row: number): number => column * 1_000_003 + row;

/**
 * A grid over `items`, each put in every cell `cells` names for it, asked
 * for the items in the cells under a box. An item in several of those is
 * given once: each is stamped with the asking it was last given in.
 */
function gridOf<T>(
  items: readonly T[],
  cells: (item: T, put: (column: number, row: number) => void) => void,
): Near<T> {
  const held = new Map<number, number[]>();
  for (const [at, item] of items.entries()) {
    cells(item, (column, row) => {
      const key = keyOf(column, row);
      const here = held.get(key);
      if (here === undefined) {
        held.set(key, [at]);
      } else if (here.at(-1) !== at) {
        here.push(at);
      }
    });
  }
  const stamps = new Uint32Array(items.length);
  let asking = 0;
  return ({ x0, y0, x1, y1 }, pad, visit) => {
    asking += 1;
    for (let column = cellOf(x0 - pad); column <= cellOf(x1 + pad); column += 1) {
      for (let row = cellOf(y0 - pad); row <= cellOf(y1 + pad); row += 1) {
        for (const at of held.get(keyOf(column, row)) ?? []) {
          const item = items[at];
          if (stamps[at] !== asking && item !== undefined) {
            stamps[at] = asking;
            if (visit(item)) {
              return true;
            }
          }
        }
      }
    }
    return false;
  };
}

/** Each cell a round thing's box touches. */
function roundCells({ at: [x, y], r }: Round, put: (column: number, row: number) => void): void {
  for (let column = cellOf(x - r); column <= cellOf(x + r); column += 1) {
    for (let row = cellOf(y - r); row <= cellOf(y + r); row += 1) {
      put(column, row);
    }
  }
}

/**
 * Each cell a run passes through: for each row of cells it crosses, the
 * stretch of it within that row's band, and the columns under that. Exact,
 * so a long line across the map is in the cells it crosses and no others.
 */
function runCells([x0, y0, x1, y1]: Run, put: (column: number, row: number) => void): void {
  const [top, foot] = [Math.min(y0, y1), Math.max(y0, y1)];
  for (let row = cellOf(top); row <= cellOf(foot); row += 1) {
    const [from, to] = [Math.max(top, row * CELL), Math.min(foot, (row + 1) * CELL)];
    const xAt = (y: number): number => x0 + ((x1 - x0) * (y - y0)) / (y1 - y0);
    // A level run lies along its one row whole.
    const [one, other] = y1 === y0 ? [x0, x1] : [xAt(from), xAt(to)];
    const [left, right] = [cellOf(Math.min(one, other)), cellOf(Math.max(one, other))];
    for (let column = left; column <= right; column += 1) {
      put(column, row);
    }
  }
}

/** The grids laid so far, one for each list asked of: a list drawn again is a new one. */
const rounds = new WeakMap<readonly Round[], Near<Round>>();
const runs = new WeakMap<readonly Run[], Near<Run>>();

/** What of `marks` may lie near a box: each one whose round reaches within the pad of it. */
function roundsNear(marks: readonly Round[]): Near<Round> {
  const laid = rounds.get(marks) ?? gridOf(marks, roundCells);
  rounds.set(marks, laid);
  return laid;
}

/** What of `lines` may run near a box: each one that passes within the pad of it. */
function runsNear(lines: readonly Run[]): Near<Run> {
  const laid = runs.get(lines) ?? gridOf(lines, runCells);
  runs.set(lines, laid);
  return laid;
}

export type { Corners, Near, Round };
export { CELL, gridOf, roundsNear, runsNear };

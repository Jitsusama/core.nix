// The spots a name is tried at. Round its mark, 24: eight ways at three
// distances, the nearest first. And, for one that needs him or the cursor's
// own, where none of those is clear, every place its box can stand off its
// mark within a hair's reach (hairs.ts), a few px apart, the nearest first,
// each with the hair that leads back to the mark. Where a spot is, apart
// from what lies there, which said.ts judges.

import { HAIR_MOST, type Hair } from "./hairs.ts";
import type { Box } from "./layout.ts";
import type { Point } from "./lines.ts";

/** How many spots round its mark a name is tried at: eight ways, at three distances. */
const SPOTS = 24;
/**
 * How far off its mark a name on a hair is tried, in px: from past the
 * furthest of those spots out to the longest a hair runs.
 */
const OFF_FROM = 24;
const OFF_TO = HAIR_MOST;
/** How far apart the places tried out there are, across and down, in px. */
const OFF_ACROSS = 24;
const OFF_DOWN = 14;
/** The widest and the tallest box a name takes, in px: the cursor's, whole, over its facts. */
const WIDEST = 760;
const TALLEST = 36;
/** How wide the sprig before the keys' own name stands, with its room, in px. */
const SPRIG = 26;
/** How many such places lie across, from the widest box's reach to the left, and how many down. */
const OFF_COLUMNS = Math.ceil((WIDEST + 2 * OFF_TO) / OFF_ACROSS) + 1;
const OFF_ROWS = Math.ceil((TALLEST + 2 * OFF_TO) / OFF_DOWN) + 1;
/** How many px of a ring's reach are ordered alike. */
const RING_STEP = 4;
/**
 * How many orders of those places are held at once: a drawing's names are
 * of a dozen or so sizes, and the least lately made goes as one more comes.
 */
const ORDERS_HELD = 48;

/** A name to place: whose it is, how wide its words draw, and what sets it apart. */
interface Naming {
  readonly id: string;
  /** How wide its words draw, in px, its note with them. */
  readonly width: number;
  /** Where its mark's middle is on screen, and the mark's radius there. */
  readonly at: Point;
  readonly r: number;
  /** Whether its mark wears a ring: it needs him or is stuck. */
  readonly ringed: boolean;
  /** Whether it is the name of the cell the keys are on, drawn with the sprig before it. */
  readonly here: boolean;
  /** How wide the line of facts under it draws, as under the cursor's at rest on a desk; 0 for none. */
  readonly sub: number;
  /**
   * Whether it may stand off its mark on a hair though its mark wears no ring: it stood as
   * he came closer, or the view is the closest, where every mark in sight is named.
   */
  readonly led?: boolean;
  /** Whether it is never left out while a place holds it: it stood as he came closer. */
  readonly must?: boolean;
  /** How many names that need him a phone has room for: past that many placed, it isn't. */
  readonly most?: number | undefined;
}

/** A spot a name is tried at: where its words start, the box they take, and its hair if it has one. */
interface Spot {
  readonly x: number;
  readonly y: number;
  readonly box: Box;
  readonly lead?: Hair;
}

/** How tall a name's words stand over their baseline: a phone's are a size smaller. */
function tallOf(phone: boolean): number {
  return phone ? 13 : 15;
}

/** How far a name keeps from its mark: past the ring the mark wears, and the keys' ring most. */
function clearOf(naming: Naming): number {
  if (naming.here) {
    return 9;
  }
  return naming.ringed ? 5 : 1;
}

/** The 24 spots a name is tried at, each with the box its words take there. */
function spotsOf(naming: Naming, phone: boolean): Spot[] {
  const [gx, gy] = naming.at;
  const w = naming.width;
  const h = tallOf(phone);
  // The sprig before the cursor's name, and the line of facts under it.
  const lead = naming.here ? SPRIG : 0;
  const under = naming.sub > 0 ? 17 : 0;
  const spots: Spot[] = [];
  for (const margin of phone ? [3, 9, 16] : [4, 10, 18]) {
    const d = naming.r + clearOf(naming) + margin;
    const slant = d * 0.72;
    const round: readonly Point[] = [
      [gx + d + lead, gy + 5],
      [gx - d - w, gy + 5],
      [gx - w / 2 + lead / 2, gy + d + h],
      [gx - w / 2 + lead / 2, gy - d - 3],
      [gx + slant + lead, gy + slant + h - 2],
      [gx - slant - w, gy + slant + h - 2],
      [gx + slant + lead, gy - slant - 2],
      [gx - slant - w, gy - slant - 2],
    ];
    for (const [x, y] of round) {
      const box = { x0: x - lead, y0: y - h, x1: x + Math.max(w, naming.sub), y1: y + 4 + under };
      spots.push({ x, y, box });
    }
  }
  return spots;
}

/** The box a name takes off its mark: how wide and tall, where its words start in it, and its mark's ring. */
interface Shape {
  readonly wide: number;
  readonly tall: number;
  /** How far in from the box's left its words start, past the cursor's sprig. */
  readonly lead: number;
  /** How far out from its mark's middle a hair starts: just past the ring it wears. */
  readonly ring: number;
}

/** The box `naming` takes off its mark: the cursor's holds its sprig and its line of facts. */
function shapeOf(naming: Naming, phone: boolean): Shape {
  const lead = naming.here ? SPRIG : 0;
  return {
    wide: lead + Math.max(naming.width, naming.sub),
    tall: tallOf(phone) + 4 + (naming.sub > 0 ? 17 : 0),
    lead,
    ring: naming.r + clearOf(naming) + 1,
  };
}

/**
 * The box at the place `at` of those a name is tried at off its mark at
 * (`gx`, `gy`): every place it can stand within a hair's reach, a few px
 * apart, counted across and then down.
 */
function offBox({ wide, tall }: Shape, [gx, gy]: Point, at: number): Box {
  const left = gx - OFF_TO - WIDEST + (at % OFF_COLUMNS) * OFF_ACROSS;
  const top = gy - OFF_TO - TALLEST + Math.floor(at / OFF_COLUMNS) * OFF_DOWN;
  return { x0: left, y0: top, x1: left + wide, y1: top + tall };
}

/** How far the mark at (`gx`, `gy`) is from `box`, and the point of the box nearest it. */
function nearest(box: Box, [gx, gy]: Point): { readonly far: number; readonly to: Point } {
  const to: Point = [
    Math.min(box.x1, Math.max(box.x0, gx)),
    Math.min(box.y1, Math.max(box.y0, gy)),
  ];
  return { far: Math.hypot(to[0] - gx, to[1] - gy), to };
}

/**
 * The spot at the place `at` off a name's mark, where it needs him or the
 * keys are on it, with the hair that runs from just past the mark's ring
 * to the nearest point of its box. Nothing for a place that touches the
 * mark's ring or lies past a hair's reach: places are ordered as the next
 * widest box, which may stand a little nearer than this one does.
 */
function offSpot(naming: Naming, phone: boolean, at: number): Spot | undefined {
  const shape = shapeOf(naming, phone);
  const box = offBox(shape, naming.at, at);
  const { far, to } = nearest(box, naming.at);
  if (far <= shape.ring || far > OFF_TO) {
    return undefined;
  }
  const [gx, gy] = naming.at;
  const [ax, ay] = [(to[0] - gx) / far, (to[1] - gy) / far];
  return {
    x: box.x0 + shape.lead,
    y: box.y0 + tallOf(phone),
    box,
    lead: [
      [gx + ax * shape.ring, gy + ay * shape.ring],
      [to[0] - ax * 3, to[1] - ay * 3],
    ],
  };
}

/** A place off a mark: its number, and where its box's corner lies from the mark's middle. */
interface Offset {
  readonly at: number;
  readonly dx: number;
  readonly dy: number;
}

/** The order those places are tried in for boxes of about one size, the last few sizes asked. */
const ORDERS = new Map<string, readonly Offset[]>();

/**
 * The places off its mark a name of `shape` is tried at: the nearest to
 * the mark first, and beside it before over or under it. A place is the
 * same px from the mark whatever the box, so the order hangs only on the
 * box's size, and is made once for each few px of it: a box is ordered as
 * the next widest, which is never nearer its mark.
 */
function offOrder(shape: Shape): readonly Offset[] {
  const wide = Math.ceil(shape.wide / OFF_ACROSS) * OFF_ACROSS;
  const ring = Math.ceil(shape.ring / RING_STEP) * RING_STEP;
  const key = `${wide} ${shape.tall} ${ring}`;
  const kept = ORDERS.get(key);
  if (kept !== undefined) {
    return kept;
  }
  const places: (Offset & { readonly far: number; readonly aside: number })[] = [];
  for (let at = 0; at < OFF_COLUMNS * OFF_ROWS; at += 1) {
    const box = offBox({ ...shape, wide }, [0, 0], at);
    const { far, to } = nearest(box, [0, 0]);
    if (far >= ring + OFF_FROM && far <= OFF_TO) {
      const [step, aside] = [Math.round(far / OFF_DOWN), Math.abs(to[1])];
      places.push({ at, dx: box.x0, dy: box.y0, far: step, aside });
    }
  }
  places.sort((one, other) => one.far - other.far || one.aside - other.aside);
  const order = places.map(({ at, dx, dy }): Offset => ({ at, dx, dy }));
  const [oldest] = ORDERS.keys();
  if (ORDERS.size >= ORDERS_HELD && oldest !== undefined) {
    ORDERS.delete(oldest);
  }
  ORDERS.set(key, order);
  return order;
}

export type { Naming, Spot };
export { offOrder, offSpot, SPOTS, SPRIG, shapeOf, spotsOf };

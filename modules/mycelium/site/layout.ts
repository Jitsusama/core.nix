// Where each mark of the web sits: talk pulls two cells together, every
// cell pushes every other away within a reach, and the window's shape holds
// them in. The web is laid out whole once, seeded by its marks' ids, so the
// same record gives the same picture; after that every mark keeps its place
// (kept.ts). A mark that talks with no one is pushed by all and pulled by
// none, so it rests in the open ground the web leaves.
//
// The whole laying is a count of steps, each cheap, so the page can run it
// in slices between frames and never freezes; the pushes read a grid as wide
// as their reach, so a thousand cells cost each round what their neighbours
// do, not their square.

/** A place, in CSS px of the window. */
interface Place {
  readonly x: number;
  readonly y: number;
}

/** What is laid out of a mark: its id, its radius and how many it talks with. */
interface Body {
  readonly id: string;
  readonly r: number;
  readonly degree: number;
}

/** A pull between two marks: a talking pair's, or a receptor's to a cell it fed. */
interface Spring {
  readonly a: string;
  readonly b: string;
  readonly weight: number;
}

/**
 * The window the web is laid out in: its size, whether it is a phone's, and
 * where the head's words start and end, left, right and bottom, since no
 * mark may lie under them and what opens hangs from their left edge; and,
 * where the page has measured it, how far right their ink reaches, short
 * of the line they are set in.
 */
interface Frame {
  readonly width: number;
  readonly height: number;
  readonly phone: boolean;
  readonly words: {
    readonly left: number;
    readonly right: number;
    readonly bottom: number;
    readonly inked?: number;
  };
}

/** A box, by two corners. */
interface Box {
  readonly x0: number;
  readonly y0: number;
  readonly x1: number;
  readonly y1: number;
}

/** How many rounds the pushes and pulls run, cooling. */
const ROUNDS = 520;
/** How many rounds part marks that touch. */
const APART_ROUNDS = 60;
/** How many places are tried for a mark that talks with no one. */
const SAMPLES = 90;
/** How far a push reaches, in the web's own spacing. */
const REACH = 4.5;
/** How strongly every talking mark is pulled to the middle. */
const PULL = 0.07;
/** The most steps a whole laying takes: its rounds, its stretch, its parting and the silent. */
const MOST_STEPS = ROUNDS + APART_ROUNDS + 2;

/** A seeded generator of numbers from 0 to 1, the same run for the same seed. */
function seeded(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d_2b_79_f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
  };
}

/** Orders two ids as text does, the same on every machine, which a locale's order is not. */
function inOrder(one: string, other: string): number {
  return one < other ? -1 : Number(one > other);
}

/** A seed from `ids`, whatever order they come in: the same marks give the same picture. */
function seedOf(ids: readonly string[]): number {
  let hash = 0x81_1c_9d_c5;
  for (const id of [...ids].sort(inOrder)) {
    for (let at = 0; at < id.length; at += 1) {
      hash = Math.imul(hash ^ id.charCodeAt(at), 0x01_00_01_93);
    }
    hash = Math.imul(hash ^ 0x0a, 0x01_00_01_93);
  }
  return hash | 0;
}

/** Where no mark may lie: the head's words, with room round them. */
function keepOf(frame: Frame): Box {
  return frame.phone
    ? { x0: 0, y0: 0, x1: frame.width, y1: frame.words.bottom + 14 }
    : { x0: 0, y0: 0, x1: frame.words.right + 30, y1: frame.words.bottom + 26 };
}

/**
 * The ground marks are held in: the window less its edges, the head on a phone and the foot,
 * whose line takes 56 px. A phone's ground ends 44 px higher, over the band its scale of the
 * day lies in across the window (day.css), a target's height under a finger: a desk's scale
 * stands in the edge at its left.
 */
function groundOf(frame: Frame): Box {
  const [edge, foot] = frame.phone ? [12, 56 + 44] : [30, 56];
  return {
    x0: edge,
    y0: frame.phone ? keepOf(frame).y1 : 58,
    x1: frame.width - edge,
    y1: frame.height - foot,
  };
}

/** The web's own spacing: how far apart its marks would sit were the free ground shared evenly. */
function spacingOf(frame: Frame, count: number): number {
  const [box, keep] = [groundOf(frame), keepOf(frame)];
  const head = frame.phone ? 0 : (keep.x1 - box.x0) * (keep.y1 - box.y0);
  const free = Math.max(1, (box.x1 - box.x0) * (box.y1 - box.y0) - head);
  return (frame.phone ? 0.62 : 0.74) * Math.sqrt(free / Math.max(1, count));
}

/** A mark as it is moved: its place, its force and what is laid out of it. */
interface Moving {
  readonly id: string;
  readonly r: number;
  readonly degree: number;
  x: number;
  y: number;
  fx: number;
  fy: number;
}

/** Holds `mark` inside the ground and out from under the head's words. */
function hold(mark: Moving, frame: Frame): void {
  const [box, keep] = [groundOf(frame), keepOf(frame)];
  mark.x = Math.min(box.x1 - mark.r, Math.max(box.x0 + mark.r, mark.x));
  mark.y = Math.min(box.y1 - mark.r, Math.max(box.y0 + mark.r, mark.y));
  if (!frame.phone && mark.x - mark.r < keep.x1 && mark.y - mark.r < keep.y1) {
    const right = keep.x1 - (mark.x - mark.r);
    const down = keep.y1 - (mark.y - mark.r);
    if (right < down) {
      mark.x += right;
    } else {
      mark.y += down;
    }
  }
}

/** Every pair of `marks` no further apart than `reach`, each once, read off a grid. */
function eachNear(
  marks: readonly Moving[],
  reach: number,
  touch: (one: Moving, other: Moving) => void,
): void {
  const grid = new Map<number, Moving[]>();
  // A bucket's key is its row and column, each set far from nought, so a
  // mark pushed past the window's edge for a round still has neighbours.
  const Columns = 4096;
  const Half = Columns / 2;
  for (const mark of marks) {
    const column = Math.floor(mark.x / reach) + Half;
    const row = Math.floor(mark.y / reach) + Half;
    const key = row * Columns + column;
    const held = grid.get(key);
    if (held === undefined) {
      grid.set(key, [mark]);
    } else {
      held.push(mark);
    }
  }
  // Each bucket against itself, then against the four after it, so no pair is met twice.
  const After: readonly (readonly [number, number])[] = [
    [1, 0],
    [-1, 1],
    [0, 1],
    [1, 1],
  ];
  for (const [key, held] of grid) {
    for (let i = 0; i < held.length; i += 1) {
      for (let j = i + 1; j < held.length; j += 1) {
        touch(held[i] as Moving, held[j] as Moving);
      }
    }
    for (const [across, down] of After) {
      const beside = grid.get(key + down * Columns + across);
      for (const one of beside === undefined ? [] : held) {
        for (const other of beside ?? []) {
          touch(one, other);
        }
      }
    }
  }
}

/** Adds to `one` and `other` the push each gives the other, where `reach` lets it. */
function push(one: Moving, other: Moving, spacing: number, reach: number): void {
  const dx = other.x - one.x;
  const dy = other.y - one.y;
  const d2 = dx * dx + dy * dy + 0.01;
  // A push reaches only so far, so a mark with no talk rests in open
  // ground and is not driven to the window's edge.
  if (d2 > reach * reach) {
    return;
  }
  const force = (spacing * spacing) / d2;
  one.fx -= dx * force;
  one.fy -= dy * force;
  other.fx += dx * force;
  other.fy += dy * force;
}

/** How hard a spring of `weight` pulls two marks `d` apart, by how many each talks with. */
function pullOf(d: number, weight: number, spacing: number, degrees: readonly [number, number]) {
  // A mark that talks with many holds each of them a little further off,
  // so a knot is a knot and not a blot.
  const [least, most] = [Math.min(...degrees), Math.max(...degrees)];
  return (d * weight) / (spacing * (1 + 0.16 * Math.sqrt(least) + 0.05 * Math.sqrt(most)));
}

/** Moves `mark` along its force, no further than `heat`. */
function move(mark: Moving, heat: number): void {
  const force = Math.hypot(mark.fx, mark.fy) || 1;
  const step = Math.min(force, heat);
  mark.x += (mark.fx / force) * step;
  mark.y += (mark.fy / force) * step;
}

/** Parts `one` and `other` where they touch, each by half, or `other` alone when it is `only`. */
function part(one: Moving, other: Moving, gap: number, only?: Moving): void {
  const dx = other.x - one.x;
  const dy = other.y - one.y;
  const d = Math.hypot(dx, dy) || 0.01;
  const least = one.r + other.r + gap;
  if (d >= least) {
    return;
  }
  const by = (least - d) / d / (only === undefined ? 2 : 1);
  if (only === undefined || only === other) {
    other.x += dx * by;
    other.y += dy * by;
  }
  if (only === undefined || only === one) {
    one.x -= dx * by;
    one.y -= dy * by;
  }
}

/** How far from every mark a place is as open as any, in px: further counts for nothing. */
const openOf = (frame: Frame): number => (frame.phone ? 26 : 44);

/**
 * The marks placed in `frame`, kept by the cells of a grid, so a place is
 * asked how near its nearest mark is of the few beside it. Each of ten
 * thousand marks that talk with no one tries ninety places, and each place
 * used to ask every mark placed: twenty-five seconds in which the page
 * drew no frame. A cell is as wide as the open distance and the widest
 * mark together, so any mark nearer a place than that distance lies in the
 * place's cell or one beside it, and the answer is the one every mark gave.
 */
class Placed {
  readonly #open: number;
  readonly #cell: number;
  readonly #cells = new Map<number, Moving[]>();

  /** Keeps `marks`, to which more may be added, none wider than the widest of `every`. */
  constructor(marks: readonly Moving[], frame: Frame, every: readonly Moving[] = marks) {
    this.#open = openOf(frame);
    this.#cell = this.#open + every.reduce((most, mark) => Math.max(most, mark.r), 0);
    for (const mark of marks) {
      this.add(mark);
    }
  }

  /** The key of the cell `across` and `down` from the first, each set far from nought. */
  #keyOf(across: number, down: number): number {
    return (down + 2048) * 4096 + across + 2048;
  }

  /** Adds `mark` where it now stands. */
  add(mark: Moving): void {
    const key = this.#keyOf(Math.floor(mark.x / this.#cell), Math.floor(mark.y / this.#cell));
    const held = this.#cells.get(key);
    if (held === undefined) {
      this.#cells.set(key, [mark]);
    } else {
      held.push(mark);
    }
  }

  /** How far the place at `x` and `y` is from the nearest mark's edge, the open distance at most. */
  nearest(x: number, y: number): number {
    const [across, down] = [Math.floor(x / this.#cell), Math.floor(y / this.#cell)];
    let nearest = this.#open;
    for (let row = down - 1; row <= down + 1; row += 1) {
      for (let column = across - 1; column <= across + 1; column += 1) {
        for (const other of this.#cells.get(this.#keyOf(column, row)) ?? []) {
          nearest = Math.min(nearest, Math.hypot(other.x - x, other.y - y) - other.r);
        }
      }
    }
    return nearest;
  }
}

/**
 * The best open ground for `mark` among `placed`: of `SAMPLES` places, the
 * one furthest from every mark, up to a distance past which all are open.
 */
function openGround(mark: Moving, placed: Placed, frame: Frame, random: () => number): void {
  const [box, keep] = [groundOf(frame), keepOf(frame)];
  let best = { x: (box.x0 + box.x1) / 2, y: (box.y0 + box.y1) / 2, score: -1 };
  for (let sample = 0; sample < SAMPLES; sample += 1) {
    const x = box.x0 + 6 + random() * (box.x1 - box.x0 - 12);
    const y = box.y0 + 6 + random() * (box.y1 - box.y0 - 12);
    if (x < keep.x1 + 10 && y < keep.y1 + 10) {
      continue;
    }
    const score = placed.nearest(x, y) + random() * 6;
    if (score > best.score) {
      best = { x, y, score };
    }
  }
  mark.x = best.x;
  mark.y = best.y;
}

/** The web being laid out whole, a step at a time. */
class Laying {
  readonly #frame: Frame;
  readonly #random: () => number;
  readonly #every: readonly Moving[];
  readonly #talking: Moving[];
  readonly #springs: readonly (readonly [Moving, Moving, number])[];
  readonly #spacing: number;
  #steps = 0;

  /** Starts laying `bodies` out in `frame`, pulled by `springs`. */
  constructor(bodies: readonly Body[], springs: readonly Spring[], frame: Frame) {
    const box = groundOf(frame);
    const [wide, tall] = [box.x1 - box.x0, box.y1 - box.y0];
    this.#frame = frame;
    this.#random = seeded(seedOf(bodies.map((body) => body.id)));
    this.#spacing = spacingOf(frame, bodies.length);
    const [cx, cy] = this.#middle();
    // In the order of their ids, so the order the node told them in moves nothing.
    this.#every = [...bodies]
      .sort((one, other) => inOrder(one.id, other.id))
      .map((body) => ({
        ...body,
        x: cx + (this.#random() - 0.5) * wide * 0.9,
        y: cy + (this.#random() - 0.5) * tall * 0.9,
        fx: 0,
        fy: 0,
      }));
    const byId = new Map(this.#every.map((mark) => [mark.id, mark]));
    this.#springs = [...springs]
      .sort((one, other) => inOrder(one.a + one.b, other.a + other.b))
      .flatMap((spring): (readonly [Moving, Moving, number])[] => {
        const [one, other] = [byId.get(spring.a), byId.get(spring.b)];
        return one === undefined || other === undefined ? [] : [[one, other, spring.weight]];
      });
    this.#talking = this.#every.filter((mark) => mark.degree > 0);
  }

  /** Whether the web is laid out. */
  get done(): boolean {
    return this.#steps >= MOST_STEPS;
  }

  /** Where each mark sits, once the web is laid out. */
  get places(): Map<string, Place> {
    return new Map(this.#every.map((mark) => [mark.id, { x: mark.x, y: mark.y }]));
  }

  /** Takes the next step of the laying; nothing once it is done. */
  step(): void {
    if (this.#steps < ROUNDS) {
      this.#round(this.#steps);
    } else if (this.#steps === ROUNDS) {
      this.#stretch();
    } else if (this.#steps <= ROUNDS + APART_ROUNDS) {
      this.#apart();
    } else if (this.#steps === ROUNDS + APART_ROUNDS + 1) {
      this.#silent();
    }
    this.#steps = Math.min(MOST_STEPS, this.#steps + 1);
  }

  /** The middle the web is pulled to: the ground's, a little right and down of the head. */
  #middle(): readonly [number, number] {
    const box = groundOf(this.#frame);
    const phone = this.#frame.phone;
    return [(box.x0 + box.x1) / 2 + (phone ? 0 : 50), (box.y0 + box.y1) / 2 + (phone ? 0 : 34)];
  }

  /** One round of pushes and pulls, cooler the later it comes. */
  #round(at: number): void {
    const spacing = this.#spacing;
    const reach = spacing * REACH;
    const heat = spacing * 0.9 * (1 - at / ROUNDS) ** 1.4 + 0.4;
    for (const mark of this.#talking) {
      mark.fx = 0;
      mark.fy = 0;
    }
    eachNear(this.#talking, reach, (one, other) => push(one, other, spacing, reach));
    for (const [one, other, weight] of this.#springs) {
      const dx = other.x - one.x;
      const dy = other.y - one.y;
      const pull = pullOf(Math.hypot(dx, dy) || 1, weight, spacing, [one.degree, other.degree]);
      one.fx += dx * pull;
      one.fy += dy * pull;
      other.fx -= dx * pull;
      other.fy -= dy * pull;
    }
    const box = groundOf(this.#frame);
    const wide = (box.x1 - box.x0) / (box.y1 - box.y0) > 1;
    const [cx, cy] = this.#middle();
    // The pull to the middle is weaker along the window's long side, so the web fills it.
    const [gx, gy] = wide ? [PULL * 0.4, PULL] : [PULL * 1.3, PULL * 0.22];
    for (const mark of this.#talking) {
      mark.fx += (cx - mark.x) * gx;
      mark.fy += (cy - mark.y) * gy;
      move(mark, heat);
    }
  }

  /**
   * Draws the web to the window's shape: stretched along its long side by
   * no more than a half, so a wide desk and a tall phone each get the whole
   * of it.
   */
  #stretch(): void {
    const marks = this.#talking;
    if (marks.length === 0) {
      return;
    }
    const [box, keep, phone] = [groundOf(this.#frame), keepOf(this.#frame), this.#frame.phone];
    const xs = marks.map((mark) => mark.x);
    const ys = marks.map((mark) => mark.y);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const want = phone
      ? { x0: box.x0 + 8, x1: box.x1 - 8, y0: keep.y1 + 10, y1: box.y1 - 16 }
      : { x0: box.x0 + 70, x1: box.x1 - 60, y0: box.y0 + 50, y1: box.y1 - 14 };
    const most = phone ? 1.7 : 1.5;
    // A web of one mark, or of marks in a line, has no width to stretch.
    let kx = x1 - x0 < 1 ? 1 : (want.x1 - want.x0) / (x1 - x0);
    let ky = y1 - y0 < 1 ? 1 : (want.y1 - want.y0) / (y1 - y0);
    kx = Math.min(kx, ky * most);
    ky = Math.min(ky, kx * most);
    for (const mark of marks) {
      mark.x = (want.x0 + want.x1) / 2 + (mark.x - (x0 + x1) / 2) * kx;
      mark.y = (want.y0 + want.y1) / 2 + (mark.y - (y0 + y1) / 2) * ky;
      hold(mark, this.#frame);
    }
  }

  /** One round parting the marks that touch, so each can be pointed at. */
  #apart(): void {
    const gap = this.#frame.phone ? 2 : 4;
    const widest = this.#talking.reduce((most, mark) => Math.max(most, mark.r), 0);
    eachNear(this.#talking, 2 * widest + gap, (one, other) => part(one, other, gap));
    for (const mark of this.#talking) {
      hold(mark, this.#frame);
    }
  }

  /** Rests each mark that talks with no one in the open ground the web leaves. */
  #silent(): void {
    const placed = new Placed(this.#talking, this.#frame, this.#every);
    for (const mark of this.#every) {
      if (mark.degree === 0) {
        openGround(mark, placed, this.#frame, this.#random);
        placed.add(mark);
      }
    }
  }
}

/** The web of `bodies` and `springs` laid out whole in `frame`, in one go. */
function laidOut(
  bodies: readonly Body[],
  springs: readonly Spring[],
  frame: Frame,
): Map<string, Place> {
  const laying = new Laying(bodies, springs, frame);
  while (!laying.done) {
    laying.step();
  }
  return laying.places;
}

export type { Body, Box, Frame, Moving, Place, Spring };
export {
  APART_ROUNDS,
  groundOf,
  hold,
  inOrder,
  keepOf,
  Laying,
  laidOut,
  MOST_STEPS,
  move,
  openGround,
  Placed,
  part,
  pullOf,
  push,
  REACH,
  seeded,
  seedOf,
  spacingOf,
};

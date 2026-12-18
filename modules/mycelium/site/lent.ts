// The places lent to the marks of another moment that the web holds none
// for: the cells that have ended since. A busy day ends several hundred of
// them, most of which talked with the few cells most of the talk passes
// through, and the web as it stands now has left no room there: settled by
// the middle of who each talked with, as a cell that comes now is
// (kept.ts), they lay over the marks in the web's middle and over each
// other, a hundred and more at any moment of a day of eight hundred.
//
// So each is lent the nearest ground to that middle that is clear: of every
// mark the web holds, which stands where it stood, and of every other lent
// a place that stood while it did. Two that never stood at the same moment
// are never drawn together, so one may be lent the ground the other had,
// and the ground about the web's middle is lent many times over a day
// rather than once. It keeps twice as far from every mark as the marks
// laid out part by, so what is lent reads as the web's open edge does and
// not as more of its packed middle: on the day measured the marks of a
// moment six hours back then stood as far from their nearest as now's do.
// One that talked with no mark placed rests in open ground, as a mark that
// talks with no one does.

import {
  type Body,
  type Frame,
  groundOf,
  hold,
  inOrder,
  type Moving,
  openGround,
  type Place,
  Placed,
  type Spring,
  seeded,
  seedOf,
} from "./layout.ts";
import type { Lived } from "./talked.ts";

/** How far a mark lent a place keeps from every mark's edge, in px: twice what marks part by. */
const gapOf = (frame: Frame): number => (frame.phone ? 4 : 8);

/** A mark standing on the ground, and when it stood: throughout, where nothing says. */
interface Standing {
  readonly x: number;
  readonly y: number;
  readonly r: number;
  readonly stood: Lived | undefined;
}

/** Whether two marks were ever drawn together: both stood at one moment, as past.ts reads one. */
function met(one: Lived | undefined, other: Lived | undefined): boolean {
  return one === undefined || other === undefined || (one.from < other.to && other.from < one.to);
}

/**
 * The marks standing on the ground, kept by the cells of a grid as wide as
 * the widest two and their gap together, so whatever a place must be clear
 * of lies in its cell or one beside it.
 */
class Ground {
  readonly #cell: number;
  readonly #gap: number;
  readonly #cells = new Map<number, Standing[]>();

  /** A ground whose marks keep `gap` apart, none wider than `widest`. */
  constructor(widest: number, gap: number) {
    [this.#cell, this.#gap] = [2 * widest + gap, gap];
  }

  /** The key of the cell `across` and `down` from the first, each set far from nought. */
  #keyOf(across: number, down: number): number {
    return (down + 2048) * 4096 + across + 2048;
  }

  /** Stands `mark` on the ground. */
  add(mark: Standing): void {
    const key = this.#keyOf(Math.floor(mark.x / this.#cell), Math.floor(mark.y / this.#cell));
    const held = this.#cells.get(key);
    if (held === undefined) {
      this.#cells.set(key, [mark]);
    } else {
      held.push(mark);
    }
  }

  /**
   * Whether a mark of radius `r` that stood as `stood` says would stand at `x` and `y`
   * clear of every mark it was ever drawn with. It is asked of a thousand places for one
   * mark, so it makes nothing.
   */
  clear(x: number, y: number, r: number, stood: Lived | undefined): boolean {
    const across = Math.floor(x / this.#cell);
    const down = Math.floor(y / this.#cell);
    for (let row = down - 1; row <= down + 1; row += 1) {
      for (let column = across - 1; column <= across + 1; column += 1) {
        const held = this.#cells.get(this.#keyOf(column, row));
        if (held === undefined) {
          continue;
        }
        for (const other of held) {
          const dx = other.x - x;
          const dy = other.y - y;
          const least = other.r + r + this.#gap;
          if (dx * dx + dy * dy < least * least && met(other.stood, stood)) {
            return false;
          }
        }
      }
    }
    return true;
  }
}

/** `body` as a mark to move, at no place yet. */
const moving = (body: Body): Moving => ({ ...body, x: 0, y: 0, fx: 0, fy: 0 });

/** The marks to give places: who talks with whom among them, and when each stood. */
interface Marks {
  readonly bodies: readonly Body[];
  readonly springs: readonly Spring[];
  /** When each mark that stood only a while did; one it says nothing of stood throughout. */
  readonly stood: ReadonlyMap<string, Lived>;
}

/**
 * The places of `marks` given the `places` held so far, a mark lent one
 * at a step: each mark with a place keeps it, and each without is lent the
 * clear ground nearest the middle of those it talks with, those that talk
 * with a mark placed before those that don't, in the order of their ids.
 * A day's eight hundred cost about a tenth of a second between them, so
 * whoever lends steps between frames.
 */
class Lending {
  readonly places = new Map<string, Place>();
  readonly #ground: Ground;
  readonly #open: Placed;
  readonly #waiting: Body[] = [];
  readonly #pulls = new Map<string, (readonly [string, number])[]>();
  readonly #stood: ReadonlyMap<string, Lived>;
  readonly #frame: Frame;

  constructor(places: ReadonlyMap<string, Place>, marks: Marks, frame: Frame) {
    const { bodies, springs, stood } = marks;
    [this.#stood, this.#frame] = [stood, frame];
    const widest = bodies.reduce((most, body) => Math.max(most, body.r), 0);
    this.#ground = new Ground(widest, gapOf(frame));
    const placed: Moving[] = [];
    for (const body of bodies) {
      const place = places.get(body.id);
      if (place === undefined) {
        this.#waiting.push(body);
      } else {
        this.places.set(body.id, place);
        this.#ground.add({ ...place, r: body.r, stood: stood.get(body.id) });
        placed.push({ ...body, ...place, fx: 0, fy: 0 });
      }
    }
    this.#open = new Placed(placed, frame, [...placed, ...this.#waiting.map(moving)]);
    this.#waiting.sort((one, other) => inOrder(one.id, other.id));
    const waits = new Set(this.#waiting.map((body) => body.id));
    for (const { a, b, weight } of springs) {
      for (const [one, other] of [
        [a, b],
        [b, a],
      ] as const) {
        if (waits.has(one)) {
          this.#pulls.set(one, [...(this.#pulls.get(one) ?? []), [other, weight]]);
        }
      }
    }
  }

  /** Whether every mark has its place. */
  get done(): boolean {
    return this.#waiting.length === 0;
  }

  /** Lends the next mark a place: the first that talks with a mark placed, else the first. */
  step(): void {
    const next = this.#waiting.findIndex((waiting) =>
      (this.#pulls.get(waiting.id) ?? []).some(([other]) => this.places.has(other)),
    );
    const [body] = this.#waiting.splice(Math.max(0, next), 1);
    if (body === undefined) {
      return;
    }
    const random = seeded(seedOf([body.id]));
    const place = this.#near(this.#middle(body, random), body, random);
    this.places.set(body.id, place);
    this.#ground.add({ ...place, r: body.r, stood: this.#stood.get(body.id) });
    this.#open.add({ ...body, ...place, fx: 0, fy: 0 });
  }

  /** Where `body` would stand had the web room: the middle of those it talks with, else open ground. */
  #middle(body: Body, random: () => number): Place {
    let [x, y, weight] = [0, 0, 0];
    for (const [other, each] of this.#pulls.get(body.id) ?? []) {
      const place = this.places.get(other);
      if (place !== undefined) {
        [x, y, weight] = [x + place.x * each, y + place.y * each, weight + each];
      }
    }
    if (weight > 0) {
      return { x: x / weight, y: y / weight };
    }
    const mark = moving(body);
    openGround(mark, this.#open, this.#frame, random);
    return { x: mark.x, y: mark.y };
  }

  /**
   * The clear ground nearest `middle` for `body`: `middle` itself where it is clear, else
   * the first clear place on the rings about it, each a step wider than the last and
   * walked from a turn of the mark's own; and `middle`, held to the ground, where the
   * whole window has none.
   */
  #near(middle: Place, body: Body, random: () => number): Place {
    const stood = this.#stood.get(body.id);
    const step = body.r + gapOf(this.#frame);
    const box = groundOf(this.#frame);
    const furthest = Math.hypot(box.x1 - box.x0, box.y1 - box.y0);
    const turn = random() * 2 * Math.PI;
    const mark = moving(body);
    for (let out = 0; out <= furthest; out += step) {
      const stops = Math.max(1, Math.ceil((2 * Math.PI * out) / step));
      for (let stop = 0; stop < stops; stop += 1) {
        const angle = turn + (stop / stops) * 2 * Math.PI;
        const x = middle.x + out * Math.cos(angle);
        const y = middle.y + out * Math.sin(angle);
        if (this.#ground.clear(x, y, body.r, stood)) {
          [mark.x, mark.y] = [x, y];
          hold(mark, this.#frame);
          // A place the ground would move the mark from is no place in it.
          if (mark.x === x && mark.y === y) {
            return { x, y };
          }
        }
      }
    }
    [mark.x, mark.y] = [middle.x, middle.y];
    hold(mark, this.#frame);
    return { x: mark.x, y: mark.y };
  }
}

export { Lending };

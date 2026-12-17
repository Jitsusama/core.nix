// The places the web keeps once it is laid out: every mark placed stays
// where it is, one that comes is settled alone among the rest, by its talk
// where it talks with a mark placed and else in the best open ground, one
// that ends frees its place, and a window resized keeps the picture. The
// pushes and pulls are the whole laying's own (layout.ts).

import {
  APART_ROUNDS,
  type Body,
  type Frame,
  groundOf,
  hold,
  inOrder,
  type Moving,
  move,
  openGround,
  type Place,
  Placed,
  part,
  pullOf,
  push,
  REACH,
  type Spring,
  seeded,
  seedOf,
  spacingOf,
} from "./layout.ts";

/** How many rounds settle one mark that comes among the rest. */
const COMER_ROUNDS = 120;

/**
 * Settles `comer` alone among `placed`, none of which moves: by its talk
 * where it talks with a mark placed, from the middle of those it talks
 * with, pushed and pulled as the whole web was and then parted from any it
 * touches; else in the best open ground.
 */
function settle(
  comer: Body,
  springs: readonly Spring[],
  placed: readonly Moving[],
  frame: Frame,
): Place {
  const random = seeded(seedOf([comer.id]));
  const byId = new Map(placed.map((each) => [each.id, each]));
  const mark: Moving = { ...comer, x: 0, y: 0, fx: 0, fy: 0 };
  const pulls = springs.flatMap((spring): (readonly [Moving, number])[] => {
    const other = spring.a === comer.id ? spring.b : spring.a;
    const held = spring.a === comer.id || spring.b === comer.id ? byId.get(other) : undefined;
    return held === undefined ? [] : [[held, spring.weight]];
  });
  if (pulls.length === 0) {
    openGround(mark, new Placed(placed, frame), frame, random);
    return { x: mark.x, y: mark.y };
  }
  const spacing = spacingOf(frame, placed.length + 1);
  const reach = spacing * REACH;
  const weight = pulls.reduce((sum, [, each]) => sum + each, 0);
  mark.x = pulls.reduce((sum, [other, each]) => sum + other.x * each, 0) / weight;
  mark.y = pulls.reduce((sum, [other, each]) => sum + other.y * each, 0) / weight;
  mark.x += (random() - 0.5) * spacing;
  mark.y += (random() - 0.5) * spacing;
  for (let round = 0; round < COMER_ROUNDS; round += 1) {
    mark.fx = 0;
    mark.fy = 0;
    for (const other of placed) {
      // Only the comer's own force is kept: what it would give the rest moves none of them.
      push(mark, { ...other, fx: 0, fy: 0 }, spacing, reach);
    }
    for (const [other, each] of pulls) {
      const dx = other.x - mark.x;
      const dy = other.y - mark.y;
      const pull = pullOf(Math.hypot(dx, dy) || 1, each, spacing, [mark.degree, other.degree]);
      mark.fx += dx * pull;
      mark.fy += dy * pull;
    }
    move(mark, spacing * 0.9 * (1 - round / COMER_ROUNDS) ** 1.4 + 0.4);
  }
  const gap = frame.phone ? 2 : 4;
  for (let round = 0; round < APART_ROUNDS; round += 1) {
    for (const other of placed) {
      part(other, mark, gap, mark);
    }
    hold(mark, frame);
  }
  return { x: mark.x, y: mark.y };
}

/**
 * The places of `bodies` given the `places` kept so far, settled a comer
 * at a step: each mark placed keeps its place, one that has gone frees its
 * own, and each that has come is settled alone among the rest, in the
 * order of their ids. Several hundred that come at once, as the cells
 * ended over a day do, cost about a second between them, so whoever
 * settles them steps between frames.
 */
class Comers {
  readonly places = new Map<string, Place>();
  readonly #placed: Moving[] = [];
  readonly #comers: Body[] = [];
  readonly #springs: readonly Spring[];
  readonly #frame: Frame;
  #settled = 0;

  constructor(
    places: ReadonlyMap<string, Place>,
    bodies: readonly Body[],
    springs: readonly Spring[],
    frame: Frame,
  ) {
    [this.#springs, this.#frame] = [springs, frame];
    for (const body of bodies) {
      const place = places.get(body.id);
      if (place === undefined) {
        this.#comers.push(body);
      } else {
        this.places.set(body.id, place);
        this.#placed.push({ ...body, ...place, fx: 0, fy: 0 });
      }
    }
    this.#comers.sort((one, other) => inOrder(one.id, other.id));
  }

  /** Whether every comer has its place. */
  get done(): boolean {
    return this.#settled >= this.#comers.length;
  }

  /** Settles the next comer among the marks placed and the comers settled before it. */
  step(): void {
    const comer = this.#comers[this.#settled];
    if (comer !== undefined) {
      const place = settle(comer, this.#springs, this.#placed, this.#frame);
      this.places.set(comer.id, place);
      this.#placed.push({ ...comer, ...place, fx: 0, fy: 0 });
      this.#settled += 1;
    }
  }
}

/** The places of `bodies` given the `places` kept so far, every comer settled at once. */
function withComers(
  places: ReadonlyMap<string, Place>,
  bodies: readonly Body[],
  springs: readonly Spring[],
  frame: Frame,
): Map<string, Place> {
  const comers = new Comers(places, bodies, springs, frame);
  while (!comers.done) {
    comers.step();
  }
  return comers.places;
}

/**
 * The `places` laid out in the window `from`, as they fall in the window
 * `to`: each keeps its share of the ground across and down, so a window
 * resized keeps the picture, and is held inside the new ground.
 */
function refitted(
  places: ReadonlyMap<string, Place>,
  bodies: readonly Body[],
  from: Frame,
  to: Frame,
): Map<string, Place> {
  const [was, now] = [groundOf(from), groundOf(to)];
  const next = new Map<string, Place>();
  for (const body of bodies) {
    const place = places.get(body.id);
    if (place === undefined) {
      continue;
    }
    const mark: Moving = {
      ...body,
      x: now.x0 + ((place.x - was.x0) / (was.x1 - was.x0)) * (now.x1 - now.x0),
      y: now.y0 + ((place.y - was.y0) / (was.y1 - was.y0)) * (now.y1 - now.y0),
      fx: 0,
      fy: 0,
    };
    hold(mark, to);
    next.set(body.id, { x: mark.x, y: mark.y });
  }
  return next;
}

export { Comers, refitted, withComers };

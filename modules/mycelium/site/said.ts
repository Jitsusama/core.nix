// Which names the map says, and where each stands. A name stands only
// beside the cell the keys are on, each cell that needs him or is stuck, and
// the busiest others; every other cell is a mark until he goes in. Each name
// is tried at 24 spots round its mark and takes the one where the least
// already lies: no mark, no heavy line and no other name. One that finds no
// clear spot is not said until the keys are on its cell, so no name lies
// over another.

import type { Box, Frame } from "./layout.ts";
import { groundOf, keepOf } from "./layout.ts";
import type { Point } from "./lines.ts";
import type { Web } from "./web.ts";

/** How many of the busiest other cells a desk's window names. */
const BUSIEST = 8;
/** How many names a phone says in all, the cursor's among them, and how many of an opened cell's neighbours. */
const PHONE_NAMES = 3;
/** How many of an opened cell's neighbours a desk's window names. */
const NEIGHBOURS = 12;
/** What a spot costs once a name lies over another: past it, a name is not said. */
const OVER_A_NAME = 8000;
/** The cost past which a name other than the cursor's is not said. */
const UNCLEAR = 7000;
/** What a spot costs that lies outside the ground, under the head or under an opened outline. */
const NOWHERE = 1e6;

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
}

/** A name placed: where its words start, on their baseline, and the box they take. */
interface Named {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  readonly box: Box;
  /** Which of its spots it took, so it can keep it. */
  readonly spot: number;
}

/** A mark as a name must keep clear of it: where it is on screen, and how large it is. */
interface Obstacle {
  readonly at: Point;
  /** Its radius on screen, and at the map's own size, which weighs what lying over it costs. */
  readonly r: number;
  readonly own: number;
}

/** What names are placed among. */
interface Among {
  readonly frame: Frame;
  readonly marks: readonly Obstacle[];
  /** Points along the heavy lines and the makings, which a name avoids. */
  readonly samples: readonly Point[];
  /** Where an opened cell's outline hangs, which no name may lie under. */
  readonly room: Box | null;
}

/** The cells named at rest beside the cursor's: those that need him or are stuck, and the busiest. */
interface Chosen {
  /** Named in the page's text ink: each that needs him, then each stuck. */
  readonly urgent: readonly string[];
  /** Named quietly: the busiest others. */
  readonly minor: readonly string[];
}

/** The marks of `web` with a name, the busiest first, ties broken by id so the order holds. */
function busiest(web: Web, among: Iterable<string>): string[] {
  return [...among]
    .filter((id) => web.marks.get(id)?.cell !== null && web.marks.has(id))
    .sort((one, other) => {
      const by = (web.marks.get(other)?.degree ?? 0) - (web.marks.get(one)?.degree ?? 0);
      return by || (one < other ? -1 : 1);
    });
}

/**
 * The cells the map names at rest beside the cursor's own, which is named
 * wherever the keys are: each that needs him and each stuck, and on a desk
 * the eight busiest others. A phone names two, so three with the cursor's.
 */
function chosen(web: Web, phone: boolean, cursor: string | null = null): Chosen {
  const standing = (which: string): string[] =>
    [...web.marks.values()]
      .filter((mark) => mark.cell?.standing === which && !mark.cell.receptor)
      .map((mark) => mark.id);
  const urgent = [...standing("asks"), ...standing("stuck")];
  if (phone) {
    // A phone has room for so few that the cursor's own is never one of the two.
    return { urgent: urgent.filter((id) => id !== cursor).slice(0, PHONE_NAMES - 1), minor: [] };
  }
  const rest = [...web.marks.keys()].filter((id) => !urgent.includes(id));
  return { urgent, minor: busiest(web, rest).slice(0, BUSIEST) };
}

/** The neighbours of an opened cell the map names, the busiest first, `opened` left out. */
function neighbours(web: Web, near: ReadonlySet<string>, opened: string, phone: boolean): string[] {
  const others = [...near].filter((id) => id !== opened);
  return busiest(web, others).slice(0, phone ? PHONE_NAMES : NEIGHBOURS);
}

/** The 24 spots a name is tried at, each with the box its words take there. */
function spotsOf(naming: Naming, phone: boolean): { x: number; y: number; box: Box }[] {
  const [gx, gy] = naming.at;
  const w = naming.width;
  const h = phone ? 13 : 15;
  // The sprig before the cursor's name, and the line of facts under it.
  const lead = naming.here ? 26 : 0;
  const under = naming.sub > 0 ? 17 : 0;
  let clear = 1;
  if (naming.here) {
    clear = 9;
  } else if (naming.ringed) {
    clear = 5;
  }
  const spots: { x: number; y: number; box: Box }[] = [];
  for (const margin of phone ? [3, 9, 16] : [4, 10, 18]) {
    const d = naming.r + clear + margin;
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

/** Whether two boxes lie over each other, or nearer than a name keeps from a name. */
function crowds(one: Box, other: Box): boolean {
  const across = Math.min(one.x1, other.x1) - Math.max(one.x0, other.x0);
  const down = Math.min(one.y1, other.y1) - Math.max(one.y0, other.y0);
  return across > -6 && down > -3;
}

/** What it costs a name to take `box`: what already lies there, by how much it matters. */
function costOf(box: Box, among: Among, placed: readonly Named[]): number {
  const [ground, keep, phone] = [groundOf(among.frame), keepOf(among.frame), among.frame.phone];
  let cost = 0;
  const outside =
    box.x0 < ground.x0 - 4 ||
    box.x1 > ground.x1 + 4 ||
    box.y0 < ground.y0 - 6 ||
    box.y1 > ground.y1 + 6;
  if (outside || (box.x0 < keep.x1 && box.y0 < keep.y1)) {
    cost += NOWHERE;
  }
  const { room } = among;
  if (room && box.x1 > room.x0 && box.x0 < room.x1 && box.y1 > room.y0 && box.y0 < room.y1) {
    cost += NOWHERE;
  }
  for (const mark of among.marks) {
    const [x, y] = mark.at;
    const r = mark.r + 2;
    if (x + r > box.x0 && x - r < box.x1 && y + r > box.y0 && y - r < box.y1) {
      cost += phone ? 30 + mark.own * 30 : 260 + mark.own * 60;
    }
  }
  for (const [x, y] of among.samples) {
    if (x > box.x0 - 2 && x < box.x1 + 2 && y > box.y0 - 1 && y < box.y1 + 1) {
      cost += 60;
    }
  }
  for (const other of placed) {
    if (crowds(box, other.box)) {
      const across = Math.min(box.x1, other.box.x1) - Math.max(box.x0, other.box.x0);
      const down = Math.min(box.y1, other.box.y1) - Math.max(box.y0, other.box.y0);
      cost += OVER_A_NAME + (across + 6) * (down + 3);
    }
  }
  return cost;
}

/**
 * Where `naming` stands among what is `placed`: the spot of its 24 that
 * costs least, a further one costing a little more than a nearer; the spot
 * it `kept` last time while that still stands clear, so a name doesn't hop
 * as lines thicken; and nowhere when even its best is not clear. The
 * cursor's own name is said wherever it fits the ground at all.
 */
function place(
  naming: Naming,
  among: Among,
  placed: readonly Named[],
  kept?: number,
): Named | undefined {
  const phone = among.frame.phone;
  const most = naming.here ? NOWHERE : UNCLEAR;
  const spots = spotsOf(naming, phone);
  let best: { spot: number; cost: number } | undefined;
  for (const [spot, { box }] of spots.entries()) {
    const cost = costOf(box, among, placed) + Math.floor(spot / 8) * (phone ? 500 : 120);
    if (spot === kept && cost < most) {
      best = { spot, cost };
      break;
    }
    if (best === undefined || cost < best.cost) {
      best = { spot, cost };
    }
  }
  const taken = best === undefined ? undefined : spots[best.spot];
  if (best === undefined || taken === undefined || best.cost >= most) {
    return undefined;
  }
  return { id: naming.id, x: taken.x, y: taken.y, box: taken.box, spot: best.spot };
}

/**
 * Each of `namings` placed among `among`, in their order, each keeping
 * clear of those before it; one with no clear spot is left out.
 */
function placedAll(
  namings: readonly Naming[],
  among: Among,
  kept: ReadonlyMap<string, number> = new Map(),
): Named[] {
  const placed: Named[] = [];
  for (const naming of namings) {
    const named = place(naming, among, placed, kept.get(naming.id));
    if (named !== undefined) {
      placed.push(named);
    }
  }
  return placed;
}

/**
 * The cursor's name placed over the names already standing, and which of
 * those give way to it: its own where it had one, and each it would crowd.
 * The standing names never move for the cursor, so only its own name comes
 * and goes as the keys walk.
 */
function cursorOver(
  naming: Naming,
  among: Among,
  standing: readonly Named[],
): { named: Named | undefined; hidden: Set<string> } {
  const others = standing.filter((each) => each.id !== naming.id);
  const named = place(naming, among, others);
  const hidden = new Set(standing.filter((each) => each.id === naming.id).map((each) => each.id));
  if (named !== undefined) {
    for (const other of others.filter((each) => crowds(named.box, each.box))) {
      hidden.add(other.id);
    }
  }
  return { named, hidden };
}

export type { Among, Chosen, Named, Naming, Obstacle };
export { busiest, chosen, cursorOver, neighbours, place, placedAll };

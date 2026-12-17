// A bud on a cell just made: a new cell is a new tip of the mycelium, so
// for its first ten minutes its mark grows one, a short curved hypha out of
// its lower right edge that ends round. So a cell that has just come into
// the web is seen at a glance, as long as a feeding's line stays up, and
// the bud falls on time with nothing else moving.
//
// A cell's own record says when it began (its `since`); nothing more is
// asked of the node for it. What a mark wears past its rings, this bud and
// the cap of work landed today (landed.ts), is gathered here for the
// stage to draw.

import { type Fields, text } from "../../local-sites/kit/records.ts";
import { capOf } from "./landed.ts";
import type { Mark, Web } from "./web.ts";
import { age } from "./when.ts";

/** How wide a receptor's square is drawn, by its mark's size. */
const SQUARE_SIDE = 1.7;

/** How long a cell is just made: ten minutes, as long as a feeding's line is drawn. */
const BUD_MS = 600_000;

/**
 * How far ahead of the page's clock a cell may say it began and still be
 * just made: a minute, for clocks a little apart. One further ahead would
 * keep its bud past its ten minutes.
 */
const BUD_AHEAD_MS = 60_000;

/** When `since` says a cell began, where it says a time at all. */
const begun = (since: string | null | undefined): number => Date.parse(since ?? "");

/** Whether a cell that began at `since` is just made at `at`. */
function budded(since: string | null | undefined, at: string): boolean {
  const old = Date.parse(at) - begun(since);
  return old < BUD_MS && old > -BUD_AHEAD_MS;
}

/** When the first bud among `cells` falls at `at`, its cell's ten minutes ended, if one stands. */
function budsFallOf(cells: readonly Fields[], at: string): number | undefined {
  const falls = cells
    .map((cell) => text(cell, "since"))
    .filter((since) => budded(since, at))
    .map((since) => begun(since) + BUD_MS);
  return falls.length > 0 ? Math.min(...falls) : undefined;
}

/** A bud as drawn on a mark: its hypha's path, and its round tip's, about the mark's middle. */
interface Bud {
  readonly stem: string;
  readonly tip: string;
}

/** Which way a bud grows from its mark: down and to the right, clear of the cap above. */
const BUD_SLANT = (40 * Math.PI) / 180;
/** How far past the mark's edge a bud's tip reaches, in px. */
const BUD_REACH = 12.5;
/** How far its curve bends from the straight, either side of its slant, in radians. */
const BUD_BEND = 0.35;
const BUD_SWING = 0.25;
/** How large the round of its tip is, in px. */
const BUD_TIP = 1.9;

/**
 * The bud on a mark whose edge stands `edge` from its middle, along the
 * slant it grows: from that edge, bending first one way and then the other
 * as a growing hypha does, to a round tip. It is as long on a small mark
 * as on a large one, so a small mark's is never lost.
 */
function budOf(edge: number): Bud {
  const along = (out: number, turn: number): [number, number] => [
    out * Math.cos(BUD_SLANT + turn),
    out * Math.sin(BUD_SLANT + turn),
  ];
  const at = (n: number): string => n.toFixed(2);
  const [x0, y0] = along(edge, 0);
  const [cx, cy] = along(edge + BUD_REACH / 2, -BUD_BEND);
  const [x1, y1] = along(edge + BUD_REACH, BUD_SWING);
  const t = BUD_TIP;
  return {
    stem: `M${at(x0)} ${at(y0)}Q${at(cx)} ${at(cy)} ${at(x1)} ${at(y1)}`,
    tip: `M${at(x1 - t)} ${at(y1)}a${t} ${t} 0 1 0 ${at(2 * t)} 0a${t} ${t} 0 1 0 ${at(-2 * t)} 0Z`,
  };
}

/** One thing a mark wears past its rings: the class it is drawn in, and its path. */
interface Worn {
  readonly name: "cap" | "bud" | "bud-tip";
  readonly d: string;
}

/**
 * What a mark of size `r` wears past the rings it may wear, which stand
 * out as far as `ring`: a cap above where it landed work today, a bud
 * below where it was just made. Each stands clear of every ring, so none
 * comes and goes under it; a receptor's bud grows from its square's corner.
 */
function wornOf(mark: Mark, r: number, ring: number): Worn[] {
  const worn: Worn[] = mark.landed === undefined ? [] : [{ name: "cap", d: capOf(r, ring).d }];
  if (mark.budded === true) {
    const { stem, tip } = budOf(mark.drawn === "receptor" ? (r * SQUARE_SIDE) / Math.SQRT2 : r);
    worn.push({ name: "bud", d: stem }, { name: "bud-tip", d: tip });
  }
  return worn;
}

/**
 * That the cell at `mark` was just made, and how long ago, where it wears
 * a bud and no line says already who made it and when: the bud in words.
 */
function budFact(web: Web, mark: Mark): string[] {
  if (mark.budded !== true || web.makings.some((each) => each.cell === mark.id)) {
    return [];
  }
  const began = age(mark.cell?.since ?? null, web.at);
  return [began === "" ? "just made" : `just made, ${began} ago`];
}

export type { Bud, Worn };
export { BUD_AHEAD_MS, BUD_MS, budded, budFact, budOf, budsFallOf, SQUARE_SIDE, wornOf };

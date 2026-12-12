// What the map draws of the web as it stands: where each mark falls on
// screen in the view, the lines between them with their weights, and the
// names asked for. Decided from the web, its places and the view alone,
// apart from the page that then draws it, so each can be tried alone.

import type { Box, Frame, Place } from "./layout.ts";
import { bowed, type Line, type Point, quadAt, straight } from "./lines.ts";
import { cut } from "./names.ts";
import { saysOf } from "./opened.ts";
import { samples, type Stroke } from "./paint.ts";
import { busiest, chosen, neighbours } from "./said.ts";
import { onScreen, seen, type View } from "./view.ts";
import type { Reached } from "./walk.ts";
import { type Mark, nearOf, radiusOf, type Web, widthOf } from "./web.ts";
import { plural, STANDING_WORD } from "./words.ts";

/** What the map is asked to draw. */
interface Scene {
  readonly web: Web;
  readonly places: ReadonlyMap<string, Place>;
  readonly frame: Frame;
  readonly view: View;
  /** The cell opened, if one is. */
  readonly open: string | null;
  /** The cell the keys are on. */
  readonly cursor: string | null;
  /** The marks a find has found, or none while nothing is being found. */
  readonly found: ReadonlySet<string> | null;
  /** Whether the view has come to rest: while it glides, no name or outline is drawn. */
  readonly settled: boolean;
}

/** A mark as it falls on screen: its middle, its radius there and at the map's own size. */
interface Shown {
  readonly mark: Mark;
  readonly x: number;
  readonly y: number;
  readonly r: number;
  readonly own: number;
  /** Whether it steps back: not among an opened cell's own, or not found. */
  readonly recedes: boolean;
}

/** How bright what recedes is drawn beside what doesn't: talk, and everything else. */
const RECEDED_TALK = 0.22;
const RECEDED = 0.3;
/** How many parts of a px a mark's place is written to. */
const TENTHS = 10;
/** How far a making bends off the straight, of its length. */
const BEND = 0.16;
/** How strong a pair must be for a name to keep off its line. */
const HEAVY = 0.62;
/** How far apart the points a name avoids are taken along a heavy line, in px. */
const SAMPLE_PX = 14;
/** How many names a find shows. */
const FOUND_NAMES = 12;
/** How many letters of what a cell says follow how many it talks with, under its name. */
const SUB_SAYS = 14;

/** Each mark of `scene` that has a place, as it falls on screen. */
function shownOf(scene: Scene): Map<string, Shown> {
  const { web, places, view, frame, open, found } = scene;
  const near = open === null ? null : nearOf(web, open);
  const shown = new Map<string, Shown>();
  for (const mark of web.marks.values()) {
    const place = places.get(mark.id);
    if (place === undefined) {
      continue;
    }
    const own = radiusOf(mark, frame.phone);
    const at = onScreen(place, view);
    shown.set(mark.id, {
      mark,
      // To the tenth of a px the page writes it at, so the keys walk the marks as drawn.
      x: Math.round(at.x * TENTHS) / TENTHS,
      y: Math.round(at.y * TENTHS) / TENTHS,
      // A receptor's square keeps its size as the map goes in; a cell grows with the view.
      r: mark.drawn === "receptor" ? own : own * Math.sqrt(view.z),
      own,
      recedes: near === null ? found !== null && !found.has(mark.id) : !near.has(mark.id),
    });
  }
  return shown;
}

/**
 * The marks of `shown` as the keys walk them: every mark at rest, an opened
 * cell's own while one is open, each said unseen where a person can't see
 * it, off the window or under `cleared`, the ground cleared under the
 * opened cell's outline and the head; and the mark the keys are on, which
 * they walk from though it fell back, and never to.
 */
function walkedOf(
  scene: Scene,
  shown: ReadonlyMap<string, Shown>,
  cleared: readonly Box[],
): Reached[] {
  const walked: Reached[] = [];
  for (const each of shown.values()) {
    const own = scene.open === null || !each.recedes;
    if (own || each.mark.id === scene.cursor) {
      const { x, y } = each;
      const unseen = !(own && seen({ x, y }, scene.frame, cleared));
      walked.push(unseen ? { id: each.mark.id, x, y, unseen } : { id: each.mark.id, x, y });
    }
  }
  return walked;
}

/** The lines of a scene, as painted, and the points along them a name avoids. */
interface Lines {
  readonly strokes: readonly Stroke[];
  /** Points along the heavy lines and the makings, the same wherever the keys are. */
  readonly heavy: readonly Point[];
  /** Points along the lit lines: the opened cell's own, else the cursor's. */
  readonly lit: readonly Point[];
}

/** The lines of `scene` between the marks `shown`, the lightest first and the lit last. */
function linesOf(scene: Scene, shown: ReadonlyMap<string, Shown>): Lines {
  const { web, frame, open, cursor } = scene;
  const lit = open ?? cursor;
  const stepped = open !== null || scene.found !== null;
  const between = (a: string, b: string): readonly [Point, Point] | undefined => {
    const [p, q] = [shown.get(a), shown.get(b)];
    return p === undefined || q === undefined
      ? undefined
      : [
          [p.x, p.y],
          [q.x, q.y],
        ];
  };
  // What steps back while a cell is open or a name is being found: every line
  // but the lit ones, and those between two marks that haven't stepped back.
  const back = (a: string, b: string): boolean =>
    stepped &&
    ((shown.get(a)?.recedes ?? true) || (shown.get(b)?.recedes ?? true) || open !== null);
  const under: Stroke[] = [];
  const over: Stroke[] = [];
  const heavy: Point[] = [];
  const mine: Point[] = [];
  for (const pair of web.pairs) {
    const ends = between(pair.a, pair.b);
    if (ends === undefined) {
      continue;
    }
    const line = straight(...ends);
    const width = widthOf(pair.share, frame.phone);
    if (pair.a === lit || pair.b === lit) {
      const wide = open === null ? width : width * 1.5;
      over.push({ line, width: wide, alpha: Math.max(0.75, pair.fresh), ink: "tint" });
      mine.push(...samples(line, SAMPLE_PX));
    } else {
      const faded = back(pair.a, pair.b) ? RECEDED_TALK : 1;
      under.push({ line, width, alpha: pair.fresh * faded, ink: "talk" });
      if (pair.share > HEAVY) {
        heavy.push(...samples(line, SAMPLE_PX));
      }
    }
  }
  for (const want of web.wants) {
    const ends = between(want.receptor, want.cell);
    if (ends !== undefined) {
      const faded = back(want.receptor, want.cell) ? RECEDED_TALK : 1;
      under.push({
        line: straight(...ends),
        width: 0.8,
        alpha: 0.8 * faded,
        ink: "talk",
        dotted: true,
      });
    }
  }
  for (const [at, making] of web.makings.entries()) {
    const ends = between(making.by, making.cell);
    if (ends === undefined) {
      continue;
    }
    const line: Line = bowed(...ends, at % 2 === 1 ? BEND : -BEND);
    const own = making.by === lit || making.cell === lit;
    const faded = !own && back(making.by, making.cell) ? RECEDED : 1;
    (own ? over : under).push({
      line,
      width: frame.phone ? 1.1 : 1.5,
      alpha: 0.9 * faded,
      ink: "gold",
    });
    for (let along = 1; along < 10; along += 1) {
      heavy.push(quadAt(line, along / 10));
    }
  }
  return { strokes: [...under, ...over], heavy, lit: mine };
}

/** A name asked for: whose, its words, its note, and how it is drawn. */
interface Asked {
  readonly id: string;
  readonly words: string;
  /** What follows its name: that it needs him, or is stuck. */
  readonly note: "needs you" | "stuck" | "";
  /** Whether it is drawn quietly, as the busiest others and an opened cell's neighbours are. */
  readonly minor: boolean;
}

/** What follows a cell's name on the map. */
function noteOf(mark: Mark): Asked["note"] {
  if (mark.cell?.standing === "asks") {
    return "needs you";
  }
  return mark.cell?.standing === "stuck" ? "stuck" : "";
}

/**
 * The names `scene` asks for beside the cursor's own, in the order they
 * are placed: at rest, each cell that needs him or is stuck and the busiest
 * others; with a cell open, its neighbours; while a name is being found,
 * the cells found.
 */
function askedOf(scene: Scene): Asked[] {
  const { web, frame, open, found } = scene;
  const named = (id: string, quiet: boolean): Asked[] => {
    const mark = web.marks.get(id);
    return mark?.cell
      ? [{ id, words: mark.cell.short, note: quiet ? "" : noteOf(mark), minor: quiet }]
      : [];
  };
  if (open !== null) {
    return neighbours(web, nearOf(web, open), open, frame.phone).flatMap((id) => named(id, true));
  }
  if (found !== null) {
    return busiest(web, found)
      .slice(0, FOUND_NAMES)
      .flatMap((id) => named(id, true));
  }
  const { urgent, minor } = chosen(web, frame.phone, scene.cursor);
  return [...urgent.flatMap((id) => named(id, false)), ...minor.flatMap((id) => named(id, true))];
}

/** The cursor's own name, and at rest on a desk the line under it; none on a husk or an opened cell. */
function cursorAsked(scene: Scene): (Asked & { readonly sub: string }) | undefined {
  const { web, cursor, open, frame } = scene;
  const mark = cursor === null || cursor === open ? undefined : web.marks.get(cursor);
  if (!mark?.cell) {
    return undefined;
  }
  const says = cut(saysOf(mark.cell), SUB_SAYS);
  const talks = `talks with ${plural(mark.degree, "cell")}`;
  const sub = open === null && !frame.phone ? `${talks} · ${says}` : "";
  return {
    id: mark.id,
    words: mark.cell.short,
    note: open === null ? noteOf(mark) : "",
    minor: false,
    sub,
  };
}

/** What a mark is, in words a screen reader says as the keys land on it. */
function described(mark: Mark): string {
  const { cell } = mark;
  if (cell === null) {
    return "A cell that has ended";
  }
  const talks =
    mark.degree === 0 ? "talks with no one" : `talks with ${plural(mark.degree, "cell")}`;
  return `${cell.short}, ${cell.receptor ? "a receptor" : STANDING_WORD[cell.standing]}, ${talks}`;
}

export type { Asked, Lines, Scene, Shown };
export { askedOf, cursorAsked, described, linesOf, shownOf, walkedOf };

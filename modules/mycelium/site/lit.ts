// The lines a cell lights, read alone: the ties of the opened cell, else of
// the cell the keys are on, in the page's tint, and what made it or it made
// in gold; with the rings of the questions waiting and the chevrons on the
// ties into a cell overloaded (strains.ts). A map that keeps its
// other lines painted (painted.ts) asks only for these as the keys walk,
// where weighing every line of ten thousand cells again took each key
// fifteen milliseconds. What a lit line and a making are drawn as is said
// here once, and scene.ts's weighing of every line draws them from it, so
// the two can't come apart.

import { bowed, type Line, type Point, straight } from "./lines.ts";
import type { Stroke } from "./paint.ts";
import type { Scene, Shown } from "./scene.ts";
import { type Barb, barbsOf } from "./strains.ts";
import { type Ring, ringsOf } from "./waits.ts";
import { widthOf } from "./web.ts";

/** How far a making bends off the straight, of its length. */
const BEND = 0.16;
/** How bright a lit tie is drawn at the least, however old its talk. */
const LIT_LEAST = 0.75;
/** How many times as wide an opened cell's ties are drawn. */
const OPEN_WIDER = 1.5;
/** How bright a making is drawn. */
const MAKING = 0.9;

/** How wide a making's curve is drawn. */
const makingWidth = (phone: boolean): number => (phone ? 1.1 : 1.5);

/** The line of the making at `at` among the web's, bowed one way or the other by turns. */
const makingLine = (ends: readonly [Point, Point], at: number): Line =>
  bowed(...ends, at % 2 === 1 ? BEND : -BEND);

/** A lit pair's stroke: in the page's tint, half as wide again while a cell is open. */
const litPair = (line: Line, width: number, fresh: number, open: boolean): Stroke => ({
  line,
  width: open ? width * OPEN_WIDER : width,
  alpha: Math.max(LIT_LEAST, fresh),
  ink: "tint",
});

/** Where the two marks `a` and `b` fall among `shown`, or nothing where either isn't drawn. */
function endsOf(
  shown: ReadonlyMap<string, Shown>,
  a: string,
  b: string,
): readonly [Point, Point] | undefined {
  const [p, q] = [shown.get(a), shown.get(b)];
  return p === undefined || q === undefined
    ? undefined
    : [
        [p.x, p.y],
        [q.x, q.y],
      ];
}

/**
 * Whether the line between two marks steps back in `scene`, as it does
 * while a cell is open or a name is being found: every line but the lit
 * ones, and those between two marks that haven't stepped back.
 */
function backOf(
  scene: Scene,
  shown: ReadonlyMap<string, Shown>,
): (a: string, b: string) => boolean {
  const { open } = scene;
  const stepped = open !== null || scene.found !== null;
  return (a, b) =>
    stepped &&
    ((shown.get(a)?.recedes ?? true) || (shown.get(b)?.recedes ?? true) || open !== null);
}

/**
 * The rings of the questions waiting in `scene`, each at the end that owes
 * it. A ring steps back with the line it stands on, but for one at the lit
 * cell's end.
 */
function waitRings(scene: Scene, shown: ReadonlyMap<string, Shown>): Ring[] {
  const lit = scene.open ?? scene.cursor;
  const back = backOf(scene, shown);
  return ringsOf(scene.web.waits, shown, {
    phone: scene.frame.phone,
    recedes: (a, b) => back(a, b) && a !== lit && b !== lit,
  });
}

/**
 * The chevrons on the ties into an overloaded cell in `scene`, pointing at
 * it, stepping back with the line each stands on as a ring does.
 */
function strainBarbs(scene: Scene, shown: ReadonlyMap<string, Shown>): Barb[] {
  const { web } = scene;
  const lit = scene.open ?? scene.cursor;
  const back = backOf(scene, shown);
  const strained = (id: string): boolean => web.marks.get(id)?.strained !== undefined;
  const ties = web.pairs.map((pair) => pair.tie);
  return barbsOf(ties, strained, shown, {
    phone: scene.frame.phone,
    recedes: (a, b) => back(a, b) && a !== lit && b !== lit,
  });
}

/**
 * The lit lines of `scene` alone, as scene.ts's `linesOf` gives them last:
 * the ties and makings of the opened cell, else of the cell the keys are
 * on. Read without weighing the rest.
 */
function litOf(scene: Scene, shown: ReadonlyMap<string, Shown>): Stroke[] {
  const { web, frame, open } = scene;
  const lit = open ?? scene.cursor;
  const over: Stroke[] = [];
  if (lit === null) {
    return over;
  }
  for (const pair of web.pairs) {
    const ends = pair.a === lit || pair.b === lit ? endsOf(shown, pair.a, pair.b) : undefined;
    if (ends !== undefined) {
      const width = widthOf(pair.share, frame.phone);
      over.push(litPair(straight(...ends), width, pair.fresh, open !== null));
    }
  }
  for (const [at, making] of web.makings.entries()) {
    const own = making.by === lit || making.cell === lit;
    const ends = own ? endsOf(shown, making.by, making.cell) : undefined;
    if (ends !== undefined) {
      const width = makingWidth(frame.phone);
      over.push({ line: makingLine(ends, at), width, alpha: MAKING, ink: "gold" });
    }
  }
  return over;
}

export { backOf, endsOf, litOf, litPair, MAKING, makingLine, makingWidth, strainBarbs, waitRings };

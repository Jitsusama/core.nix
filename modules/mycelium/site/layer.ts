// One painting of the web's lines and one of its marks, as they stand on a
// ground: everything that changes them and nothing the keys move, so the
// keys walking paint neither again. painted.ts keeps a few of these and
// lays them on the map's canvas; this is what one holds, how it is painted
// a slice at a time so no frame waits on twenty thousand strokes, and how
// one is laid on another canvas, moved from the view it was painted in to
// the view asked for.

import { type Dot, type DotInks, paintDot, reachOf } from "./dots.ts";
import type { Place } from "./layout.ts";
import { litOf, strainBarbs, waitRings } from "./lit.ts";
import {
  type Barb,
  barbsOn,
  type Inks,
  type Ring,
  ringsOn,
  type Stroke,
  strokeOn,
} from "./paint.ts";
import { linesOf, type Scene, type Shown } from "./scene.ts";
import type { View } from "./view.ts";
import type { Web } from "./web.ts";

/** How many strokes or marks are painted between two looks at the clock. */
const EVERY = 64;
/** How near two views are for a layer painted in one to be the other's, in px and in times. */
const SAME_PX = 0.01;
const SAME_Z = 1e-6;

/** A canvas as it is sized: its box in CSS px, and how many of its px a CSS px is. */
interface Size {
  readonly width: number;
  readonly height: number;
  readonly scale: number;
}

/** What a layer is a painting of: everything that changes it, and nothing the keys move. */
interface Ground extends Size {
  readonly web: Web;
  readonly places: ReadonlyMap<string, Place>;
  readonly view: View;
  readonly open: string | null;
  /** The marks found, as one word, or nothing while no name is being found. */
  readonly found: string;
  /** The inks it is painted in, as one word: another look is another painting. */
  readonly look: string;
}

/** Whether two views are one, as near as a painting can tell. */
function sameView(one: View, other: View): boolean {
  return (
    Math.abs(one.z - other.z) < SAME_Z &&
    Math.abs(one.dx - other.dx) < SAME_PX &&
    Math.abs(one.dy - other.dy) < SAME_PX
  );
}

/** Whether a layer painted of `one` is a painting of `other` too. */
function sameGround(one: Ground, other: Ground): boolean {
  return (
    one.web === other.web &&
    one.places === other.places &&
    one.width === other.width &&
    one.height === other.height &&
    one.scale === other.scale &&
    one.open === other.open &&
    one.found === other.found &&
    one.look === other.look &&
    sameView(one.view, other.view)
  );
}

/** Whether `stroke` lays any ink on a canvas `width` by `height`. */
function strokeInSight({ line, width: wide }: Stroke, width: number, height: number): boolean {
  const [[px, py], [cx, cy], [qx, qy]] = line;
  return (
    Math.max(px, cx, qx) + wide >= 0 &&
    Math.max(py, cy, qy) + wide >= 0 &&
    Math.min(px, cx, qx) - wide <= width &&
    Math.min(py, cy, qy) - wide <= height
  );
}

/** Whether `dot`, with a ring standing `out` off it, lays any ink on a canvas so large. */
function dotInSight(dot: Dot, out: number, width: number, height: number): boolean {
  const reach = reachOf(dot, out);
  return (
    dot.x + reach >= 0 && dot.y + reach >= 0 && dot.x - reach <= width && dot.y - reach <= height
  );
}

/**
 * The lines of `scene` as they are painted with none lit, the lightest
 * first: what a layer of no opened cell holds, the same wherever the keys
 * are. Of an opened cell it leaves that cell's own ties out, which are lit
 * until it shuts.
 */
function unlitOf(scene: Scene, shown: ReadonlyMap<string, Shown>): readonly Stroke[] {
  const lines = linesOf({ ...scene, cursor: null }, shown);
  return lines.strokes.slice(0, lines.unlit);
}

/** What a layer is painted from. */
interface Paints {
  readonly scene: Scene;
  readonly shown: ReadonlyMap<string, Shown>;
  readonly strokes: readonly Stroke[];
  /** The rings, and the chevrons into an overloaded cell, painted over its whole lines. */
  readonly rings: readonly Ring[];
  readonly barbs: readonly Barb[];
  readonly dots: readonly Dot[];
  readonly inks: Inks;
  readonly dotInks: DotInks;
  /** How far the ring of a mark that needs him or is stuck stands off it, in px. */
  readonly out: number;
}

/** A painting kept, and what it is of, as one word. */
interface Kept {
  readonly of: string;
  readonly canvas: HTMLCanvasElement;
}

/** What paints over a layer's lines: the lit ones, on a pen set to the layer's own px. */
type Over = (pen: CanvasRenderingContext2D) => void;

/** One painting of the web's lines and one of its marks, as they stand on a ground. */
class Layer {
  readonly ground: Ground;
  readonly lines: HTMLCanvasElement;
  readonly dots: HTMLCanvasElement;
  /** The scene it is a painting of, at rest in its own view, and each mark as shown there. */
  readonly scene: Scene;
  readonly shown: ReadonlyMap<string, Shown>;
  readonly #paints: Paints;
  readonly #blank: () => HTMLCanvasElement;
  /** How many strokes, and then marks, are painted so far, and whether the rings are. */
  #at = 0;
  #ringed: boolean;
  /** Its lines with the lit ones over them, and the same with its marks, each for one cell lit. */
  #lit: Kept | undefined;
  #one: Kept | undefined;

  /** A layer of `ground`, with nothing painted on it yet, on canvases `blank` makes. */
  constructor(ground: Ground, paints: Paints, blank: () => HTMLCanvasElement) {
    this.ground = ground;
    this.#paints = paints;
    this.#ringed = false;
    [this.scene, this.shown] = [paints.scene, paints.shown];
    this.#blank = () => {
      const canvas = blank();
      canvas.width = Math.round(ground.width * ground.scale);
      canvas.height = Math.round(ground.height * ground.scale);
      return canvas;
    };
    [this.lines, this.dots] = [this.#blank(), this.#blank()];
  }

  /**
   * The pen of one of its canvases. A browser keeps what is painted on a
   * canvas nothing shows as a list, and paints the list only once the
   * canvas is read or shown: so a slice here reads a px back as it ends
   * (`more`), which a canvas said to be read often gives at once.
   */
  #pen(canvas: HTMLCanvasElement): CanvasRenderingContext2D | null {
    return canvas.getContext("2d", { willReadFrequently: true });
  }

  /** Whether every line and mark is painted. */
  get done(): boolean {
    return this.#at >= this.#paints.strokes.length + this.#paints.dots.length;
  }

  /** Paints on from where it stopped, until it is whole or the clock passes `until`. */
  more(until: number): void {
    const { strokes, dots, inks, dotInks, out } = this.#paints;
    const { width, height, scale } = this.ground;
    const [lines, marks] = [this.#pen(this.lines), this.#pen(this.dots)];
    if (lines === null || marks === null) {
      this.#at = strokes.length + dots.length;
      return;
    }
    lines.setTransform(scale, 0, 0, scale, 0, 0);
    lines.lineCap = "round";
    marks.setTransform(scale, 0, 0, scale, 0, 0);
    // What is painted since the clock was last looked at: one out of sight costs nothing.
    let since = 0;
    if (this.#at >= strokes.length) {
      this.#ring(lines);
    }
    while (!this.done) {
      const stroke = strokes[this.#at];
      const dot = dots[this.#at - strokes.length];
      if (stroke !== undefined && strokeInSight(stroke, width, height)) {
        strokeOn(lines, stroke, inks);
        since += 1;
      } else if (dot !== undefined && dotInSight(dot, out, width, height)) {
        paintDot(marks, dot, dotInks, out);
        since += 1;
      }
      this.#at += 1;
      if (this.#at === strokes.length) {
        this.#ring(lines);
      }
      if (since >= EVERY || this.done) {
        since = 0;
        // Read back, so the clock counts the painting and not the listing of it.
        (stroke === undefined ? marks : lines).getImageData(0, 0, 1, 1);
        if (performance.now() >= until) {
          return;
        }
      }
    }
  }

  /** Paints its rings and chevrons over its lines, once. */
  #ring(lines: CanvasRenderingContext2D): void {
    if (!this.#ringed) {
      this.#ringed = true;
      ringsOn(lines, this.#paints.rings, this.#paints.inks.wait);
      barbsOn(lines, this.#paints.barbs, this.#paints.inks.wait);
    }
  }

  /** A painting of `under`, then what `over` paints, then `above`, on `kept`'s canvas or a new one. */
  #made(
    kept: Kept | undefined,
    of: string,
    parts: {
      readonly under: HTMLCanvasElement;
      readonly over?: Over;
      readonly above?: HTMLCanvasElement;
    },
  ): Kept {
    const canvas = kept?.canvas ?? this.#blank();
    const pen = canvas.getContext("2d");
    if (pen !== null) {
      const { scale } = this.ground;
      pen.setTransform(1, 0, 0, 1, 0, 0);
      pen.globalAlpha = 1;
      pen.globalCompositeOperation = "copy";
      pen.drawImage(parts.under, 0, 0);
      pen.globalCompositeOperation = "source-over";
      pen.setTransform(scale, 0, 0, scale, 0, 0);
      parts.over?.(pen);
      pen.setTransform(1, 0, 0, 1, 0, 0);
      pen.globalAlpha = 1;
      if (parts.above !== undefined) {
        pen.drawImage(parts.above, 0, 0);
      }
    }
    return { of, canvas };
  }

  /**
   * Its lines with the lit ones over them, which `over` paints: kept for
   * as long as the same cell's are lit, so only a key that moves to
   * another cell has them stroked again. A layer of an opened cell holds
   * that cell's lit lines among its own, and is its own answer.
   */
  lit(of: string, over: Over): HTMLCanvasElement {
    if (this.ground.open !== null) {
      return this.lines;
    }
    // One still being painted is another painting at each slice.
    const now = `${this.#at} ${of}`;
    if (this.#lit?.of !== now) {
      this.#lit = this.#made(this.#lit, now, { under: this.lines, over });
    }
    return this.#lit.canvas;
  }

  /**
   * Its lines, the lit ones over them, and its marks, as one painting:
   * what a view on the move lays, so a frame of it paints nothing but that.
   */
  one(of: string, over: Over): HTMLCanvasElement {
    const now = `${this.#at} ${of}`;
    if (this.#one?.of !== now) {
      this.#one = this.#made(this.#one, now, { under: this.lit(of, over), above: this.dots });
    }
    return this.#one.canvas;
  }

  /** Lets go of that one painting, which only a view on the move needs. */
  rest(): void {
    if (this.#one !== undefined) {
      [this.#one.canvas.width, this.#one.canvas.height] = [0, 0];
      this.#one = undefined;
    }
  }

  /** Gives back what its canvases hold, once nothing shows it. */
  drop(): void {
    this.rest();
    for (const canvas of [this.lines, this.dots, ...(this.#lit ? [this.#lit.canvas] : [])]) {
      canvas.width = 0;
      canvas.height = 0;
    }
  }
}

/**
 * Paints the lit lines of `scene`, its rings and its chevrons, over the lines of a layer
 * of no opened cell. That holds each lit line as it is unlit, and it is
 * left under the lit one, which is as wide and hides three quarters of it
 * or more: cleared from under it, every line a lit one crosses went too,
 * and a lit line read lighter than it does on a web drawn as elements.
 */
function lightOn(
  pen: CanvasRenderingContext2D,
  { scene, shown }: { readonly scene: Scene; readonly shown: ReadonlyMap<string, Shown> },
  inks: Inks,
): void {
  const lit = litOf(scene, shown);
  pen.lineCap = "round";
  for (const stroke of lit) {
    strokeOn(pen, stroke, inks);
  }
  ringsOn(pen, waitRings(scene, shown), inks.wait);
  barbsOn(pen, strainBarbs(scene, shown), inks.wait);
}

/**
 * Lays `painting`, painted on `ground`, on `pen`, moved from that view to
 * the view of `on`, and as bright as its `alpha`.
 */
function layOn(
  pen: CanvasRenderingContext2D,
  painting: HTMLCanvasElement,
  ground: Ground,
  on: { readonly size: Size; readonly view: View; readonly alpha?: number },
): void {
  const { scale } = on.size;
  const by = on.view.z / ground.view.z;
  const [dx, dy] = [on.view.dx - ground.view.dx * by, on.view.dy - ground.view.dy * by];
  pen.globalAlpha = on.alpha ?? 1;
  if (sameView(on.view, ground.view) && scale === ground.scale) {
    // In its own view it is laid px for px, so nothing of it is softened.
    pen.setTransform(1, 0, 0, 1, 0, 0);
    pen.drawImage(painting, 0, 0);
  } else {
    pen.setTransform(scale * by, 0, 0, scale * by, scale * dx, scale * dy);
    pen.drawImage(painting, 0, 0, ground.width, ground.height);
  }
  pen.globalAlpha = 1;
}

export type { Ground, Over, Paints, Size };
export { dotInSight, Layer, layOn, lightOn, sameGround, sameView, strokeInSight, unlitOf };

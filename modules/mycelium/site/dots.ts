// A mark painted on a canvas, in the look marks.css gives its element: for
// a web of more marks than the page can keep an element each for (painted.ts).
// An element a mark costs the browser a tenth of a second or more each time
// every one of ten thousand moves, steps back or is shown again; painted,
// the whole of them is one picture, kept and moved as one. What each mark
// is painted as is decided here from how it stands, apart from the canvas,
// so it can be tried without one.

import { SQUARE_SIDE, type Worn, wornOf } from "./buds.ts";
import { type Drawn, type Mark, RING_LENGTH } from "./web.ts";

/** A mark to paint: where it falls, how large, how it stands, and whether it stepped back. */
interface Dot {
  readonly x: number;
  readonly y: number;
  readonly r: number;
  readonly drawn: Drawn;
  /** The ring it wears for needing him or being stuck, if it wears one. */
  readonly ring: "asks" | "stuck" | "";
  /** What it wears past its rings: a cap, a bud (buds.ts), each a path about its middle. */
  readonly worn: readonly Worn[];
  readonly recedes: boolean;
}

/** The inks a mark is painted in, each as the stylesheet resolves it (marks.css). */
type DotInks = Readonly<
  Record<"strong" | "ground" | "muted" | "gold" | "person" | "alert", string>
>;

/** How a mark's shape is painted: what fills it, what strokes it, how wide, and how dashed. */
interface Shape {
  readonly fill: keyof DotInks | null;
  readonly stroke: keyof DotInks | null;
  readonly width: number;
  /** How bright the shape is by itself: one that talks with no one is faint. */
  readonly alpha: number;
  /**
   * Its dashes: in px, or where `shares` in the parts a ring cut in two
   * says its length as (web.ts's RING_LENGTH), with how far along the first starts.
   */
  readonly dash: readonly number[];
  readonly shares: boolean;
  readonly offset: number;
}

/** How bright a mark that stepped back is painted, as marks.css fades its element. */
const RECEDED = 0.3;
/** How wide the ring of one that needs him or is stuck is painted, in px. */
const RING_WIDTH = 2.25;
/** How round a receptor's square is at its corners. */
const SQUARE_ROUND = 1.2;
/** How wide a bud's hypha is stroked, in px, as marks.css strokes it. */
const BUD_WIDTH = 1.6;
/**
 * How far past a mark's edge a cap or a bud may reach, in px: a cap's top
 * stands 9.2 px past the furthest ring, itself 7.6 px off at the most, and
 * a bud's tip 15.2 px past the edge.
 */
const WORN_REACH = 20;

const WHOLE: Pick<Shape, "dash" | "shares" | "offset" | "alpha"> = {
  dash: [],
  shares: false,
  offset: 0,
  alpha: 1,
};

/** Each way a mark is drawn, as marks.css draws its element. */
const SHAPES: Readonly<Record<Drawn, Shape>> = {
  moving: { ...WHOLE, fill: "strong", stroke: null, width: 0 },
  idle: { ...WHOLE, fill: "ground", stroke: "strong", width: 1.25 },
  silent: { ...WHOLE, fill: null, stroke: "muted", width: 1, alpha: 0.55 },
  unreached: {
    ...WHOLE,
    fill: "ground",
    stroke: "muted",
    width: 1.5,
    dash: [32, 18],
    shares: true,
    offset: 3.5,
  },
  husk: { ...WHOLE, fill: "ground", stroke: "gold", width: 1, dash: [1.5, 1.5] },
  receptor: { ...WHOLE, fill: "ground", stroke: "gold", width: 1.25 },
};

/** How a mark drawn as `drawn` is painted. */
function shapeOf(drawn: Drawn): Shape {
  return SHAPES[drawn];
}

/** The dashes of `shape` round a ring of radius `r`, in px, and where the first starts. */
function dashesOf(shape: Shape, r: number): { readonly dash: number[]; readonly offset: number } {
  const by = shape.shares ? (2 * Math.PI * r) / RING_LENGTH : 1;
  return { dash: shape.dash.map((each) => each * by), offset: shape.offset * by };
}

/** Traces the outline of a mark's shape, `inset` px inside its edge. */
function outline(pen: CanvasRenderingContext2D, dot: Dot, inset: number): void {
  pen.beginPath();
  if (dot.drawn === "receptor") {
    const side = dot.r * SQUARE_SIDE - 2 * inset;
    pen.roundRect(dot.x - side / 2, dot.y - side / 2, side, side, SQUARE_ROUND);
  } else {
    pen.arc(dot.x, dot.y, Math.max(0, dot.r - inset), 0, Math.PI * 2);
  }
}

/**
 * Paints `dot`, its ring standing `out` px off its edge. Its fill ends where
 * its stroke begins, so one that stepped back fades as its element does:
 * as one thing, no part of it showing through another.
 */
function paintDot(pen: CanvasRenderingContext2D, dot: Dot, inks: DotInks, out: number): void {
  const shape = shapeOf(dot.drawn);
  const faded = dot.recedes ? RECEDED : 1;
  pen.globalAlpha = faded * shape.alpha;
  if (shape.fill !== null) {
    outline(pen, dot, shape.width / 2);
    pen.fillStyle = inks[shape.fill];
    pen.fill();
  }
  if (shape.stroke !== null) {
    const { dash, offset } = dashesOf(shape, dot.r);
    outline(pen, dot, 0);
    pen.setLineDash(dash);
    pen.lineDashOffset = offset;
    pen.strokeStyle = inks[shape.stroke];
    pen.lineWidth = shape.width;
    pen.stroke();
    if (dash.length > 0) {
      pen.setLineDash([]);
    }
  }
  if (dot.ring !== "") {
    pen.globalAlpha = faded;
    pen.beginPath();
    pen.arc(dot.x, dot.y, dot.r + out, 0, Math.PI * 2);
    pen.strokeStyle = inks[dot.ring === "asks" ? "person" : "alert"];
    pen.lineWidth = RING_WIDTH;
    pen.stroke();
  }
  if (dot.worn.length > 0) {
    wear(pen, dot, inks.strong, faded);
  }
}

/**
 * Paints what `dot` wears past its rings, in `ink`: its cap and its bud's
 * tip filled, its bud's hypha stroked with round ends, as marks.css draws
 * each. A path is said about the mark's middle, so the pen is moved there.
 */
function wear(pen: CanvasRenderingContext2D, dot: Dot, ink: string, alpha: number): void {
  pen.globalAlpha = alpha;
  pen.fillStyle = ink;
  pen.strokeStyle = ink;
  pen.translate(dot.x, dot.y);
  for (const { name, d } of dot.worn) {
    const path = new Path2D(d);
    if (name === "bud") {
      pen.lineWidth = BUD_WIDTH;
      pen.lineCap = "round";
      pen.stroke(path);
      // A ring's dashes end square, so the next mark's are not left round.
      pen.lineCap = "butt";
    } else {
      pen.fill(path);
    }
  }
  pen.translate(-dot.x, -dot.y);
}

/** The ring `mark` wears: for a cell that needs him, and for one that is stuck. */
function ringOf(mark: Mark): Dot["ring"] {
  const standing = mark.cell?.standing;
  if (standing === "asks" && mark.cell?.receptor === false) {
    return "asks";
  }
  return standing === "stuck" ? "stuck" : "";
}

/** A mark as the map shows it, as far as it is painted by. */
interface Placed {
  readonly mark: Mark;
  readonly x: number;
  readonly y: number;
  readonly r: number;
  readonly own: number;
  readonly recedes: boolean;
}

/**
 * The marks `shown` as they are painted, the smallest first, so a busy one
 * lies over a small. What each wears stands clear of every ring a mark may
 * wear, the furthest of which stands `rings` px off its edge.
 */
function dotsOf(shown: Iterable<Placed>, rings: number): Dot[] {
  return [...shown]
    .sort((one, other) => one.own - other.own)
    .map(({ mark, x, y, r, recedes }) => ({
      x,
      y,
      r,
      drawn: mark.drawn,
      ring: ringOf(mark),
      worn: wornOf(mark, r, rings),
      recedes,
    }));
}

/**
 * How far a mark's ink reaches from its middle at the most, in px: its
 * ring's with it, standing `out` off its edge, and what it wears past that.
 */
function reachOf(dot: Dot, out: number): number {
  if (dot.worn.length > 0) {
    // A receptor's bud grows from its square's corner, which is further out than its side.
    return dot.r * SQUARE_SIDE + WORN_REACH;
  }
  return dot.ring === "" ? dot.r + 1 : dot.r + out + RING_WIDTH;
}

export type { Dot, DotInks, Shape };
export { dashesOf, dotsOf, paintDot, RECEDED, reachOf, ringOf, shapeOf };

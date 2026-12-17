// The map's lines, painted on one canvas: a green line for each pair that
// talks, a dotted one from a receptor to each cell that listens to it,
// brighter to one it fed, a gold curve for each making, a small ember
// ring where a question waits, at the end that owes it (waits.ts), and two
// ember chevrons on each tie into a cell overloaded (strains.ts). The lightest
// lie under the heaviest, the cursor's own ties are drawn last in the
// page's tint, every line is knocked out round a name, and while a cell is
// open the rest recedes and the ground clears softly under its outline. A
// canvas because a real day is hundreds of pairs, redrawn whole each time
// the cursor moves; what it drew is said to whoever checks from outside
// (lines.ts).

import type { Box as Room } from "./layout.ts";
import { type Box, holeClips, type Line, type Point, saidLines } from "./lines.ts";
import type { Barb } from "./strains.ts";
import type { Ring } from "./waits.ts";

/**
 * Which ink a line is drawn in: talk's green, the page's tint for the cursor's, or gold;
 * and the ember a ring of a question waiting is drawn in.
 */
type Ink = "talk" | "tint" | "gold" | "wait";

/** One line to paint: where it runs, how wide, how bright, in which ink, dotted or whole. */
interface Stroke {
  readonly line: Line;
  readonly width: number;
  readonly alpha: number;
  readonly ink: Ink;
  readonly dotted?: true;
}

/** The inks as the stylesheet resolves them, each a colour a canvas takes. */
type Inks = Readonly<Record<Ink, string>>;

/** What one painting is of. */
interface Painting {
  readonly strokes: readonly Stroke[];
  /** The rings of the questions waiting, over every line. */
  readonly rings?: readonly Ring[];
  /** The chevrons on the ties into an overloaded cell, over every line. */
  readonly barbs?: readonly Barb[];
  /** The names' plates, which every line is knocked out round. */
  readonly plates: readonly Box[];
  /** Where the ground clears softly: under an opened cell's outline and the head. */
  readonly clearings: readonly Room[];
  readonly inks: Inks;
}

/** How far either arm of a chevron turns off the tie it stands on, in radians. */
const BARB_TURN = (40 * Math.PI) / 180;
/** How soft the edge of a clearing is, in px. */
const SOFT = 26;
/** How round a clearing's corners are, in px. */
const ROUND = 50;

/** Paints one stroke's path. */
function trace(pen: CanvasRenderingContext2D, [p, c, q]: Line): void {
  pen.beginPath();
  pen.moveTo(p[0], p[1]);
  pen.quadraticCurveTo(c[0], c[1], q[0], q[1]);
  pen.stroke();
}

/**
 * Clears the ground softly under `room`, by painting its blurred shadow out
 * of the canvas; or, where `kept` says so, paints that shadow, for a canvas
 * that keeps the clearings to clear another with (painted.ts).
 */
function clear(pen: CanvasRenderingContext2D, room: Room, scale: number, kept = false): void {
  // The box itself is drawn far off the canvas and only its shadow lands
  // on it, so the clearing's edge is the shadow's own soft one.
  const far = 100_000;
  pen.save();
  pen.globalCompositeOperation = kept ? "source-over" : "destination-out";
  pen.shadowColor = "#000";
  pen.shadowBlur = SOFT * 2 * scale;
  pen.shadowOffsetX = far * scale;
  pen.beginPath();
  pen.roundRect(room.x0 - far, room.y0, room.x1 - room.x0, room.y1 - room.y0, ROUND);
  pen.fill();
  pen.restore();
}

/** Sizes `canvas` to its box at the screen's own sharpness, and answers both. */
function sized(canvas: HTMLCanvasElement): {
  readonly width: number;
  readonly height: number;
  readonly scale: number;
} {
  const scale = globalThis.devicePixelRatio || 1;
  const [width, height] = [canvas.clientWidth, canvas.clientHeight];
  if (canvas.width !== Math.round(width * scale) || canvas.height !== Math.round(height * scale)) {
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
  }
  return { width, height, scale };
}

/** Clips `pen` to what lies outside every one of `plates`, on a canvas `width` by `height`. */
function clipOut(
  pen: CanvasRenderingContext2D,
  plates: readonly Box[],
  width: number,
  height: number,
): void {
  // Every line is painted through each clip, which leaves what lies outside every plate.
  for (const holes of holeClips(plates)) {
    pen.beginPath();
    pen.rect(0, 0, width, height);
    for (const [x, y, w, h] of holes) {
      pen.rect(x, y, w, h);
    }
    pen.clip("evenodd");
  }
}

/** Paints `stroke` in its ink; the pen's cap is the caller's, set once for many. */
function strokeOn(pen: CanvasRenderingContext2D, stroke: Stroke, inks: Inks): void {
  pen.globalAlpha = stroke.alpha;
  pen.strokeStyle = inks[stroke.ink];
  pen.lineWidth = stroke.width;
  pen.setLineDash(stroke.dotted ? [1, 3] : []);
  trace(pen, stroke.line);
}

/** Paints the `rings` of the questions waiting, each clearing the line it stands on inside it. */
function ringsOn(pen: CanvasRenderingContext2D, rings: readonly Ring[], ink: string): void {
  pen.setLineDash([]);
  for (const ring of rings) {
    // The line it stands on is cleared inside it, so it reads as a ring and not a bead.
    pen.globalAlpha = 1;
    pen.globalCompositeOperation = "destination-out";
    pen.beginPath();
    pen.arc(ring.x, ring.y, ring.r, 0, Math.PI * 2);
    pen.fill();
    pen.globalCompositeOperation = "source-over";
    pen.globalAlpha = ring.alpha;
    pen.strokeStyle = ink;
    pen.lineWidth = ring.width;
    pen.stroke();
  }
}

/** Paints the `barbs` on the ties into an overloaded cell, each a chevron pointing at it. */
function barbsOn(pen: CanvasRenderingContext2D, barbs: readonly Barb[], ink: string): void {
  pen.setLineDash([]);
  pen.strokeStyle = ink;
  pen.lineJoin = "round";
  pen.lineCap = "round";
  for (const { tip, toward, arm, width: thick, alpha } of barbs) {
    // Each arm runs back from the point at a slant either side of the tie.
    const back = (turn: number): Point => [
      tip[0] - arm * (toward[0] * Math.cos(turn) - toward[1] * Math.sin(turn)),
      tip[1] - arm * (toward[0] * Math.sin(turn) + toward[1] * Math.cos(turn)),
    ];
    const [left, right] = [back(BARB_TURN), back(-BARB_TURN)];
    pen.globalAlpha = alpha;
    pen.lineWidth = thick;
    pen.beginPath();
    pen.moveTo(...left);
    pen.lineTo(...tip);
    pen.lineTo(...right);
    pen.stroke();
  }
}

/**
 * Paints `painting` on `canvas`, sized to its box at the screen's own
 * sharpness, and answers how long that took in milliseconds.
 */
function paint(canvas: HTMLCanvasElement, painting: Painting): number {
  const began = performance.now();
  const { width, height, scale } = sized(canvas);
  const pen = canvas.getContext("2d");
  if (pen === null) {
    return 0;
  }
  pen.setTransform(scale, 0, 0, scale, 0, 0);
  pen.clearRect(0, 0, width, height);
  pen.save();
  clipOut(pen, painting.plates, width, height);
  pen.lineCap = "round";
  for (const stroke of painting.strokes) {
    strokeOn(pen, stroke, painting.inks);
  }
  ringsOn(pen, painting.rings ?? [], painting.inks.wait);
  barbsOn(pen, painting.barbs ?? [], painting.inks.wait);
  pen.restore();
  for (const room of painting.clearings) {
    clear(pen, room, scale);
  }
  return performance.now() - began;
}

/**
 * The lines of `painting` as the page says them to whoever checks from
 * outside: polylines of `{x, y}` in CSS px of the viewport, each knocked
 * out round a name said as ending either side of it.
 */
function said(
  canvas: HTMLCanvasElement,
  painting: Pick<Painting, "strokes" | "plates">,
): { x: number; y: number }[][] {
  const box = canvas.getBoundingClientRect();
  const lines = painting.strokes.map((stroke) => stroke.line);
  return saidLines(lines, box.width, box.height, painting.plates).map((points) =>
    points.map(([x, y]) => ({ x: x + box.left, y: y + box.top })),
  );
}

export type { Barb, Ink, Inks, Painting, Ring, Stroke };
export { barbsOn, clear, clipOut, paint, ringsOn, said, sized, strokeOn };

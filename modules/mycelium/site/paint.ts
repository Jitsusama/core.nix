// The map's lines, painted on one canvas: a green line for each pair that
// talks, a dotted one from a receptor to each cell it fed, and a gold curve
// for each making. The lightest lie under the heaviest, the cursor's own
// ties are drawn last in the page's tint, every line is knocked out round a
// name, and while a cell is open the rest recedes and the ground clears
// softly under its outline. A canvas because a real day is hundreds of
// pairs, redrawn whole each time the cursor moves; what it drew is said to
// whoever checks from outside (lines.ts).

import type { Box as Room } from "./layout.ts";
import { type Box, holeClips, type Line, type Point, quadAt, saidLines } from "./lines.ts";

/** Which ink a line is drawn in: talk's green, the page's tint for the cursor's, or gold. */
type Ink = "talk" | "tint" | "gold";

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
  /** The names' plates, which every line is knocked out round. */
  readonly plates: readonly Box[];
  /** Where the ground clears softly: under an opened cell's outline and the head. */
  readonly clearings: readonly Room[];
  readonly inks: Inks;
}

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

/** Clears the ground softly under `room`, by painting its blurred shadow out of the canvas. */
function clear(pen: CanvasRenderingContext2D, room: Room, scale: number): void {
  // The box itself is drawn far off the canvas and only its shadow lands
  // on it, so the clearing's edge is the shadow's own soft one.
  const far = 100_000;
  pen.save();
  pen.globalCompositeOperation = "destination-out";
  pen.shadowColor = "#000";
  pen.shadowBlur = SOFT * 2 * scale;
  pen.shadowOffsetX = far * scale;
  pen.beginPath();
  pen.roundRect(room.x0 - far, room.y0, room.x1 - room.x0, room.y1 - room.y0, ROUND);
  pen.fill();
  pen.restore();
}

/**
 * Paints `painting` on `canvas`, sized to its box at the screen's own
 * sharpness, and answers how long that took in milliseconds.
 */
function paint(canvas: HTMLCanvasElement, painting: Painting): number {
  const began = performance.now();
  const scale = globalThis.devicePixelRatio || 1;
  const [width, height] = [canvas.clientWidth, canvas.clientHeight];
  if (canvas.width !== Math.round(width * scale) || canvas.height !== Math.round(height * scale)) {
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
  }
  const pen = canvas.getContext("2d");
  if (pen === null) {
    return 0;
  }
  pen.setTransform(scale, 0, 0, scale, 0, 0);
  pen.clearRect(0, 0, width, height);
  pen.save();
  // Every line is painted through each clip, which leaves what lies outside every plate.
  for (const holes of holeClips(painting.plates)) {
    pen.beginPath();
    pen.rect(0, 0, width, height);
    for (const [x, y, w, h] of holes) {
      pen.rect(x, y, w, h);
    }
    pen.clip("evenodd");
  }
  pen.lineCap = "round";
  for (const stroke of painting.strokes) {
    pen.globalAlpha = stroke.alpha;
    pen.strokeStyle = painting.inks[stroke.ink];
    pen.lineWidth = stroke.width;
    pen.setLineDash(stroke.dotted ? [1, 3] : []);
    trace(pen, stroke.line);
  }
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

/** Points along `line`, about every `apart` px, its two ends left out: what a name avoids. */
function samples(line: Line, apart: number): Point[] {
  const [p, , q] = line;
  const count = Math.max(2, Math.round(Math.hypot(q[0] - p[0], q[1] - p[1]) / apart));
  const points: Point[] = [];
  for (let at = 1; at < count; at += 1) {
    points.push(quadAt(line, at / count));
  }
  return points;
}

export type { Ink, Inks, Painting, Stroke };
export { paint, said, samples };

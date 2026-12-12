// The outline's drawings, each the thing itself: a machine at hand as a screen holding what it
// has in use, a part of the cloud as a heap of squares, a square a machine, on a ground filled
// as far as it holds the cells it could, and the parts across them as a mark each. Inside an
// opened row a reading is a meter, a machine's cells are dots, and when machines were last
// heard is a bar a day. Every one is drawn by class, so the sheet alone names a role, and a
// reading that wasn't read is drawn hollow, never empty, since an empty meter reads as none in
// use. Of a machine's three, the one nearest full is drawn brightest, and each says itself in
// words where the pointer rests on it, so none needs a legend. Words reach markup only through
// `escaped`, here as on every row. Nothing here touches the page (tests/marks.test.ts).

import type { Square } from "./outline.ts";
import { nearestOf, type Readings, THREE, type Tone } from "./readings.ts";

/** `words` made safe to put in markup, as text or an attribute's value. */
function escaped(words: string): string {
  return words.replace(
    /[&<>"']/gu,
    (character) => `&#${character.codePointAt(0)?.toString() ?? ""};`,
  );
}

/** A number as markup holds it: to two places, with no trailing zeros. */
function at(value: number): string {
  return String(Math.round(value * 100) / 100);
}

/** The room a row's drawing is drawn in, in its own units. */
const WIDE = 80;
const TALL = 44;

/** The most squares a heap draws: past it, each stands for several machines. */
const HEAP_MOST = 117;

/** The gap between two squares, and the largest a square's pitch may be. */
const GAP = 1.5;
const PITCH_MOST = 10;

/** One square of a heap: where it stands, how wide it is and how it's drawn. */
interface Placed {
  readonly x: number;
  readonly y: number;
  readonly side: number;
  readonly kind: Square;
}

/** How each square ranks when several machines share one, the one most worth an eye first. */
const SHARED: readonly Square[] = ["trouble", "look", "busy", "lit", "dim", "hollow"];

/** `kinds` as `most` squares at most, each standing for a run of them and drawn as its worst. */
function bunched(kinds: readonly Square[], most: number): readonly Square[] {
  if (kinds.length <= most) {
    return kinds;
  }
  const each = Math.ceil(kinds.length / most);
  return Array.from({ length: Math.ceil(kinds.length / each) }, (_, bunch) => {
    const run = kinds.slice(bunch * each, (bunch + 1) * each);
    return SHARED.find((kind) => run.includes(kind)) ?? "hollow";
  });
}

/** The squares each row of a heap `wide` across may hold, the ground first. */
function rowsOf(wide: number): readonly number[] {
  return [wide, wide, wide - 2, wide - 4, wide - 7].filter((row) => row > 0);
}

/**
 * A heap of squares, one for each of `kinds`, on a flat ground and narrowing as it rises, as a
 * cloud does: the narrowest heap that holds them all, filled from the ground up, centred in the
 * drawing's room. Past what a heap holds, a square stands for several.
 */
function heapOf(kinds: readonly Square[]): readonly Placed[] {
  const squares = bunched(kinds, HEAP_MOST);
  let wide = 1;
  while (rowsOf(wide).reduce((sum, row) => sum + row, 0) < squares.length) {
    wide += 1;
  }
  let left = squares.length;
  const rows = rowsOf(wide)
    .map((row) => {
      const taken = Math.min(row, left);
      left -= taken;
      return taken;
    })
    .filter((row) => row > 0);
  const pitch = Math.min((WIDE - 2) / wide, (TALL - 4) / rows.length, PITCH_MOST);
  const side = pitch - Math.min(GAP, pitch / 3);
  const gap = pitch - side;
  const ground = TALL / 2 + (rows.length * pitch - gap) / 2;
  const placed: Placed[] = [];
  rows.forEach((count, row) => {
    // A row short of the heap's width leans back over the one under it, as a cloud's top does.
    const lean = row > 1 && count < wide ? (pitch / 2) * (row - 1) : 0;
    const start = WIDE / 2 - (count * pitch - gap) / 2 - lean;
    for (let column = 0; column < count; column += 1) {
      placed.push({
        x: start + column * pitch,
        y: ground - (row + 1) * pitch + gap,
        side,
        kind: squares[placed.length] ?? "hollow",
      });
    }
  });
  return placed;
}

/** A row's drawing: its room, and what is drawn in it. */
function storey(inside: string): string {
  return `<svg class="storey" viewBox="0 0 ${WIDE} ${TALL}" aria-hidden="true">${inside}</svg>`;
}

/** How far under its heap a ground lies: clear of the squares by a stroke's width. */
const GROUND_UNDER = 2.5;

/**
 * A part of the cloud drawn as its heap, on its ground where `full` is told: a line as wide as
 * the drawing, just under the lowest squares however short the heap stands, drawn over as far
 * as the share of the cells its machines could hold that they do hold, which `said` says in
 * words where the pointer rests on the drawing.
 */
function heap(kinds: readonly Square[], full?: number, said = ""): string {
  const placed = heapOf(kinds);
  const squares = placed
    .map(
      ({ x, y, side, kind }) =>
        `<rect class="${kind}" x="${at(x)}" y="${at(y)}" width="${at(side)}" height="${at(side)}" rx="1"/>`,
    )
    .join("");
  if (full === undefined) {
    return storey(squares);
  }
  const under = at(Math.max(...placed.map(({ y, side }) => y + side)) + GROUND_UNDER);
  const far = at(Math.min(1, full) * (WIDE - 2));
  const held = full > 0 ? `<path class="held" d="M1 ${under}h${far}"/>` : "";
  const ground = `<path class="ground" d="M1 ${under}H${WIDE - 1}"/>${held}`;
  return storey(`<title>${escaped(said)}</title>${squares}${ground}`);
}

/**
 * How a reading's fill is classed: in its tone where a look names it, else lit, and `near`
 * beside it where it is the one of its machine's three nearest full.
 */
function filled(tone: Tone | undefined, near = false): string {
  const kind = tone === "look" || tone === "trouble" ? tone : "lit";
  return near ? `${kind} near` : kind;
}

/**
 * A machine at hand drawn as itself: a screen on its base, holding a bar for its processor, its
 * memory and its disk, each filled as far as it's in use and drawn in its tone where a look
 * names it, the one nearest full the brightest. Each says itself in `words` where the pointer
 * rests on it. A reading its node didn't say is a hollow bar.
 */
function laptop(
  readings: Readings,
  tones: ReadonlyMap<string, Tone>,
  words: (reading: (typeof THREE)[number]) => string,
): string {
  const nearest = nearestOf(readings);
  const three = THREE.map((name, column) => {
    const x = at(18.7 + column * 10);
    const share = readings[name];
    const tall = 20 * (share ?? 0);
    const drawn =
      share === undefined
        ? `<rect class="unread" x="${x}" y="9" width="6" height="20" rx="1"/>`
        : `<rect class="dim" x="${x}" y="9" width="6" height="20" rx="1"/><rect class="${filled(tones.get(name), name === nearest)}" x="${x}" y="${at(29 - tall)}" width="6" height="${at(tall)}" rx="1"/>`;
    return `<g><title>${escaped(words(name))}</title>${drawn}</g>`;
  });
  return storey(
    `<rect class="wall" x="8.7" y="4" width="46" height="30" rx="2.5"/><path class="wall" d="M0.7 39h62"/>${three.join("")}`,
  );
}

/** The parts across the machines, a mark each: a diamond for one worth a look, a dot one well. */
function across(tones: readonly Tone[]): string {
  return storey(
    tones
      .map((tone, part) => {
        const x = 17 + part * 16;
        return tone === "look" || tone === "trouble"
          ? `<path class="${tone}" d="M${x} 16l6 6-6 6-6-6z"/>`
          : `<circle class="${tone === "unread" ? "unread" : "dim"}" cx="${x}" cy="22" r="4.5"/>`;
      })
      .join(""),
  );
}

/** The least of a meter that is filled, so a reading near none still shows it was read. */
const LEAST = 1.5;

/** What a meter is drawn with besides its share. */
interface Metered {
  /** The tone of the look that names its reading, where one does. */
  readonly tone?: Tone | undefined;
  /** Whether it is the one of its machine's three nearest full, drawn brightest. */
  readonly near?: boolean;
  /** What it shows, in words, said where the pointer rests on it. */
  readonly said?: string;
}

/**
 * How much of a thing is in use, as a meter: a rail, filled as far as `share` of it, in its
 * tone where a look names the reading. One not read is a hollow rail.
 */
function meter(share: number | undefined, { tone, near, said }: Metered = {}): string {
  const inside =
    share === undefined
      ? '<rect class="unread" x="0.4" y="1.4" width="59.2" height="5.2" rx="2"/>'
      : `<rect class="rail" x="0" y="2.5" width="60" height="3" rx="1.5"/><rect class="${filled(tone, near)}" x="0" y="1" width="${at(Math.max(LEAST, 60 * share))}" height="6" rx="2"/>`;
  const title = said === undefined ? "" : `<title>${escaped(said)}</title>`;
  return `<svg class="meter" viewBox="0 0 60 8" aria-hidden="true">${title}${inside}</svg>`;
}

/** The most dots a machine's cells are drawn as: past it, a dot stands for several. */
const DOTS_MOST = 60;

/** A machine's cells as dots, and how many cells each dot stands for. */
interface Dotted {
  readonly busy: number;
  readonly idle: number;
  readonly each: number;
}

/** `busy` and `idle` cells as dots, sixty at most, a busy dot for any share of a busy cell. */
function dottedOf(busy: number, idle: number): Dotted {
  const each = Math.max(1, Math.ceil((busy + idle) / DOTS_MOST));
  const all = Math.ceil((busy + idle) / each);
  const filledDots = Math.min(all, Math.ceil(busy / each));
  return { busy: filledDots, idle: all - filledDots, each };
}

/** A machine's cells as dots: a filled one busy, a hollow one idle. */
function dots(busy: number, idle: number): string {
  const drawn = dottedOf(busy, idle);
  return `<span class="dots" aria-hidden="true">${'<i class="on"></i>'.repeat(drawn.busy)}${"<i></i>".repeat(drawn.idle)}</span>`;
}

/** How tall the bars' room is, and how wide each bar's place. */
const BARS_TALL = 18;
const BAR_PITCH = 4.8;

/** A count a day as bars on one scale, the tallest the most: a day with none is a hollow stub. */
function bars(days: readonly number[]): string {
  const most = Math.max(1, ...days);
  const drawn = days
    .map((count, day) => {
      const tall = Math.max(1.2, (count / most) * BARS_TALL);
      return `<rect class="${count === 0 ? "unread" : "lit"}" x="${at(day * BAR_PITCH + 0.3)}" y="${at(BARS_TALL - tall)}" width="3.4" height="${at(tall)}" rx="0.6"/>`;
    })
    .join("");
  return `<svg class="chan" style="--days: ${days.length}" viewBox="0 0 ${at(days.length * BAR_PITCH)} ${BARS_TALL}" aria-hidden="true">${drawn}</svg>`;
}

/** A small mark drawn in lines, for a reading or a kind of row. */
function lined(path: string): string {
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path d="${path}"/></svg>`;
}

/** The marks an opened row's lines open with. */
const MARK = {
  processor: lined(
    "M4.5 4.5h7v7h-7zM6.5 2v2.5M9.5 2v2.5M6.5 11.5V14M9.5 11.5V14M2 6.5h2.5M2 9.5h2.5M11.5 6.5H14M11.5 9.5H14",
  ),
  memory: lined("M2.5 5h11v6h-11zM5.5 5v6M8 5v6M10.5 5v6M4 11v2M8 11v2M12 11v2"),
  disk: lined(
    "M3 4.5C3 3.1 5.2 2 8 2s5 1.1 5 2.5v7c0 1.4-2.2 2.5-5 2.5s-5-1.1-5-2.5zM3 4.5C3 5.9 5.2 7 8 7s5-1.1 5-2.5",
  ),
  battery: lined("M2 5h10v6H2zM12 7h2v2h-2"),
  cells: lined(
    "M8 14V7.5M8 7.5c0-2.8 1.6-4.5 4.5-4.5 0 2.8-1.6 4.5-4.5 4.5zM8 10C8 7.8 6.7 6.5 4 6.5 4 8.7 5.3 10 8 10z",
  ),
  network: lined("M2.5 6.5a8 8 0 0 1 11 0M4.7 9a5 5 0 0 1 6.6 0M8 12v.01"),
  code: lined("M5 2.5v11M5 9.5c4 0 6-1.5 6-4.5M11 2.5V5"),
  machine: lined("M3 3.5h10v4H3zM3 8.5h10v4H3zM5.5 5.5v.01M5.5 10.5v.01"),
  heard: lined("M14 8A6 6 0 1 1 2 8a6 6 0 0 1 12 0zM8 4.5V8l2.5 1.5"),
} as const;

/** The mark of a thing by how it stands: a diamond worth a look or in trouble, a dot well. */
function standing(tone: Tone): string {
  return tone === "look" || tone === "trouble"
    ? `<svg class="dia ${tone}" viewBox="0 0 10 10" aria-hidden="true"><path d="M5 0.6 9.4 5 5 9.4 0.6 5z"/></svg>`
    : `<svg class="dia ${tone}" viewBox="0 0 10 10" aria-hidden="true"><circle cx="5" cy="5" r="3.4"/></svg>`;
}

export type { Dotted, Placed };
export {
  across,
  bars,
  dots,
  dottedOf,
  escaped,
  HEAP_MOST,
  heap,
  heapOf,
  laptop,
  MARK,
  meter,
  standing,
};

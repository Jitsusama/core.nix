// The marks, drawn as the house itself: a storey with a window for each
// device on it, the modem on its line; a device's own signal or a plug;
// the small stops of a trace; a meter, and a strip of the modem's
// channels; and what a thermostat or a TV is doing. Each is markup for
// site.css and marks.css to ink, hidden from a screen reader since the
// row's words say it, but for the strip, which says its channels itself,
// and what a device is doing, which stands in its row for words. Nothing
// here touches the page, so each case is proven in node.

import type { Bar } from "./line.ts";
import type { Doing, Lit, Signal } from "./outline.ts";
import type { Storey } from "./storeys.ts";
import type { Mark } from "./trace.ts";
import { escaped } from "./words.ts";

/** The diamond that says worth a look, beside the gold words that say what. */
const LOOK =
  '<svg class="dia" viewBox="0 0 10 10" aria-hidden="true"><path d="M5 0.6 9.4 5 5 9.4 0.6 5z"/></svg>';

/** A storey's drawing: 80 units by 44, its walls 7 in from each side. */
const WINDOWS_A_ROW = 7;
const WINDOW = { left: 12.5, pitch: 8.2, wide: 5.8 } as const;
/** One row of windows, and two, as the drawing sets them; more share the wall's height. */
const ONE_ROW = { top: 16.5, tall: 11, pitch: 0 } as const;
const TWO_ROWS = { top: 9, tall: 9.5, pitch: 14.5 } as const;
/** The room inside the walls that three rows or more share, and the gap between them. */
const INSIDE = { top: 6, tall: 32, gap: 2 } as const;

/** Where the rows of `count` windows stand: their top, each one's height and the rows' pitch. */
function rowsOf(count: number): {
  readonly top: number;
  readonly tall: number;
  readonly pitch: number;
} {
  const rows = Math.ceil(count / WINDOWS_A_ROW);
  if (rows <= 1) {
    return ONE_ROW;
  }
  if (rows === 2) {
    return TWO_ROWS;
  }
  const pitch = INSIDE.tall / rows;
  return { top: INSIDE.top, tall: pitch - INSIDE.gap, pitch };
}

/** Each of a storey's windows, seven to a row, by how its device is lit. */
function windows(lit: readonly Lit[]): string {
  const { top, tall, pitch } = rowsOf(lit.length);
  const round = (n: number): string => String(Number(n.toFixed(2)));
  return lit
    .map((each, at) => {
      const x = WINDOW.left + (at % WINDOWS_A_ROW) * WINDOW.pitch;
      const y = top + Math.floor(at / WINDOWS_A_ROW) * pitch;
      const ink = { busy: "lit busy", lit: "lit", faint: "faint" }[each];
      return `<rect class="${ink}" x="${round(x)}" y="${round(y)}" width="${WINDOW.wide}" height="${round(tall)}" rx="1"/>`;
    })
    .join("");
}

/** What a storey's drawing shows beside its windows. */
interface Drawn {
  readonly roof: boolean;
  readonly ground: Storey["ground"];
  /** Whether something on it is worth a look, which its diamond says. */
  readonly worth: boolean;
}

/** A storey: its walls, the roof on the top one, the ground where it lies, a window a device. */
function storey(lit: readonly Lit[], { roof, ground, worth }: Drawn): string {
  const earth = { top: "M0 3h7M73 3h7", foot: "M0 41h7M73 41h7" };
  return [
    '<svg class="storey" viewBox="0 0 80 44" aria-hidden="true">',
    roof ? '<path class="wall" d="M1 3 40 -19 79 3"/>' : "",
    '<rect class="wall" x="7" y="3" width="66" height="38"/>',
    ground === undefined ? "" : `<path class="earth" d="${earth[ground]}"/>`,
    windows(lit),
    worth ? '<path class="worth" d="M73 -4 79 2 73 8 67 2z"/>' : "",
    "</svg>",
  ].join("");
}

/** The line in: the modem, its lights, and the line leaving it. */
function lineIn(worth: boolean): string {
  return [
    '<svg class="storey" viewBox="0 0 80 44" aria-hidden="true">',
    '<rect class="wall" x="27" y="6" width="26" height="18" rx="3"/>',
    '<circle class="lit" cx="34" cy="15" r="1.8"/><circle class="lit" cx="40" cy="15" r="1.8"/>',
    '<circle class="dim" cx="46" cy="15" r="1.8"/>',
    '<path class="wall" d="M40 24V44"/>',
    worth ? '<path class="worth" d="M57 0 63 6 57 12 51 6z"/>' : "",
    "</svg>",
  ].join("");
}

/** The three arcs of a signal, the nearest first. */
const ARCS = [
  "M5.2 10.4a4 4 0 0 1 5.6 0",
  "M3 8.2a7.1 7.1 0 0 1 10 0",
  "M0.9 6a10.1 10.1 0 0 1 14.2 0",
] as const;

const PLUG =
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path class="sig lit" d="M8 15V10.5M4.5 6.5h7v2a3.5 3.5 0 0 1-7 0zM6.2 6.5V2.5M9.8 6.5V2.5"/></svg>';

/** A device's own mark: how well it is heard, three arcs at most, or a plug on a wire. */
function signal(heard: Signal): string {
  if (heard === "wired") {
    return PLUG;
  }
  const arcs = ARCS.map(
    (arc, at) => `<path class="sig${at < heard ? " lit" : ""}" d="${arc}"/>`,
  ).join("");
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><circle class="sig lit" cx="8" cy="13" r="1.3"/>${arcs}</svg>`;
}

/** A device off the network: its signal's shape with nothing lit, since nothing hears it. */
const OFF = [
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true">',
  '<circle class="sig" cx="8" cy="13" r="1.3"/>',
  ...ARCS.map((arc) => `<path class="sig" d="${arc}"/>`),
  "</svg>",
].join("");

/** A flame, which a thermostat heating or set to heat wears. */
const FLAME =
  "M8 14.5c-2.9 0-4.6-2-4.6-4.5 0-2.6 2-3.8 2.6-6.5 1.3 1 1.7 2.4 1.6 3.6 1-0.6 1.6-1.6 1.7-2.8 1.9 1.5 3.3 3.5 3.3 5.7 0 2.5-1.7 4.5-4.6 4.5z";
/** A snowflake, which a thermostat cooling or set to cool wears: three strokes, tipped. */
const FLAKE =
  "M8 1.5v13M2.4 4.75l11.2 6.5M2.4 11.25l11.2-6.5M6.3 2.6 8 4.2l1.7-1.6M6.3 13.4 8 11.8l1.7 1.6";

/**
 * What a device is doing, as one shape: a flame or a snowflake, lit while
 * it heats or cools and unlit at rest; a screen, aglow while the TV is on,
 * dark with its standby light while it waits.
 */
const DOINGS: { readonly [mark in Doing["mark"]]: string } = {
  heat: `<path class="sig lit" d="${FLAME}"/>`,
  "heat-off": `<path class="sig" d="${FLAME}"/>`,
  cool: `<path class="sig lit" d="${FLAKE}"/>`,
  "cool-off": `<path class="sig" d="${FLAKE}"/>`,
  "screen-on":
    '<rect class="sig lit glow" x="1.5" y="2.5" width="13" height="9" rx="1.2"/><path class="sig lit" d="M5.5 14h5"/>',
  "screen-off":
    '<rect class="sig" x="1.5" y="2.5" width="13" height="9" rx="1.2"/><path class="sig" d="M5.5 14h5"/><circle class="sig lit" cx="12.3" cy="9.4" r="0.9"/>',
};

/** What a device is doing, a mark that says its word, aloud and on a pointer's hover. */
function doing({ mark, word }: Doing): string {
  const said = escaped(word);
  return `<svg class="mk doing" viewBox="0 0 16 16" role="img" aria-label="${said}"><title>${said}</title>${DOINGS[mark]}</svg>`;
}

/** The marks the line in's rows wear: down, up and when it was last tested. */
const DOWN =
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path class="sig lit" d="M8 2v11M3.5 8.5 8 13l4.5-4.5"/></svg>';
const UP =
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path class="sig lit" d="M8 14V3M3.5 7.5 8 3l4.5 4.5"/></svg>';
const CLOCK =
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><circle class="sig lit ring" cx="8" cy="8" r="6"/><path class="sig lit" d="M8 4.5V8l2.5 1.5"/></svg>';

/** How long a meter's rail is, in its own units. */
const RAIL = 60;

/** A meter: a rail, filled as far as `share` of it. */
function meter(share: number): string {
  const filled = Number((RAIL * share).toFixed(1));
  return `<svg class="meter" viewBox="0 0 ${RAIL} 8" aria-hidden="true"><rect class="rail" x="0" y="2.5" width="${RAIL}" height="3" rx="1.5"/><rect class="fill" x="0" y="1" width="${filled}" height="6" rx="2"/></svg>`;
}

/** The stops of a trace: the same house, small. */
const STOPS: { readonly [mark in Mark]: string } = {
  device: '<rect class="lit busy" x="7" y="5" width="13" height="18" rx="2"/>',
  roof: '<path class="wall" d="M3 12 15 3 27 12"/><rect class="wall" x="6" y="12" width="18" height="11"/>',
  floor: '<rect class="wall" x="6" y="8" width="18" height="12"/>',
  ground:
    '<rect class="wall" x="6" y="9" width="18" height="12"/><path class="earth" d="M1 9h5M24 9h5"/>',
  switch:
    '<rect class="wall" x="4" y="10" width="22" height="8" rx="1.5"/><path class="earth" d="M9 14h2M14 14h2M19 14h2"/>',
  modem:
    '<rect class="wall" x="7" y="9" width="16" height="10" rx="2.5"/><circle class="lit" cx="11.5" cy="14" r="1.2"/><circle class="lit" cx="15" cy="14" r="1.2"/><circle class="dim" cx="18.5" cy="14" r="1.2"/>',
  world:
    '<circle class="wall" cx="15" cy="14" r="8"/><path class="wall" d="M7 14h16M15 6c-4 4-4 12 0 16M15 6c4 4 4 12 0 16"/>',
};

/** One stop of a trace, by what it is. */
function stop(mark: Mark): string {
  return `<svg class="stop" viewBox="0 0 30 28" aria-hidden="true">${STOPS[mark]}</svg>`;
}

/** A strip's units: each bar's pitch and the gap after it, the strip's height, a hollow's edge. */
const STRIP = { pitch: 4, gap: 1.4, tall: 16, edge: 0.3 } as const;
/** How many narrow bars' room a wide channel's bar takes. */
const WIDE_ROOM = 2;

/**
 * A strip of the modem's channels, a bar each: by its reading, whole where
 * it loses data, hollow where the modem gave none, and twice as wide for a
 * wide channel, which carries far more than a narrow one. It says its
 * channels in words too, since the row's own words say only how fast.
 */
function strip(bars: readonly Bar[], said: string): string {
  const fixed = (n: number): number => Number(n.toFixed(1));
  const rooms = bars.map((bar) => (bar.wide ? WIDE_ROOM : 1));
  const drawn = bars
    .map((bar, at) => {
      const tall = fixed(STRIP.tall * bar.share);
      const y = fixed(STRIP.tall - tall);
      const x = rooms.slice(0, at).reduce((sum, each) => sum + each, 0) * STRIP.pitch;
      const wide = fixed((rooms[at] ?? 1) * STRIP.pitch - STRIP.gap);
      return bar.state === "unread"
        ? `<rect class="none" x="${x + STRIP.edge}" y="${y + STRIP.edge}" width="${fixed(wide - 2 * STRIP.edge)}" height="${tall - STRIP.edge}" rx="0.5"/>`
        : `<rect class="${bar.state === "losing" ? "bad" : "ok"}" x="${x}" y="${y}" width="${wide}" height="${tall}" rx="0.6"/>`;
    })
    .join("");
  const room = rooms.reduce((sum, each) => sum + each, 0);
  return `<svg class="chan" style="--bars: ${room}" viewBox="0 0 ${room * STRIP.pitch} ${STRIP.tall}" role="img" aria-label="${escaped(said)}">${drawn}</svg>`;
}

export { CLOCK, DOWN, doing, LOOK, lineIn, meter, OFF, signal, stop, storey, strip, UP };

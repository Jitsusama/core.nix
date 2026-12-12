// The marks, alike wherever they're drawn: the hull that is the disk, its
// water standing where the disk's use is and the ring on its side where
// Joel's line is; a class as its crate, as large as what the class holds,
// a tick at its line and gold for what is past it; the small crate of a row
// inside its line; and, in a row opened, the 16px marks its lines open with
// and the meters, strips of bars and shares its figures are drawn as. Gold
// means one thing on every one of them: past a line. Each is markup alone,
// so every case is tried in Node (tests/marks.test.ts); their inks are
// rows.css's.

import type { Account, Cargo } from "./model.ts";

/** A row's drawing: its box, in the units every one of them is drawn in. */
const BOX = { wide: 80, tall: 44 } as const;

/**
 * The hull in section, in those units: its rail and its keel, where its sides stand at the
 * rail, and how far each leans in for each unit down.
 */
const HULL = { rail: 2, keel: 41, port: 6, starboard: 74, lean: 7.5 / 35.5, bilge: 37.5 } as const;
/** How far the ring of Joel's line reaches each side of the hull's skin. */
const RING = { round: 3.2, reach: 4.6 } as const;

/** A crate's sides: the least a class is drawn at, and the side of the largest. */
const CRATE = { least: 9, most: 38, middle: 40, level: 22, tick: 4 } as const;

/** The small crate of a row inside its line: its box, and where its floor is. */
const SMALL = { side: 11, edge: 2.5, floor: 13.5 } as const;

/** A meter's measures: how wide a share's and a load's are, and how tall both. */
const METER = { share: 60, load: 96, tall: 10, over: 1.04, clear: 0.4 } as const;

/** A strip of bars: each bar's slot and width, and the least height one is drawn at. */
const BARS = { slot: 4.8, wide: 3.4, least: 1.2, tall: 18 } as const;

/** The drive's mark: how many slots it shows, and where they stand. */
const SLOTS = { count: 9, from: 20, step: 4.6 } as const;

/** A measure as a drawing writes it, to a tenth of a unit. */
function px(value: number): string {
  return value.toFixed(1);
}

/** A share kept between nothing and all. */
function within(share: number): number {
  return Math.min(1, Math.max(0, share));
}

/** A row's drawing, holding `shapes`. */
function drawn(shapes: string): string {
  return `<svg class="drawn" viewBox="0 0 ${BOX.wide} ${BOX.tall}" aria-hidden="true">${shapes}</svg>`;
}

/** How far down the hull a `share` of the disk stands, the keel at none and the rail at all. */
function levelOf(share: number): number {
  return HULL.keel - (HULL.keel - HULL.rail) * within(share);
}

/** Where the hull's sides stand at `level`, port then starboard. */
function sidesAt(level: number): readonly [number, number] {
  const lean = (level - HULL.rail) * HULL.lean;
  return [HULL.port + lean, HULL.starboard - lean];
}

/**
 * The hold's row: the hull in section, the water inside it as high as the disk is full,
 * waves outside it at that level, the ring on its side where Joel's line is, and in gold
 * what stands over that line.
 */
function hullMark(account: Account): string {
  const { line } = account;
  // What is stowed is drawn from the bilge's turn up, so a disk nearly empty still shows some.
  const level = Math.min(levelOf(account.used / account.size), HULL.bilge);
  const [port, starboard] = sidesAt(level);
  const bilge = "L66.5 37.5Q65.6 41 62 41H18Q14.4 41 13.5 37.5z";
  const water = `<path class="lit" d="M${px(port)} ${px(level)}H${px(starboard)}${bilge}"/>`;
  const sea = `<path class="sea" d="M-2 ${px(level)}q2-2 4 0t4 0M74 ${px(level)}q2-2 4 0t4 0"/>`;
  const wall = '<path class="wall" d="M6 2H74L66.5 37.5Q65.6 41 62 41H18Q14.4 41 13.5 37.5z"/>';
  if (line === null) {
    return drawn(water + wall + sea);
  }
  const marked = levelOf(line.may / account.size);
  const [left, right] = sidesAt(marked);
  const over =
    line.over > 0
      ? `<path class="over" d="M${px(port)} ${px(level)}H${px(starboard)}L${px(right)} ${px(marked)}H${px(left)}z"/>`
      : "";
  const ring = `<circle class="wall" cx="${px(right)}" cy="${px(marked)}" r="${RING.round}"/><path class="wall" d="M${px(right - RING.reach)} ${px(marked)}h${RING.reach * 2}"/>`;
  return drawn(water + over + wall + sea + ring);
}

/**
 * A class as its crate: its side by what it holds against `largest`, the most any row of its
 * disk holds, so the crates read against each other; a tick each side where its line is; and
 * what it holds past that line in gold over it. A class within its line is filled as far as
 * it holds, under its tick, and one held to no line is filled whole with no tick.
 */
function crate(row: Cargo, largest: number): string {
  const share = largest > 0 ? row.holds / largest : 0;
  const side = Math.max(CRATE.least, CRATE.most * Math.sqrt(within(share)));
  const x = CRATE.middle - side / 2;
  const y = CRATE.level - side / 2;
  const foot = y + side;
  const top = Math.max(row.holds, row.may ?? 0, 1);
  const level = (row.holds / top) * side;
  const mark = row.may === null ? null : (row.may / top) * side;
  const held = Math.min(level, mark ?? level);
  const box = `x="${px(x)}" width="${px(side)}"`;
  const over =
    mark !== null && row.over > 0
      ? `<rect class="over" ${box} y="${px(y)}" height="${px(side - mark)}"/>`
      : "";
  const ticks =
    mark === null
      ? ""
      : `<path class="wall" d="M${px(x - CRATE.tick)} ${px(foot - mark)}h${CRATE.tick}M${px(x + side)} ${px(foot - mark)}h${CRATE.tick}"/>`;
  return drawn(
    `<rect class="lit" ${box} y="${px(foot - held)}" height="${px(held)}"/>${over}<rect class="wall" ${box} y="${px(y)}" height="${px(side)}"/>${ticks}`,
  );
}

/**
 * The small crate of a row inside its line: the box is its line and what fills it what the
 * class holds of it. A row held to no line is filled whole, and its box is drawn faint.
 */
function small(row: Cargo): string {
  const part = row.may === null || row.may === 0 ? 1 : within(row.holds / row.may);
  const box = `x="${SMALL.edge}" width="${SMALL.side}"`;
  const tall = SMALL.side * part;
  const edge = row.may === null ? "edge" : "edge held-to";
  return `<svg class="mk small" viewBox="0 0 16 16" aria-hidden="true"><rect class="held" ${box} y="${px(SMALL.floor - tall)}" height="${px(tall)}"/><rect class="${edge}" ${box} y="${SMALL.edge}" height="${SMALL.side}"/></svg>`;
}

/** The fold's row: crates stowed away, drawn dim. */
const STOWED = drawn(
  [
    [8, 23, 18],
    [28, 29, 12],
    [42, 25, 16],
    [60, 31, 10],
    [30, 17, 10],
    [46, 14, 9],
  ]
    .map(([x, y, side]) => `<rect class="dim" x="${x}" y="${y}" width="${side}" height="${side}"/>`)
    .join(""),
);

/**
 * The drive's row: the drive on its pins, and of its slots as many lit as its rated life is
 * used, one at the least once any is, and none where it hasn't said.
 */
function driveMark(usedPercent: number | null): string {
  const used = usedPercent === null ? 0 : within(usedPercent / 100);
  const lit = used > 0 ? Math.max(1, Math.round(used * SLOTS.count)) : 0;
  const slots = Array.from({ length: SLOTS.count }, (_, at) => {
    const x = px(SLOTS.from + at * SLOTS.step);
    return `<rect class="${at < lit ? "lit busy" : "dim"}" x="${x}" y="21" width="3" height="7" rx="0.6"/>`;
  });
  return drawn(
    `<rect class="wall" x="14" y="13" width="52" height="22" rx="2"/><path class="wall" d="M20 35v5M26 35v5M32 35v5M38 35v5"/>${slots.join("")}`,
  );
}

/** A 16px mark of one path, which a line inside an opened row opens with. */
function mk(path: string): string {
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path d="${path}"/></svg>`;
}

/** Open water: what the disk has left. */
const WATER = mk("M2 9q1.5-2 3 0t3 0 3 0 3 0M2 12.5q1.5-2 3 0t3 0 3 0 3 0");
/** A load line's scale: what the disk is held to. */
const SCALE = mk("M8 2v12M4.5 5h7M4.5 11h7");
/** A table: how the filesystem itself counts. */
const TABLE = mk("M3 3h10v10H3zM3 7h10M7 7v6");
/** A box: a folder. */
const FOLDER = mk("M2.5 5.5 8 2.5l5.5 3v6L8 14.5l-5.5-3zM2.5 5.5 8 8.5l5.5-3M8 8.5v6");
/** A link: a root that keeps the store. */
const LINK = mk(
  "M6.5 9.5a3 3 0 0 0 4.2 0l2-2a3 3 0 0 0-4.2-4.2l-.8.8M9.5 6.5a3 3 0 0 0-4.2 0l-2 2a3 3 0 0 0 4.2 4.2l.8-.8",
);
/** A pen: what writes. */
const PEN = mk("M3 13l.6-3L11 2.6l2.4 2.4L6 12.4zM9.6 4l2.4 2.4");
/** A heart: how worn a drive is. */
const HEART = mk("M8 13.5C3.5 10.4 2 8.2 2 6a3 3 0 0 1 6-1 3 3 0 0 1 6 1c0 2.2-1.5 4.4-6 7.5z");
/** Two arrows passing: what was swapped. */
const SWAP = mk("M2.5 5.5h10l-2.5-2.5M13.5 10.5h-10l2.5 2.5");
/** The diamond of what is worth a look, before its words. */
const LOOK =
  '<svg class="dia" viewBox="0 0 10 10" aria-hidden="true"><path d="M5 0.6 9.4 5 5 9.4 0.6 5z"/></svg>';

/**
 * How loaded a thing is against its line, as a meter: cream as far as the line, a tick at
 * the line, and gold past it. The longer of the two takes the meter's length, less a little.
 */
function load(holds: number, may: number): string {
  const top = Math.max(holds, may, 1) * METER.over;
  const at = (may / top) * METER.load;
  const to = (holds / top) * METER.load;
  const past =
    to > at + METER.clear
      ? `<rect class="over" x="${px(at)}" y="2" width="${px(to - at)}" height="6" rx="1"/>`
      : "";
  return `<svg class="meter load" viewBox="0 0 ${METER.load} ${METER.tall}" aria-hidden="true"><rect class="rail" x="0" y="3.5" width="${METER.load}" height="3" rx="1.5"/><rect class="held" x="0" y="2" width="${px(Math.min(to, at))}" height="6" rx="2"/>${past}<path class="tick" d="M${px(at)} 0v10"/></svg>`;
}

/** A share of a whole, as a meter filled that far. */
function shareOf(part: number, whole: number): string {
  const filled = whole > 0 ? within(part / whole) * METER.share : 0;
  return `<svg class="meter" viewBox="0 0 ${METER.share} 8" aria-hidden="true"><rect class="rail" x="0" y="2.5" width="${METER.share}" height="3" rx="1.5"/><rect class="held" x="0" y="1" width="${px(filled)}" height="6" rx="2"/></svg>`;
}

/** One bar of a strip: its size, and how it's drawn apart from the rest. */
interface Bar {
  /** What it stands for, or nothing where its place is kept empty. */
  readonly size: number | undefined;
  /** In gold, as past a line, or hollow, as the odd one of its strip. */
  readonly drawn?: "gold" | "hollow";
}

/** Like things side by side: a bar each, to one scale, a place left empty where one is missing. */
function bars(strip: readonly Bar[]): string {
  const most = Math.max(1, ...strip.map((bar) => bar.size ?? 0));
  const wide = strip.length * BARS.slot;
  const rects = strip.map((bar, at) => {
    if (bar.size === undefined) {
      return "";
    }
    const tall = Math.max(BARS.least, (bar.size / most) * BARS.tall);
    return `<rect class="${bar.drawn ?? "plain"}" x="${px(at * BARS.slot + (BARS.slot - BARS.wide) / 2)}" y="${px(BARS.tall - tall)}" width="${BARS.wide}" height="${px(tall)}" rx="0.6"/>`;
  });
  return `<svg class="strip" viewBox="0 0 ${px(wide)} ${BARS.tall}" width="${px(wide)}" height="${BARS.tall}" aria-hidden="true">${rects.join("")}</svg>`;
}

export type { Bar };
export {
  bars,
  CRATE,
  crate,
  driveMark,
  FOLDER,
  HEART,
  hullMark,
  LINK,
  LOOK,
  load,
  PEN,
  SCALE,
  STOWED,
  SWAP,
  shareOf,
  small,
  TABLE,
  WATER,
};

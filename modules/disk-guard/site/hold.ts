// The hold, in section: the one drawing of the disk's page, under its head. The
// machines page stands each machine as a pier filled as far as its disk is;
// this goes below deck. The hull's inside is the disk, to scale by area:
// each class a crate stowed from the keel up, the largest lowest, over the
// filesystem's own as ballast; what a crate holds past what its class may
// is piled over a line of its own and washed in red lead. The load line,
// Joel's, is painted across the hold with its disc on the hull, the guard's
// own budget is an older mark lower down, and the sea stands outside where
// the disk's use is, so how near the water is to the line is the first
// thing seen. The crates are as the guard last counted them and the water
// is as the disk reads now, so once more has gone since the count than the
// classes held then, every crate is drawn that much smaller, the cargo
// stands at the water and never over it, and the hold says what has gone.
// No word of it stands over the hull's rail, however full the disk: the
// room over the rail is the disks' row's (site.css), so a figure the water
// or a line would lift there is written under the line or under the swell.
//
// It is drawn for the width it's given, wide with its figures beside the
// hull and narrow with them inside it, never one scaled to the other, and
// a crate's name is drawn only where its estimated box fits inside the
// crate. The whole of it is hidden from a screen reader by the figure it's
// drawn in, since the manifest under it says every crate in words.

import { type Account, type Cargo, TWENTIETH } from "./model.ts";
import { gib, setPoint, size } from "./words.ts";

const ESCAPES: { readonly [character: string]: string } = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
};

/** The drawing's measures, in its own units, which are the page's pixels. */
const HOLD = {
  /** How tall the hull's inside is, which stands for the whole disk. */
  tall: 232,
  /** The room over it for the deck, and under it for the bilge and keel. */
  over: 30,
  under: 26,
  /** How far over the deck the hull's rail stands. */
  rail: 13,
  /** From this width up the figures stand beside the hull. */
  wide: 720,
  /** The room each side of a wide hull, for its figures, and the most its inside spans. */
  beside: 168,
  most: 640,
  /** The room each side of a narrow hull, and the most its inside spans. */
  margin: 22,
  mostNarrow: 460,
  /** How far the hull's skin stands off its inside, and how round its bilge turns. */
  skin: 12,
  bilge: 34,
  /** How far the deck runs in from each side before the hatch, as a share of the hold. */
  deck: 0.16,
} as const;

/** How wide a letter of a crate's name and a digit of its size are taken to be, in pixels. */
const NAME_WIDE = 6.7;
const NOTE_WIDE = 7.4;
/** The least room a name keeps from its crate's sides, and the least height a line of it needs. */
const INSET = 8;
const LINE = 22;
const LINES = 46;
/**
 * How far over its lower line a label stands: its name's line is 16 over that, and the
 * name's letters reach 14 over their own, as a browser boxes them.
 */
const LABEL_TALL = 30;
/**
 * How far under the water's line a label's lower line is where it stands under the swell:
 * the swell's last line is 14 under the water's and rolls 2 under that, and the name
 * keeps 4 clear of it, as one written under Joel's line does of that.
 */
const SUNK = 50;

/** One crate in the hold: a row of the manifest, placed. */
interface Crate {
  readonly key: string;
  readonly name: string;
  readonly holds: number;
  /** The share of it past what it may hold, from nothing to all of it. */
  readonly past: number;
  readonly ballast: boolean;
  readonly x: number;
  readonly y: number;
  readonly wide: number;
  readonly tall: number;
}

/** `text` safe to put in markup, as text or an attribute's value. */
function escaped(text: string): string {
  return text.replace(/[&<>"']/gu, (character) => ESCAPES[character] ?? character);
}

/** A measure as the drawing writes it, to a tenth of a pixel. */
function px(value: number): string {
  return value.toFixed(1);
}

/** The worst a tier's crates stray from square, for the bytes each holds. */
function worst(tier: readonly Cargo[], wide: number, perByte: number): number {
  const sum = tier.reduce((bytes, row) => bytes + row.holds, 0);
  const tall = (sum * perByte) / wide;
  return Math.max(
    ...tier.map((row) => {
      const across = (row.holds * perByte) / tall;
      return Math.max(across / tall, tall / across);
    }),
  );
}

function crateOf(row: Cargo, box: Pick<Crate, "x" | "y" | "wide" | "tall">): Crate {
  const past = row.holds === 0 ? 0 : Math.min(1, row.over / row.holds);
  return {
    key: row.key,
    name: row.name,
    holds: row.holds,
    past,
    ballast: row.kind === "own",
    ...box,
  };
}

/**
 * How much smaller than counted the classes' crates are drawn: the share of what they
 * held then that the disk stores now, once that is less, and whole otherwise.
 */
function shrunk(account: Account): number {
  const counted = account.divided + account.cleared;
  return account.cleared > 0 && counted > 0 ? account.divided / counted : 1;
}

/**
 * Stows `account`'s cargo in a hold `wide` by `tall` standing for the whole
 * disk, each crate's area its share of it: the filesystem's own across the
 * keel, then tier on tier from the largest, each tier taking crates while
 * that leaves them nearer square, as a squarified treemap fills a strip. Its
 * place comes from sizes alone, so a crate keeps it from reading to reading.
 * All but the filesystem's own are drawn as `shrunk` has them, which is
 * smaller than they hold once the count holds more than the disk stores, so
 * the cargo's top is where the disk's use is whatever has gone since.
 */
function stowed(account: Account, wide: number, tall: number): readonly Crate[] {
  const { cargo } = account;
  const perByte = (wide * tall) / account.size;
  const crates: Crate[] = [];
  let floor = tall;
  for (const ballast of cargo.filter((row) => row.kind === "own" && row.holds > 0)) {
    const deep = (ballast.holds * perByte) / wide;
    floor -= deep;
    crates.push(crateOf(ballast, { x: 0, y: floor, wide, tall: deep }));
  }
  return [...crates, ...tiered(cargo, wide, floor, perByte * shrunk(account))];
}

/**
 * The crates over the ballast, tier on tier up from `floor`, at `perByte` pixels a byte:
 * none where that is nothing or no number, as of a record that divides nothing while its
 * classes are counted, since a crate drawn to no scale has no place and no size to write.
 */
function tiered(
  cargo: readonly Cargo[],
  wide: number,
  from: number,
  perByte: number,
): readonly Crate[] {
  if (!(perByte > 0)) {
    return [];
  }
  const crates: Crate[] = [];
  let floor = from;
  const rest = cargo.filter((row) => row.kind !== "own" && row.holds > 0);
  let at = 0;
  while (at < rest.length) {
    const tier = rest.slice(at, at + 1);
    at += 1;
    for (let next = rest[at]; next !== undefined; next = rest[at]) {
      if (worst([...tier, next], wide, perByte) > worst(tier, wide, perByte)) {
        break;
      }
      tier.push(next);
      at += 1;
    }
    const sum = tier.reduce((bytes, row) => bytes + row.holds, 0);
    const deep = (sum * perByte) / wide;
    floor -= deep;
    let x = 0;
    for (const row of tier) {
      const across = (row.holds * perByte) / deep;
      crates.push(crateOf(row, { x, y: floor, wide: across, tall: deep }));
      x += across;
    }
  }
  return crates;
}

/** Where the hull stands in a drawing `width` wide. */
interface Frame {
  readonly width: number;
  readonly height: number;
  readonly narrow: boolean;
  /** The hull's inside: its left, its top, how wide and how tall. */
  readonly x: number;
  readonly y: number;
  readonly wide: number;
  readonly tall: number;
}

function frameFor(width: number): Frame {
  const narrow = width < HOLD.wide;
  const wide = narrow
    ? Math.min(width - 2 * HOLD.margin, HOLD.mostNarrow)
    : Math.min(width - 2 * HOLD.beside, HOLD.most);
  return {
    width,
    height: HOLD.over + HOLD.tall + HOLD.under,
    narrow,
    x: (width - wide) / 2,
    y: HOLD.over,
    wide,
    tall: HOLD.tall,
  };
}

/** A line of small waves from `from` to `to` at `y`. */
function wave(from: number, to: number, y: number): string {
  const crests = Math.max(1, Math.floor((to - from) / 16));
  return `M${px(from)} ${px(y)}q4 -3 8 0${"t8 0".repeat(crests * 2 - 1)}`;
}

/** The sea outside the hull, standing where the disk's use is: its waves, and the swell under. */
function sea(frame: Frame, level: number): string {
  const port = frame.x - HOLD.skin - 5;
  const starboard = frame.x + frame.wide + HOLD.skin + 5;
  const sides = [
    [0, port],
    [starboard, frame.width],
  ].filter(([from = 0, to = 0]) => to - from > 12);
  return sides
    .map(([from = 0, to = 0]) =>
      [0, 1, 2]
        .map(
          (under) => `<path class="wave swell-${under}" d="${wave(from, to, level + under * 7)}"/>`,
        )
        .join(""),
    )
    .join("");
}

/**
 * The hull in section: its skin round the hold, turning at the bilge to a flat bottom over
 * its keel, its frames between the skin and the hold, and the deck running in from each
 * side to the hatch's coaming, the hold open under the hatch.
 */
function hull(frame: Frame): string {
  const left = frame.x - HOLD.skin;
  const right = frame.x + frame.wide + HOLD.skin;
  const rail = frame.y - HOLD.rail;
  const foot = frame.y + frame.tall + HOLD.skin;
  const turn = HOLD.bilge;
  const middle = frame.x + frame.wide / 2;
  const reach = frame.wide * HOLD.deck;
  const skin = `M${px(left)} ${px(rail)}V${px(foot - turn)}A${turn} ${turn} 0 0 0 ${px(left + turn)} ${px(foot)}H${px(right - turn)}A${turn} ${turn} 0 0 0 ${px(right)} ${px(foot - turn)}V${px(rail)}`;
  const deck = `M${px(left)} ${px(frame.y)}H${px(frame.x + reach)}v-9M${px(right)} ${px(frame.y)}H${px(frame.x + frame.wide - reach)}v-9`;
  const frames: string[] = [];
  for (let y = frame.y + 26; y < foot - turn; y += 26) {
    frames.push(`M${px(left)} ${px(y)}h${HOLD.skin - 3}M${px(right)} ${px(y)}h-${HOLD.skin - 3}`);
  }
  for (let x = left + turn + 8; x < right - turn; x += 26) {
    frames.push(`M${px(x)} ${px(foot)}v-${HOLD.skin - 3}`);
  }
  return `<path class="frames" d="${frames.join("")}"/>
<path class="hull" d="${skin}"/>
<path class="deck" d="${deck}"/>
<path class="keel" d="M${px(middle - 30)} ${px(foot)}v7h60v-7"/>`;
}

/** `name` over two lines, broken at the space nearest its middle, where it has one. */
function halved(name: string): readonly [string, string] | undefined {
  const spaces = [...name.matchAll(/ /gu)].map((space) => space.index);
  const middle = name.length / 2;
  const [at] = spaces.sort((one, other) => Math.abs(one - middle) - Math.abs(other - middle));
  return at === undefined ? undefined : [name.slice(0, at), name.slice(at + 1)];
}

/**
 * A crate's name and size, where their estimated boxes fit: in the taller of its two parts,
 * what it may hold or what's piled past that, so its own line never crosses its words; on
 * one line where the name fits, over two where that part is tall enough, and not at all
 * otherwise.
 */
function crateWords(crate: Crate, x: number, y: number): string {
  const piled = crate.tall * crate.past;
  const top = crate.past > 0.5 ? y : y + piled;
  const tall = crate.past > 0.5 ? piled : crate.tall - piled;
  const room = crate.wide - 2 * INSET;
  if (crate.ballast || tall < LINE) {
    return "";
  }
  const figure = gib(crate.holds);
  const note = figure.length * NOTE_WIDE;
  const left = px(x + INSET);
  const text = (voice: string, words: string, line: number): string =>
    `<text class="${voice}" x="${left}" y="${px(top + line)}">${escaped(words)}</text>`;
  const fits = (words: string): boolean => words.length * NAME_WIDE <= room;
  if (fits(crate.name)) {
    if (tall >= LINES && note <= room) {
      return text("name", crate.name, 21) + text("note", figure, 38);
    }
    const line = tall / 2 + 4.5;
    const beside =
      crate.name.length * NAME_WIDE + note + 3 * INSET <= room
        ? `<text class="note" x="${px(x + crate.wide - INSET)}" y="${px(top + line)}" text-anchor="end">${figure}</text>`
        : "";
    return text("name", crate.name, line) + beside;
  }
  const lines = halved(crate.name);
  if (lines === undefined || !lines.every(fits) || tall < LINES + 17 || note > room) {
    return "";
  }
  return text("name", lines[0], 21) + text("name", lines[1], 38) + text("note", figure, 55);
}

/** One crate: its box, the part piled past its own line washed over that line, and its words. */
function crateOfHold(crate: Crate, frame: Frame, cursor: string | null): string {
  const x = frame.x + crate.x;
  const y = frame.y + crate.y;
  // A hairline of the ground shows between crates, but never eats a thin one whole.
  const gap = Math.min(0.75, crate.wide / 4, crate.tall / 4);
  const across = crate.wide - 2 * gap;
  const box = `x="${px(x + gap)}" y="${px(y + gap)}" width="${px(across)}" height="${px(crate.tall - 2 * gap)}"`;
  if (crate.ballast) {
    const strokes: string[] = [];
    for (let at = 6; at + crate.tall < crate.wide; at += 9) {
      strokes.push(
        `M${px(x + at)} ${px(y + crate.tall - gap)}l${px(crate.tall - 2 * gap)} ${px(2 * gap - crate.tall)}`,
      );
    }
    return `<rect class="ballast" data-key="${escaped(crate.key)}" ${box}/><path class="shingle" d="${strokes.join("")}"/>`;
  }
  const on = crate.key === cursor ? " on" : "";
  const piled = Math.max(0, crate.tall * crate.past - gap);
  const past =
    crate.past > 0
      ? `<rect class="past" x="${px(x + gap)}" y="${px(y + gap)}" width="${px(across)}" height="${px(piled)}"/><path class="own-line" d="M${px(x + gap)} ${px(y + gap + piled)}h${px(across)}"/>`
      : "";
  return `<g class="crate${on}" data-key="${escaped(crate.key)}"><rect class="box" ${box}/>${past}${crateWords(crate, x, y)}<rect class="edge" ${box}/></g>`;
}

/** Where a label stands: its side's edge, its lower line, and which way it runs from there. */
interface Place {
  readonly x: number;
  readonly y: number;
  readonly anchor: "start" | "end";
}

/** A name over its figure, in the drawing's two voices, at `place`. */
function labelled(name: string, figure: string, place: Place): string {
  const at = `x="${px(place.x)}" text-anchor="${place.anchor}"`;
  return `<text class="name" ${at} y="${px(place.y - 16)}">${escaped(name)}</text><text class="note" ${at} y="${px(place.y)}">${escaped(figure)}</text>`;
}

/**
 * Whether a label whose lower line is at `y` would stand over the hull's rail. The room
 * over the rail is kept clear of every word, however full the disk: the disks' row lies
 * over it (site.css), and past it is the head's.
 */
function overRail(frame: Frame, y: number): boolean {
  return y - LABEL_TALL < frame.y - HOLD.rail;
}

/**
 * The lower line of what's in the hold, beside a wide hull: over the water, or under its
 * swell where over the water it would stand over the rail, as of a disk nearly full.
 */
function sounded(frame: Frame, level: number): number {
  return overRail(frame, level - 9) ? level + SUNK : level - 9;
}

/**
 * The lower line of the figure of Joel's line at `y`, beside a wide hull: over the line,
 * or under it where the water stands just over it and would cross the words, or where
 * over it would stand over the rail; and under the water's swell where the line is that
 * high and the water, at it or just under, would cross words written under it.
 */
function lineSaidAt(frame: Frame, y: number, level: number): number {
  const drowned = level < y - 4 && y - level < 40;
  if (!(drowned || overRail(frame, y - 9))) {
    return y - 9;
  }
  // Written under the line, the words reach 37 under it, and the waves roll 2 over theirs.
  return drowned || level >= y + 43 ? y + 34 : level + SUNK;
}

/** Joel's line across the hold, its disc on the hull, and its figure where there's room. */
function loadLine(account: Account, frame: Frame, level: number): string {
  const { line } = account;
  if (line === null) {
    return "";
  }
  const y = frame.y + frame.tall * (1 - Math.min(1, line.may / account.size));
  const wall = frame.x + frame.wide + HOLD.skin;
  const reach = frame.narrow ? 9 : 20;
  const figure = `${size(line.may)} · ${setPoint(line.may, account.size)}`;
  const from = frame.x - HOLD.skin - reach;
  const drawn = `<path class="load-line" d="M${px(from)} ${px(y)}H${px(wall + reach)}"/><circle class="disc" cx="${px(wall)}" cy="${px(y)}" r="7"/>`;
  if (frame.narrow) {
    // Inside the open hold, over the line, while the hold has that much room open.
    const open = y - frame.y;
    const words =
      open >= 26
        ? `<text class="name" x="${px(frame.x + frame.wide - 14)}" y="${px(y - 9)}" text-anchor="end">your line · <tspan class="note">${escaped(figure)}</tspan></text>`
        : "";
    return drawn + words;
  }
  const place: Place = { x: wall + reach + 8, y: lineSaidAt(frame, y, level), anchor: "start" };
  return drawn + labelled("your line", figure, place);
}

/** The guard's own budget for the disk's use: an older mark low on the hull, said quietly. */
function oldLine(account: Account, frame: Frame, level: number): string {
  const { budget } = account;
  if (budget === null || budget.may >= account.size) {
    return "";
  }
  const y = frame.y + frame.tall * (1 - budget.may / account.size);
  const tick = `<path class="old-line" d="M${px(frame.x - HOLD.skin - 9)} ${px(y)}h15"/>`;
  // Its words give way to the water's, which stand to the same side: over the water, or
  // from 20 to 53 under it where they are under the swell, with 4 kept between the two.
  const sunk = sounded(frame, level) > level;
  if (frame.narrow || (sunk ? y - level < SUNK + 17 : Math.abs(y - level) < 52)) {
    return tick;
  }
  const place: Place = { x: frame.x - HOLD.skin - 20, y: y + 20, anchor: "end" };
  return `${tick}<g class="quiet">${labelled("the guard's budget", size(budget.may), place)}</g>`;
}

/**
 * What has gone since the count, said in the open hold where a line of words stands
 * clear: between Joel's line and the water, over the cargo it is said of, else under
 * what's open, else over it. Clear is under the deck, over the water, and off Joel's
 * line and, in a narrow hold, off the line's own words, which stand over it inside the
 * hull. Where nowhere is, the hold says nothing of it, and the manifest's sum says it
 * at any width. Nothing while the count fits, to the tenth the page says sizes to.
 */
function gone(account: Account, frame: Frame, level: number, open: number): string {
  if (account.cleared < TWENTIETH) {
    return "";
  }
  const { line } = account;
  const marked =
    line === null ? null : frame.y + frame.tall * (1 - Math.min(1, line.may / account.size));
  const clear = (at: number): boolean => {
    const top = at - 12;
    const foot = at + 4;
    const offLine =
      marked === null || foot <= marked - (frame.narrow ? 22 : 2) || top >= marked + 2;
    return top >= frame.y + 2 && foot <= level - 2 && offLine;
  };
  const places = [...(marked === null ? [] : [marked + 16]), open + 18, open - 18];
  const y = places.find(clear);
  if (y === undefined) {
    return "";
  }
  const middle = frame.x + frame.wide / 2;
  return `<text class="note" x="${px(middle)}" y="${px(y)}" text-anchor="middle">${escaped(size(account.cleared))} <tspan class="name">gone since the count</tspan></text>`;
}

/** What's in the hold and what's open, said beside the water and in the open hold. */
function soundings(account: Account, frame: Frame, level: number): string {
  const open = level - frame.y;
  const middle = frame.x + frame.wide / 2;
  const at = frame.y + (frame.narrow ? 24 : open / 2 + 4);
  const room =
    open >= (frame.narrow ? 62 : 30)
      ? `<text class="note" x="${px(middle)}" y="${px(at)}" text-anchor="middle">${escaped(size(account.free))} <tspan class="name">open</tspan></text>${gone(account, frame, level, at)}`
      : "";
  if (frame.narrow) {
    return room;
  }
  const place: Place = { x: frame.x - HOLD.skin - 20, y: sounded(frame, level), anchor: "end" };
  return room + labelled("in the hold", size(account.used), place);
}

/**
 * The hold drawn `width` wide for `account`, the crate of the row the keys
 * are on marked: the sea, the hull, the cargo, then the lines over it.
 */
function holdOf(account: Account, width: number, cursor: string | null): string {
  const frame = frameFor(width);
  const level = frame.y + frame.tall * (1 - Math.min(1, account.used / account.size));
  const crates = stowed(account, frame.wide, frame.tall)
    .map((crate) => crateOfHold(crate, frame, cursor))
    .join("");
  return `<svg class="hold-drawn" width="${width}" height="${frame.height}" viewBox="0 0 ${width} ${frame.height}" data-width="${width}" aria-hidden="true">
${sea(frame, level)}
${hull(frame)}
${crates}
${oldLine(account, frame, level)}${loadLine(account, frame, level)}${soundings(account, frame, level)}
</svg>`;
}

export type { Crate };
export { escaped, frameFor, HOLD, holdOf, stowed };

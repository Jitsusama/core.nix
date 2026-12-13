// Which names the map says, and where each stands. A name stands only
// beside the cell the keys are on, each cell that needs him or is stuck, and
// the busiest others: eight at the whole web and, closer, a share of the
// marks in view that grows with the view, one in four two steps in and
// every one only at the closest; every other cell is a mark until he goes
// in. Each name is tried at 24 spots round its
// mark (spots.ts) and takes the nearest where nothing lies: no mark, no heavy
// line and no other name, and where its first letters stand by no mark but
// its own. A quiet name that finds no such spot is not said, so the
// web's dense middle keeps its lines. One that needs him, or the name the
// keys are on, is then tried a short way off its mark, on a hair of a leader
// (hairs.ts) that crosses nothing said: no other name, no other hair and no
// mark but its own. Near comes before long, so every cut of a name is tried
// by its mark before any is tried on a hair. A name that needs him and finds
// no such place either is not said in words: its ring says it, the foot
// counts it and `n` walks to it, as on a phone, which stands no name off its
// mark. Only the name the keys are on is said wherever it fits the ground,
// over the least of the web. No name lies over another, nor within a line's
// room of one: the keys' own takes its place and a name at rest gives way.

import { type Hair, type Led, runsClear, tangled } from "./hairs.ts";
import type { Box, Frame } from "./layout.ts";
import { groundOf, keepOf } from "./layout.ts";
import { coarse, type Point, type Run, stretchIn } from "./lines.ts";
import {
  type Naming,
  offOrder,
  offSpot,
  SPOTS,
  SPRIG,
  type Spot,
  shapeOf,
  spotsOf,
} from "./spots.ts";
import type { Web } from "./web.ts";
import { CLOSEST } from "./zoom.ts";

/** How many of the busiest other cells a desk's window names. */
const BUSIEST = 8;
/** How many names a phone says in all, the cursor's among them, and how many of an opened cell's neighbours. */
const PHONE_NAMES = 3;
/** How many of an opened cell's neighbours a desk's window names. */
const NEIGHBOURS = 12;
/** How near a line or a mark may come to a name's box, in px. */
const LINE_ROOM = 2;
const MARK_ROOM = 2;
/**
 * How near a name may come to a name, or to the hair of one, across and
 * down, in px: a line's room, as tall as a name stands, so two never read
 * as the two lines of one name stacked under a mark, nor as one line where
 * they stand in a row.
 */
const NAME_ROOM = 19;
/**
 * How far a name's first letters keep from every mark but its own, in px:
 * a name is read as the mark's that stands where it starts, so no other
 * mark stands within this of its start, as far along it as this again.
 * It is past where a name at rest first stands off its own mark.
 */
const START_ROOM = 16;
/**
 * How far above the ground's foot the map starts to thin out under the foot's line
 * (site.css), in px: a name stands above it, where its letters are whole.
 */
const THINS = 22;
/** How many heavy lines a mark under a name counts as, where a name must lie over something. */
const MARK_WEIGHS = 5;

/** A name placed: where its words start, on their baseline, and the box they take. */
interface Named {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  readonly box: Box;
  /** Which of its spots it took, so it can keep it. */
  readonly spot: number;
  /** The hair from its mark's ring to it, where it stands off its mark. */
  readonly lead?: Hair;
  /** Which cut of its words it stands as, where a shorter one than its first was taken. */
  readonly cut?: number;
}

/** A mark as a name must keep clear of it: where it is on screen, and its radius there. */
interface Obstacle {
  readonly at: Point;
  readonly r: number;
}

/** What names are placed among. */
interface Among {
  readonly frame: Frame;
  readonly marks: readonly Obstacle[];
  /** Marks so faint a name may lie over them, as the cursor's own may; a hair still passes none. */
  readonly faint?: readonly Obstacle[];
  /** The heavy lines and the makings, which a name keeps off. */
  readonly lines: readonly Run[];
  /** The cursor's lit ties, which its own name keeps off too where it stands by its mark. */
  readonly lit?: readonly Run[];
  /**
   * The corners of the window the head keeps, from its top left, where they are other than
   * the ground the web was laid out clear of: closer, only what the head's ink takes.
   */
  readonly head?: readonly Box[];
  /** Where an opened cell's outline hangs, which no name may lie under. */
  readonly room: Box | null;
}

/** How near the view is, and the marks it holds in sight: closer, a larger share of those is named. */
interface Near {
  readonly z: number;
  readonly within: ReadonlySet<string>;
  /** The quiet names that came closer with him, which stay while their marks are in sight. */
  readonly came?: readonly string[];
}

/** The cells named at rest beside the cursor's: those that need him or are stuck, and the busiest. */
interface Chosen {
  /** Named in the page's text ink: each that needs him, then each stuck. */
  readonly urgent: readonly string[];
  /** Named quietly: the busiest others. */
  readonly minor: readonly string[];
}

/** The marks of `web` with a name, the busiest first, ties broken by id so the order holds. */
function busiest(web: Web, among: Iterable<string>): string[] {
  return [...among]
    .filter((id) => web.marks.get(id)?.cell !== null && web.marks.has(id))
    .sort((one, other) => {
      const by = (web.marks.get(other)?.degree ?? 0) - (web.marks.get(one)?.degree ?? 0);
      return by || (one < other ? -1 : 1);
    });
}

/**
 * How many of the busiest others are tried in a view `z` times in that
 * holds `marks` in sight, `urgent` of them needing him or stuck: eight at
 * the whole web; closer, what is left of the view's share of its marks
 * once those that need him are named, and never fewer than the eight; and
 * every one in view only at the closest the view goes. The share grows
 * evenly with the view from the whole web to there, so two steps closer
 * by key name one mark in four: the web's middle stays the web's, the
 * marks are what is seen first, and the words come as he goes closer for
 * them. A phone tries none at the whole web, and closer the same share.
 */
function tried(z: number, phone: boolean, marks = 0, urgent = 0): number {
  if (z >= CLOSEST) {
    return Number.POSITIVE_INFINITY;
  }
  const share = (z - 1) / (CLOSEST - 1);
  return Math.max(phone ? 0 : BUSIEST, Math.round(marks * share) - urgent);
}

/**
 * The cells the map names beside the cursor's own, which is named wherever
 * the keys are: each that needs him and each stuck, and on a desk the eight
 * busiest others. A phone names two, so three with the cursor's. In a view
 * `near` the whole web they are those in sight alone, those that need him
 * first and then the busiest there, a larger share of the marks in sight
 * the closer it is (tried), and with them each quiet name that came closer
 * with him: a view's share is of fewer marks the closer it is, and a name
 * once shown does not go for that.
 */
function chosen(web: Web, phone: boolean, cursor: string | null = null, near?: Near): Chosen {
  const seen = (id: string): boolean => near === undefined || near.within.has(id);
  const standing = (which: string): string[] =>
    [...web.marks.values()]
      .filter((mark) => mark.cell?.standing === which && !mark.cell.receptor && seen(mark.id))
      .map((mark) => mark.id);
  const all = [...standing("asks"), ...standing("stuck")];
  const quiet = tried(near?.z ?? 1, phone, near?.within.size, all.length);
  // A phone has room for so few that the cursor's own is never one of them.
  const urgent = phone ? all.filter((id) => id !== cursor).slice(0, quiet + PHONE_NAMES - 1) : all;
  const rest = [...web.marks.keys()].filter((id) => seen(id) && !all.includes(id));
  const top = busiest(web, rest).slice(0, quiet);
  const came = (near?.came ?? []).filter((id) => rest.includes(id) && !top.includes(id));
  return { urgent, minor: came.length === 0 ? top : busiest(web, [...top, ...came]) };
}

/** The neighbours of an opened cell the map names, the busiest first, `opened` left out. */
function neighbours(web: Web, near: ReadonlySet<string>, opened: string, phone: boolean): string[] {
  const others = [...near].filter((id) => id !== opened);
  return busiest(web, others).slice(0, phone ? PHONE_NAMES : NEIGHBOURS);
}

/** Whether two boxes lie over each other, or nearer than a name keeps from a name. */
function crowds(one: Box, other: Box): boolean {
  const across = Math.min(one.x1, other.x1) - Math.max(one.x0, other.x0);
  const down = Math.min(one.y1, other.y1) - Math.max(one.y0, other.y0);
  return across > -NAME_ROOM && down > -NAME_ROOM;
}

/**
 * Whether two names meet: their boxes crowd, the hair of either runs
 * through the other's box, or their hairs cross (hairs.ts's tangled).
 */
function meets(one: Led, other: Led): boolean {
  return crowds(one.box, other.box) || tangled(one, other, NAME_ROOM, NAME_ROOM);
}

/** Whether `run` passes through `box`, or within a line's room of it. */
function through(run: Run, { x0, y0, x1, y1 }: Box): boolean {
  const reach: Run = [x0 - LINE_ROOM, y0 - LINE_ROOM, x1 + LINE_ROOM, y1 + LINE_ROOM];
  return stretchIn(run, reach) !== undefined;
}

/** Whether `mark` lies under `box`, or within a mark's room of it. */
function under({ at: [x, y], r }: Obstacle, box: Box): boolean {
  const reach = r + MARK_ROOM;
  return x + reach > box.x0 && x - reach < box.x1 && y + reach > box.y0 && y - reach < box.y1;
}

/**
 * Whether `mark` stands by the start of `box`: within a start's room of
 * its first `span` px, the sprig before the keys' own name and its first
 * letters.
 */
function leads({ at: [x, y], r }: Obstacle, box: Box, span: number): boolean {
  const reach = r + START_ROOM;
  return x + reach > box.x0 && x - r < box.x0 + span && y + reach > box.y0 && y - reach < box.y1;
}

/** The ground a name is judged against, read once for all its spots. */
interface Judged {
  readonly among: Among;
  readonly ground: Box;
  /**
   * The ground a name or a hair may not enter: the corners the head keeps, and an opened
   * cell's outline. No name's box lies on one and no hair runs through one.
   */
  readonly shut: readonly Box[];
  /** Every mark a hair passes clear of, the faint ones too. */
  readonly passed: readonly Obstacle[];
}

/** `among` as a name is judged against it. */
function judgedOf(among: Among): Judged {
  const head = among.head ?? [keepOf(among.frame)];
  const shut = among.room === null ? head : [...head, among.room];
  const passed = among.faint === undefined ? among.marks : [...among.marks, ...among.faint];
  return { among, ground: groundOf(among.frame), shut, passed };
}

/**
 * Whether `box` is off the ground: outside it, on ground that is shut, or,
 * for a name's box, down where the map `thins` out.
 */
function off(box: Box, { ground, shut }: Judged, thins = THINS): boolean {
  const outside =
    box.x0 < ground.x0 - 4 ||
    box.x1 > ground.x1 + 4 ||
    box.y0 < ground.y0 - 6 ||
    box.y1 > ground.y1 - thins;
  return (
    outside ||
    shut.some(({ x0, y0, x1, y1 }) => box.x1 > x0 && box.x0 < x1 && box.y1 > y0 && box.y0 < y1)
  );
}

/**
 * Whether `box`, where `naming` would stand, is on the ground and over
 * none of the web, no mark and no heavy line, and starts by no mark but
 * its own: a name is read as the mark's it starts beside. The keys' own
 * may start by a faint mark, as it may lie over one: it wears its sprig,
 * and open ground is where a long name finds room.
 */
function open(box: Box, judged: Judged, { at: [gx, gy], here }: Naming): boolean {
  const { marks, lines } = judged.among;
  const span = START_ROOM + (here ? SPRIG : 0);
  const other = ({ at: [x, y] }: Obstacle): boolean => x !== gx || y !== gy;
  return !(
    off(box, judged) ||
    marks.some((mark) => under(mark, box)) ||
    marks.some((mark) => other(mark) && leads(mark, box, span)) ||
    lines.some((run) => through(run, box))
  );
}

/**
 * How much of the web lies under `box`, each heavy line and each mark as
 * several, counted no further than `most`: past it the box is no better.
 */
function lying(box: Box, { marks, lines }: Among, most: number): number {
  let web = 0;
  for (const mark of marks) {
    web += under(mark, box) ? MARK_WEIGHS : 0;
    if (web > most) {
      return web;
    }
  }
  for (const run of lines) {
    web += through(run, box) ? 1 : 0;
    if (web > most) {
      return web;
    }
  }
  return web;
}

/** `spot` of `naming`'s as a name placed there. */
function namedAt(naming: Naming, spot: number, { x, y, box, lead }: Spot): Named {
  return lead === undefined
    ? { id: naming.id, x, y, box, spot }
    : { id: naming.id, x, y, box, spot, lead };
}

/** What a place is asked before a name takes it: of its box, which is cheap, then of it whole. */
interface Asks {
  readonly wanted: (box: Box) => boolean;
  readonly takes: (found: Named) => boolean;
}

/** What a name asks of a place among the names `placed`: that it meets none of them. */
function apartFrom(placed: readonly Named[]): Asks {
  return {
    wanted: (box) => !placed.some((other) => crowds(box, other.box)),
    takes: (found) => !placed.some((other) => tangled(found, other, NAME_ROOM, NAME_ROOM)),
  };
}

/**
 * The first of the 24 spots by `naming`'s mark, the one it `kept` before
 * the rest and then the nearest first, whose box is on the ground and over
 * none of the web, and that `asks` lets it take; the cursor's own keeps
 * off its lit ties too, which leave the mark every way. What is cheap to
 * ask of a box is asked first.
 */
function byMark(naming: Naming, judged: Judged, asks: Asks, kept?: number): Named | undefined {
  const lit = judged.among.lit ?? [];
  const spots = spotsOf(naming, judged.among.frame.phone);
  const taken = (spot: number): Named | undefined => {
    const found = spots[spot];
    const free =
      found !== undefined &&
      asks.wanted(found.box) &&
      open(found.box, judged, naming) &&
      !lit.some((run) => through(run, found.box));
    const named = free ? namedAt(naming, spot, found) : undefined;
    return named !== undefined && asks.takes(named) ? named : undefined;
  };
  let named = kept !== undefined && kept < SPOTS ? taken(kept) : undefined;
  for (let spot = 0; spot < spots.length && named === undefined; spot += 1) {
    named = taken(spot);
  }
  return named;
}

/**
 * The nearest place off `naming`'s mark, on a hair no longer than a hair
 * runs (hairs.ts), the one it `kept` before the rest: its box on the
 * ground and over none of the web, its hair over no mark but its own and
 * through no ground that is shut, and `asks` letting it
 * take it. Only for a name that needs him or the keys' own, and never on
 * a phone, which has no room to stand a name off; nor for a mark that
 * isn't on the ground itself, as one under the head's words in a closer
 * view: no hair leads to a name from out of sight.
 */
function onHair(naming: Naming, judged: Judged, asks: Asks, kept?: number): Named | undefined {
  const { among } = judged;
  const { phone } = among.frame;
  const [gx, gy] = naming.at;
  const may = !phone && (naming.ringed || naming.here);
  if (!may || off({ x0: gx, y0: gy, x1: gx, y1: gy }, judged, 0)) {
    return undefined;
  }
  const others = judged.passed.filter(({ at: [x, y] }) => x !== gx || y !== gy);
  const stood = (at: number): Named | undefined => {
    const found = offSpot(naming, phone, at);
    const free =
      found?.lead !== undefined &&
      asks.wanted(found.box) &&
      open(found.box, judged, naming) &&
      runsClear(found.lead, others, judged.shut);
    const named = free ? namedAt(naming, at + SPOTS, found) : undefined;
    return named !== undefined && asks.takes(named) ? named : undefined;
  };
  let named = kept !== undefined && kept >= SPOTS ? stood(kept - SPOTS) : undefined;
  if (named !== undefined) {
    return named;
  }
  // Most places lie over the web: the ground read coarsely passes those by at once.
  const shape = shapeOf(naming, phone);
  const webbed = coarse(among.frame, among.lines, LINE_ROOM);
  for (const { at, dx, dy } of offOrder(shape)) {
    const [x0, y0] = [gx + dx, gy + dy];
    named = webbed(x0, y0, x0 + shape.wide, y0 + shape.tall) ? undefined : stood(at);
    if (named !== undefined) {
      return named;
    }
  }
  return undefined;
}

/**
 * Where the cursor's own `naming` stands by its mark where no place is
 * clear: on the ground, over the fewest of the names `placed`, which give
 * way to it, and then the least of the web. No other name is laid so.
 */
function least(naming: Naming, among: Among, placed: readonly Named[]): Named | undefined {
  const judged = judgedOf(among);
  let best: { readonly named: Named; readonly names: number; readonly web: number } | undefined;
  for (const [spot, found] of spotsOf(naming, among.frame.phone).entries()) {
    if (!off(found.box, judged)) {
      const names = placed.filter((other) => meets(found, other)).length;
      const fewer = best === undefined || names < best.names;
      // Only a box over no more names than the best so far is worth counting the web under.
      const most = fewer ? Number.POSITIVE_INFINITY : (best?.web ?? 0);
      const web = fewer || names === best?.names ? lying(found.box, among, most) : most;
      if (best === undefined || fewer || (names === best.names && web < best.web)) {
        best = { named: namedAt(naming, spot, found), names, web };
      }
    }
  }
  return best?.named;
}

/**
 * Where a name, given as its `cuts`, the longest first, stands clear among
 * what is `placed`: no mark, no heavy line and no other name under it, and
 * its hair across nothing said. Near comes before long: every cut is tried
 * by its mark, then every cut on a hair, so a shorter name by its mark
 * wins over a longer one far off. The spot it `kept` is taken again while
 * it is still where that rule puts it, so a name doesn't hop as the web
 * changes, a quiet name keeps no hair, and one whose mark's own ground has
 * cleared comes home. Nowhere, where nothing is clear.
 */
function clearly(
  cuts: readonly Naming[],
  judged: Judged,
  placed: readonly Named[],
  kept?: number,
): Named | undefined {
  const asks = apartFrom(placed);
  for (const where of [byMark, onHair]) {
    for (const [cut, naming] of cuts.entries()) {
      const named = where(naming, judged, asks, kept);
      if (named !== undefined) {
        return cut === 0 ? named : { ...named, cut };
      }
    }
  }
  return undefined;
}

/**
 * Where `naming` stands among what is `placed`: clear of everything, by
 * its mark or on a hair (`clearly`), or not at all. One that needs him is
 * then said by its ring alone, never laid over the web; only the cursor's
 * own is said wherever it fits the ground, over the least of it.
 */
function place(
  naming: Naming,
  among: Among,
  placed: readonly Named[],
  kept?: number,
): Named | undefined {
  const clear = clearly([naming], judgedOf(among), placed, kept);
  return clear ?? (naming.here ? least(naming, among, placed) : undefined);
}

/**
 * Each name of `names` placed among `among`, in their order, each keeping
 * clear of those before it. A name is given as its cuts, the longest
 * first, and stands as `clearly` finds it; one with no clear place for
 * any cut is left out.
 */
function placedCuts(
  names: readonly (readonly Naming[])[],
  among: Among,
  kept: ReadonlyMap<string, number> = new Map(),
): Named[] {
  const judged = judgedOf(among);
  const placed: Named[] = [];
  for (const cuts of names) {
    const stood = clearly(cuts, judged, placed, kept.get(cuts[0]?.id ?? ""));
    if (stood !== undefined) {
      placed.push(stood);
    }
  }
  return placed;
}

/**
 * The names of `standing` that give way to the cursor's own at `named`:
 * its own, each it would crowd, and each whose hair it would cross or
 * whose box its own hair would run through.
 */
function givingWay(named: Named | undefined, standing: readonly Named[], own: string): Set<string> {
  const met = standing.filter(
    (each) => each.id === own || (named !== undefined && meets(named, each)),
  );
  return new Set(met.map((each) => each.id));
}

/**
 * Where the cursor's name, as `naming` cuts it, stands clear of the web,
 * by its mark or on a hair: `beside` the names that stand, meeting none,
 * where it can, and else `over` them. Found in one pass over its places,
 * since the page asks it of each cut in turn.
 */
function cursorClear(
  naming: Naming,
  among: Among,
  standing: readonly Named[],
): { beside: Named | undefined; over: Named | undefined } {
  const apart = apartFrom(standing.filter((each) => each.id !== naming.id));
  // The first place clear of the web is kept as it is passed; after it, only a place beside
  // the names is worth judging whole.
  const first: Named[] = [];
  const asks: Asks = {
    wanted: (box) => first.length === 0 || apart.wanted(box),
    takes: (found) => {
      if (first.length === 0) {
        first.push(found);
      }
      return apart.wanted(found.box) && apart.takes(found);
    },
  };
  const judged = judgedOf(among);
  const beside = byMark(naming, judged, asks) ?? onHair(naming, judged, asks);
  return { beside, over: first[0] };
}

export type { Among, Chosen, Named, Near, Obstacle };
export { busiest, chosen, cursorClear, givingWay, least, neighbours, place, placedCuts, tried };

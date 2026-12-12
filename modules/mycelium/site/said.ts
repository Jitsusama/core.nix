// Which names the map says, and where each stands. A name stands only
// beside the cell the keys are on, each cell that needs him or is stuck, and
// the busiest others, more of those in view the closer the view; every other
// cell is a mark until he goes in. Each name is tried at 24 spots round its
// mark (spots.ts) and takes the nearest where nothing lies: no mark, no heavy
// line and no other name. A quiet name that finds no such spot is not said, so the
// web's dense middle keeps its lines; one that needs him is always said, and
// stands off its mark at the web's edge, on a hair of a leader, sooner than
// lie across the web; and the name the keys are on is said wherever it fits
// the ground. No name lies over another.

import type { Box, Frame } from "./layout.ts";
import { groundOf, keepOf } from "./layout.ts";
import { coarse, type Point, type Run, stretchIn } from "./lines.ts";
import { type Naming, offOrder, offSpot, SPOTS, type Spot, shapeOf, spotsOf } from "./spots.ts";
import type { Web } from "./web.ts";

/** How many of the busiest other cells a desk's window names. */
const BUSIEST = 8;
/** How many names a phone says in all, the cursor's among them, and how many of an opened cell's neighbours. */
const PHONE_NAMES = 3;
/** How many of an opened cell's neighbours a desk's window names. */
const NEIGHBOURS = 12;
/** The view from which every cell in view is named, where its name stands clear. */
const ALL_FROM = 3;
/** How many times the names tried grow for each time closer the view is. */
const GROWS = 4;
/** How near a line or a mark may come to a name's box, in px. */
const LINE_ROOM = 2;
const MARK_ROOM = 2;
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
  readonly lead?: readonly [Point, Point];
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

/** How near the view is, and the marks it holds in sight: closer, more of those are named. */
interface Near {
  readonly z: number;
  readonly within: ReadonlySet<string>;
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
 * How many of the busiest others are tried in a view `z` times in: eight at
 * the whole web, four times as many for each time closer, and every one in
 * view from three times in. A phone tries none at the whole web, and as
 * many more as it names in all.
 */
function tried(z: number, phone: boolean): number {
  if (z >= ALL_FROM) {
    return Number.POSITIVE_INFINITY;
  }
  const grown = GROWS ** (z - 1);
  const fewest = PHONE_NAMES - 1;
  return phone ? Math.round(fewest * grown) - fewest : Math.round(BUSIEST * grown);
}

/**
 * The cells the map names beside the cursor's own, which is named wherever
 * the keys are: each that needs him and each stuck, and on a desk the eight
 * busiest others. A phone names two, so three with the cursor's. In a view
 * `near` the whole web they are those in sight alone, the busiest there
 * first, and more of them the closer it is (tried).
 */
function chosen(web: Web, phone: boolean, cursor: string | null = null, near?: Near): Chosen {
  const seen = (id: string): boolean => near === undefined || near.within.has(id);
  const standing = (which: string): string[] =>
    [...web.marks.values()]
      .filter((mark) => mark.cell?.standing === which && !mark.cell.receptor && seen(mark.id))
      .map((mark) => mark.id);
  const all = [...standing("asks"), ...standing("stuck")];
  const quiet = tried(near?.z ?? 1, phone);
  // A phone has room for so few that the cursor's own is never one of them.
  const urgent = phone ? all.filter((id) => id !== cursor).slice(0, quiet + PHONE_NAMES - 1) : all;
  const rest = [...web.marks.keys()].filter((id) => seen(id) && !all.includes(id));
  return { urgent, minor: busiest(web, rest).slice(0, quiet) };
}

/** The neighbours of an opened cell the map names, the busiest first, `opened` left out. */
function neighbours(web: Web, near: ReadonlySet<string>, opened: string, phone: boolean): string[] {
  const others = [...near].filter((id) => id !== opened);
  return busiest(web, others).slice(0, phone ? PHONE_NAMES : NEIGHBOURS);
}

/** A ground's heavy lines read coarsely, and the window they were read in. */
interface Coarse {
  readonly frame: Frame;
  readonly taken: (x0: number, y0: number, x1: number, y1: number) => boolean;
}

/** The grounds read coarsely, each by its lines, while those are held. */
const COARSE = new WeakMap<readonly Run[], Coarse>();

/**
 * Whether a box lies over a cell of `among`'s ground that a heavy line
 * touches (lines.ts's coarse): read once for each ground's lines, for the
 * many places a name is tried off its mark, most of which lie over the web.
 */
function takenIn({ lines, frame }: Among): Coarse["taken"] {
  const held = COARSE.get(lines);
  if (held?.frame === frame) {
    return held.taken;
  }
  const taken = coarse(frame, lines, LINE_ROOM);
  COARSE.set(lines, { frame, taken });
  return taken;
}

/** Whether two boxes lie over each other, or nearer than a name keeps from a name. */
function crowds(one: Box, other: Box): boolean {
  const across = Math.min(one.x1, other.x1) - Math.max(one.x0, other.x0);
  const down = Math.min(one.y1, other.y1) - Math.max(one.y0, other.y0);
  return across > -6 && down > -3;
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

/** The ground a name is judged against, read once for all its spots. */
interface Judged {
  readonly among: Among;
  readonly ground: Box;
  readonly keep: readonly Box[];
}

/** `among` as a name is judged against it. */
function judgedOf(among: Among): Judged {
  const keep = among.head ?? [keepOf(among.frame)];
  return { among, ground: groundOf(among.frame), keep };
}

/**
 * Whether `box` is off the ground: outside it, under the head's words or an
 * opened outline, or, for a name's box, down where the map `thins` out.
 */
function off(box: Box, { among, ground, keep }: Judged, thins = THINS): boolean {
  const outside =
    box.x0 < ground.x0 - 4 ||
    box.x1 > ground.x1 + 4 ||
    box.y0 < ground.y0 - 6 ||
    box.y1 > ground.y1 - thins;
  const { room } = among;
  const hung =
    room !== null && box.x1 > room.x0 && box.x0 < room.x1 && box.y1 > room.y0 && box.y0 < room.y1;
  return outside || hung || keep.some((kept) => box.x0 < kept.x1 && box.y0 < kept.y1);
}

/** Whether `box` is on the ground and over none of the web: no mark, and no heavy line. */
function open(box: Box, judged: Judged): boolean {
  const { marks, lines } = judged.among;
  return !(
    off(box, judged) ||
    marks.some((mark) => under(mark, box)) ||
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

/**
 * The first of `naming`'s spots, the nearest first, whose box is `wanted`,
 * is on the ground and over none of the web, and that `takes` it: the 24
 * by its mark, where the cursor's own keeps off its lit ties too, which
 * leave the mark every way; then, for a name that must be said, each place
 * off its mark, out to the web's edge, where only the web's own lines are
 * kept off. What is cheap to ask of a box is asked first.
 */
function sought(
  naming: Naming,
  among: Among,
  wanted: (box: Box) => boolean,
  takes: (found: Named) => boolean = () => true,
): Named | undefined {
  const { phone } = among.frame;
  const judged = judgedOf(among);
  const lit = among.lit ?? [];
  for (const [spot, found] of spotsOf(naming, phone).entries()) {
    const { box } = found;
    const free = wanted(box) && open(box, judged) && !lit.some((run) => through(run, box));
    if (free && takes(namedAt(naming, spot, found))) {
      return namedAt(naming, spot, found);
    }
  }
  // A mark that isn't on the ground itself, as one under the head's words in a closer view,
  // is not seen, and no hair leads to a name from out of sight.
  const [gx, gy] = naming.at;
  if (!(naming.ringed || naming.here) || off({ x0: gx, y0: gy, x1: gx, y1: gy }, judged, 0)) {
    return undefined;
  }
  const { wide, tall } = shapeOf(naming, phone);
  const taken = takenIn(among);
  for (const { at, dx, dy } of offOrder(shapeOf(naming, phone))) {
    const [x0, y0] = [gx + dx, gy + dy];
    const box = taken(x0, y0, x0 + wide, y0 + tall) ? undefined : offSpot(naming, phone, at)?.box;
    if (box !== undefined && wanted(box) && open(box, judged)) {
      const found = offSpot(naming, phone, at);
      if (found !== undefined && takes(namedAt(naming, at + SPOTS, found))) {
        return namedAt(naming, at + SPOTS, found);
      }
    }
  }
  return undefined;
}

/**
 * Where `naming` stands by its mark where no spot is clear: on the ground,
 * over the fewest of the names `placed` and then the least of the web.
 */
function least(naming: Naming, among: Among, placed: readonly Named[]): Named | undefined {
  const judged = judgedOf(among);
  let best: { readonly named: Named; readonly names: number; readonly web: number } | undefined;
  for (const [spot, found] of spotsOf(naming, among.frame.phone).entries()) {
    if (!off(found.box, judged)) {
      const names = placed.filter((other) => crowds(found.box, other.box)).length;
      const fewer = best === undefined || names < best.names;
      // Only a box over no more names than the best so far is worth counting the web under.
      const most = fewer ? Number.POSITIVE_INFINITY : (best?.web ?? 0);
      const web = fewer || names === best?.names ? lying(found.box, among, most) : most;
      if (best === undefined || fewer || (names === best.names && web < best.web)) {
        best = { named: namedAt(naming, spot, found), names, web };
      }
    }
  }
  return best !== undefined && (naming.here || best.names === 0) ? best.named : undefined;
}

/**
 * Where `naming` stands clear among what is `placed`: the spot it `kept`
 * last time while nothing lies there, so a name doesn't hop as the web
 * changes; else the nearest where nothing lies, no mark, no heavy line and
 * no other name. One that needs him, and the cursor's own, is tried
 * further off its mark too, out to the web's edge, and stands at the
 * nearest clear spot there on a hair of a leader. Nowhere, where nothing
 * is clear.
 */
function clearly(
  naming: Naming,
  among: Among,
  placed: readonly Named[],
  kept?: number,
): Named | undefined {
  const { phone } = among.frame;
  const apart = (box: Box): boolean => !placed.some((other) => crowds(box, other.box));
  const held =
    kept === undefined || kept < SPOTS
      ? spotsOf(naming, phone)[kept ?? SPOTS]
      : offSpot(naming, phone, kept - SPOTS);
  if (
    kept !== undefined &&
    held !== undefined &&
    apart(held.box) &&
    open(held.box, judgedOf(among))
  ) {
    return namedAt(naming, kept, held);
  }
  return sought(naming, among, apart);
}

/**
 * Where `naming` stands among what is `placed`: clear of everything where
 * it can (`clearly`). With no clear spot a quiet name is not said; one
 * that needs him is said by its mark all the same, over the least of the
 * web, though never over a name and never on a phone, which has no edge to
 * stand it off at, so the ring says it there; and the cursor's own is said
 * wherever it fits the ground at all.
 */
function place(
  naming: Naming,
  among: Among,
  placed: readonly Named[],
  kept?: number,
): Named | undefined {
  const must = naming.here || (naming.ringed && !among.frame.phone);
  const clear = clearly(naming, among, placed, kept);
  return clear ?? (must ? least(naming, among, placed) : undefined);
}

/**
 * Each name of `names` placed among `among`, in their order, each keeping
 * clear of those before it. A name is given as its cuts, the longest
 * first, and stands as the longest that is clear; with none clear it is
 * placed as its longest all the same, as `place` does, or left out.
 */
function placedCuts(
  names: readonly (readonly Naming[])[],
  among: Among,
  kept: ReadonlyMap<string, number> = new Map(),
): Named[] {
  const placed: Named[] = [];
  for (const cuts of names) {
    const spot = kept.get(cuts[0]?.id ?? "");
    let named: Named | undefined;
    for (const [cut, naming] of cuts.entries()) {
      const clear = named === undefined ? clearly(naming, among, placed, spot) : undefined;
      if (clear !== undefined) {
        named = cut === 0 ? clear : { ...clear, cut };
      }
    }
    const [longest] = cuts;
    const stood = named ?? (longest === undefined ? undefined : place(longest, among, placed));
    if (stood !== undefined) {
      placed.push(stood);
    }
  }
  return placed;
}

/** Each of `namings` placed among `among`, as names of one cut each. */
function placedAll(
  namings: readonly Naming[],
  among: Among,
  kept: ReadonlyMap<string, number> = new Map(),
): Named[] {
  return placedCuts(
    namings.map((naming) => [naming]),
    among,
    kept,
  );
}

/** The names of `standing` that give way to the cursor's own at `named`: its own, and each crowded. */
function givingWay(named: Named | undefined, standing: readonly Named[], own: string): Set<string> {
  const crowded = standing.filter(
    (each) => each.id === own || (named !== undefined && crowds(named.box, each.box)),
  );
  return new Set(crowded.map((each) => each.id));
}

/**
 * Where the cursor's name, as `naming` cuts it, stands clear of the web:
 * `beside` the names that stand, where it can, and else `over` them. Found
 * in one pass over its spots, since the page asks it of each cut in turn.
 */
function cursorClear(
  naming: Naming,
  among: Among,
  standing: readonly Named[],
): { beside: Named | undefined; over: Named | undefined } {
  const others = standing.filter((each) => each.id !== naming.id);
  const apart = (box: Box): boolean => !others.some((other) => crowds(box, other.box));
  // The first spot clear of the web is kept as it is passed; after it, only a spot beside
  // the names is worth judging whole.
  const first: Named[] = [];
  const beside = sought(
    naming,
    among,
    (box) => first.length === 0 || apart(box),
    (found) => {
      if (first.length === 0) {
        first.push(found);
      }
      return apart(found.box);
    },
  );
  return { beside, over: first[0] };
}

/**
 * The cursor's name placed over the names already standing, and which of
 * those give way to it: its own where it had one, and each it would crowd.
 * The standing names never move for the cursor, so only its own name comes
 * and goes as the keys walk. It stands clear of the web and beside the
 * standing names where it can; else clear of the web, over names; and else
 * by its mark, wherever it fits the ground.
 */
function cursorOver(
  naming: Naming,
  among: Among,
  standing: readonly Named[],
): { named: Named | undefined; hidden: Set<string> } {
  const { beside, over } = cursorClear(naming, among, standing);
  const named = beside ?? over ?? least(naming, among, []);
  return { named, hidden: givingWay(named, standing, naming.id) };
}

export type { Among, Chosen, Named, Near, Obstacle };
export {
  busiest,
  chosen,
  cursorClear,
  cursorOver,
  givingWay,
  least,
  neighbours,
  place,
  placedAll,
  placedCuts,
  tried,
};

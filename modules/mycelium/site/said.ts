// Which names the map says, and where each stands. A name stands only
// beside the cell the keys are on, each cell that needs him or is stuck, and
// the busiest others: eight at the whole web and, closer, a share of the
// marks in view that grows with the view, one in four two steps in and
// every one only at the closest; every other cell is a mark until he goes
// in. Each name is tried at 24 spots round its
// mark (spots.ts) and takes the nearest where nothing lies: no mark, no heavy
// line and no other name, and where neither its first letters nor its last
// stand by a mark that is not its own. A quiet name that finds no such spot
// is not said, so the web's dense middle keeps its lines. One that needs
// him, or the name the keys are on, is then tried a short way off its mark,
// on a hair of a leader (hairs.ts) that crosses nothing said: no other name,
// no other hair and no mark but its own. Near comes before long, so every
// cut of a name is tried by its mark before any is tried on a hair. A name
// that must be said, one that needs him or one that stood as he came
// closer, and finds no such place either is said by its mark over the least
// of the web, a line's room from every other name, as the name the keys are
// on is: a word he was given is not taken back as he goes closer for it,
// and a cell that needs him is the word he most needs. No name lies over
// another, nor within a line's room of one: the keys' own takes its place
// and a name at rest gives way, to another place where one holds it.

import {
  type Among,
  type Asks,
  apartFrom,
  bare,
  crowds,
  type Judged,
  judgedOf,
  LINE_ROOM,
  lying,
  meets,
  NAME_ROOM,
  type Named,
  namedAt,
  type Obstacle,
  off,
  open,
  through,
} from "./clear.ts";
import { HAIR_MOST, runsClear } from "./hairs.ts";
import { coarse } from "./lines.ts";
import { type Naming, offOrder, offSpot, SPOTS, SPRIG, shapeOf, spotsOf } from "./spots.ts";
import type { Web } from "./web.ts";
import { CLOSEST } from "./zoom.ts";

/** How many of the busiest other cells a desk's window names. */
const BUSIEST = 8;
/** How many names a phone says in all, the cursor's among them, and how many of an opened cell's neighbours. */
const PHONE_NAMES = 3;
/** How many of an opened cell's neighbours a desk's window names. */
const NEIGHBOURS = 12;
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
  /** Named quietly: those that came closer with him, then the busiest others. */
  readonly minor: readonly string[];
  /** How many of the urgent a phone has room to say, each tried in turn; at a desk, all. */
  readonly room: number;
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
 * them. A phone tries none at the whole web, and closer the same share,
 * less those it names that need him.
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
 * busiest others. A phone names two that need him, so three with the
 * cursor's, and closer as many of them as its share of the view holds: its
 * room alone caps them, so more that need him never name fewer. In a view
 * `near` the whole web they are those in sight alone, those that need him
 * first and then the busiest there, a larger share of the marks in sight
 * the closer it is (tried), and before those each quiet name that came
 * closer with him, which keeps its place: a view's share is of fewer marks
 * the closer it is, and a name once shown does not go for that.
 */
function chosen(web: Web, phone: boolean, cursor: string | null = null, near?: Near): Chosen {
  const seen = (id: string): boolean => near === undefined || near.within.has(id);
  const standing = (which: string): string[] =>
    [...web.marks.values()]
      .filter((mark) => mark.cell?.standing === which && !mark.cell.receptor && seen(mark.id))
      .map((mark) => mark.id);
  const all = [...standing("asks"), ...standing("stuck")];
  const [z, marks] = [near?.z ?? 1, near?.within.size];
  // A phone has room for so few that the cursor's own is never one of them.
  const room = Math.max(PHONE_NAMES - 1, tried(z, true, marks));
  const urgent = phone ? all.filter((id) => id !== cursor) : all;
  const quiet = tried(z, phone, marks, phone ? Math.min(urgent.length, room) : all.length);
  const rest = [...web.marks.keys()].filter((id) => seen(id) && !all.includes(id));
  const carried = busiest(
    web,
    (near?.came ?? []).filter((id) => rest.includes(id)),
  );
  const top = busiest(web, rest)
    .slice(0, quiet)
    .filter((id) => !carried.includes(id));
  return { urgent, minor: [...carried, ...top], room: phone ? room : Number.POSITIVE_INFINITY };
}

/** The neighbours of an opened cell the map names, the busiest first, `opened` left out. */
function neighbours(web: Web, near: ReadonlySet<string>, opened: string, phone: boolean): string[] {
  const others = [...near].filter((id) => id !== opened);
  return busiest(web, others).slice(0, phone ? PHONE_NAMES : NEIGHBOURS);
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
 * How many of the places off its mark a name that must be said is laid at, the nearest
 * first: past these a hair is long, and a fleet whose every cell needs him asks this of
 * most of them at every drawing.
 */
const LAID_TRIED = 96;
/** What a name laid off its mark is asked for as, in the place of a spot it kept: it keeps none. */
const LAID = -1;

/**
 * The nearest place off `naming`'s mark, on a hair no longer than a hair
 * runs (hairs.ts), the one it `kept` before the rest: its box on the
 * ground and over none of the web, its hair over no mark but its own and
 * through no ground that is shut, and `asks` letting it
 * take it. Only for a name that needs him, the keys' own, and a quiet one
 * that is `led`: it stood as he came closer, or the view is the closest.
 * Never on a phone, which has no room to stand a name off; nor for a mark
 * that isn't on the ground itself, as one under the head's words in a
 * closer view: no hair leads to a name from out of sight. A name that must
 * be said and is laid, which `kept` says as `LAID`, asks less of its
 * place: that it is over no mark and read as no mark's but its own,
 * whatever lines run under it.
 */
function onHair(naming: Naming, judged: Judged, asks: Asks, kept?: number): Named | undefined {
  const laid = kept === LAID;
  const { among } = judged;
  const { phone } = among.frame;
  const [gx, gy] = naming.at;
  const may = !phone && (naming.ringed || naming.here || naming.led === true);
  if (!may || off({ x0: gx, y0: gy, x1: gx, y1: gy }, judged, 0)) {
    return undefined;
  }
  const others = judged.passed.filter(({ at: [x, y] }) => x !== gx || y !== gy);
  const stood = (at: number): Named | undefined => {
    const found = offSpot(naming, phone, at);
    const free =
      found?.lead !== undefined &&
      asks.wanted(found.box) &&
      (laid ? bare(found.box, judged, naming) : open(found.box, judged, naming)) &&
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
  const order = offOrder(shape);
  for (const { at, dx, dy } of laid ? order.slice(0, LAID_TRIED) : order) {
    const [x0, y0] = [gx + dx, gy + dy];
    const lined = !laid && webbed(x0, y0, x0 + shape.wide, y0 + shape.tall);
    named = lined ? undefined : stood(at);
    if (named !== undefined) {
      return named;
    }
  }
  return undefined;
}

/**
 * Where the cursor's own `naming` stands by its mark where no place is
 * clear: on the ground, over the fewest of the names `placed`, which give
 * way to it, and then the least of the web.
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
 * Where a name that must be said, given as its `cuts`, lies by its mark
 * with no place clear: on the ground, a line's room from every name
 * `placed`, over the least of the web's lines, over no mark and read as
 * no mark's but its own: the cut that hides least and of two alike the
 * longer. `loosely`, where it has no such place by its mark or off it,
 * it may end by a mark not its own, sooner than go unsaid.
 */
function laidBy(
  cuts: readonly Naming[],
  judged: Judged,
  placed: readonly Named[],
  loosely = false,
): Named | undefined {
  const asks = apartFrom(placed);
  let best: { readonly named: Named; readonly web: number } | undefined;
  for (const [cut, naming] of cuts.entries()) {
    for (const [spot, found] of spotsOf(naming, judged.among.frame.phone).entries()) {
      const named = namedAt(naming, spot, found);
      const free = bare(found.box, judged, naming, loosely);
      if (free && asks.wanted(found.box) && asks.takes(named)) {
        // Past the best so far a box is no better, so the lines under it are counted no further.
        const most = best === undefined ? Number.POSITIVE_INFINITY : best.web - 1;
        const web = lying(found.box, judged.among, most);
        if (web <= most) {
          best = { named: cut === 0 ? named : { ...named, cut }, web };
        }
      }
    }
  }
  return best?.named;
}

/**
 * Where a name that must be said, given as its `cuts`, stands off its
 * mark with no place clear and every spot by its mark meeting a name,
 * lying over a mark or read as another's: on a hair, at the nearest place
 * that is none of those, whatever lines run under it. Nowhere, where there is no such place
 * either: two names laid over each other say neither, and the marks are
 * what the map is read by.
 */
function laidOff(
  cuts: readonly Naming[],
  judged: Judged,
  placed: readonly Named[],
): Named | undefined {
  const asks = apartFrom(placed);
  for (const [cut, naming] of cuts.entries()) {
    const named = onHair(naming, judged, asks, LAID);
    if (named !== undefined) {
      return cut === 0 ? named : { ...named, cut };
    }
  }
  return undefined;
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
 * Those of `placed` that a place of the name given as `cuts` could meet.
 * Every place a name is tried at lies within a hair's reach of its mark,
 * and a name that stands further off than that, its own hair's reach and
 * a name's room with it, is asked nothing: on a fleet whose every cell
 * needs him that is most of them, at each of thousands of places.
 */
function inReach(placed: readonly Named[], cuts: readonly Naming[]): readonly Named[] {
  const [first] = cuts;
  if (first === undefined) {
    return placed;
  }
  const [gx, gy] = first.at;
  const wide = Math.max(...cuts.map((each) => Math.max(each.width, each.sub))) + SPRIG;
  const tall = 2 * NAME_ROOM;
  return placed.filter(({ box, lead }) => {
    const reach = first.r + NAME_ROOM + (lead === undefined ? HAIR_MOST : 2 * HAIR_MOST);
    return (
      box.x1 > gx - reach - wide &&
      box.x0 < gx + reach + wide &&
      box.y1 > gy - reach - tall &&
      box.y0 < gy + reach + tall
    );
  });
}

/** Whether `naming` must be said: its cell needs him or is stuck, or it stood as he came closer. */
const mustBe = (naming: Naming | undefined): boolean =>
  naming !== undefined && (naming.ringed || naming.must === true);

/**
 * Where `naming` stands among what is `placed`: clear of everything, by
 * its mark or on a hair (`clearly`); else, where it must be said, by its
 * mark over the least of the web (`laidBy`) or off it (`laidOff`), and the cursor's own
 * wherever it fits the ground, over the least of it; else not at all.
 */
function place(
  naming: Naming,
  among: Among,
  placed: readonly Named[],
  kept?: number,
): Named | undefined {
  const clear = clearly([naming], judgedOf(among), placed, kept);
  if (clear !== undefined || naming.here) {
    return clear ?? least(naming, among, placed);
  }
  const judged = judgedOf(among);
  return mustBe(naming)
    ? (laidBy([naming], judged, placed) ??
        laidOff([naming], judged, placed) ??
        laidBy([naming], judged, placed, true))
    : undefined;
}

/** How many names with no clear place one drawing lays, by their marks or off them. */
const LAID_MOST = 24;
/** How many of the names in its way a name that must be said asks to make way, each in turn. */
const WAYS_MADE = 3;

/**
 * Has one of the names `placed` make way for a name that must be said,
 * given as its `cuts`, and found no place among them: each that stands by
 * where it would, the nearest first, is lifted, this one laid by its mark
 * and that one placed again by its own, clear or laid as it must be. The
 * first for which both then stand moves, and this one is placed with it;
 * a name that stood before these were placed, which `given` holds no cuts
 * for, never moves. Two cells that need him, side by side at the ground's
 * edge, are then both said, where the first placed took the one spot the
 * second had.
 */
function madeWay(
  cuts: readonly Naming[],
  judged: Judged,
  placed: Named[],
  given: Map<string, readonly Naming[]>,
): boolean {
  const near = inReach(placed, cuts);
  // Only one that lies by a spot this name has on the ground stands in its way.
  const spots = cuts.flatMap((naming) => spotsOf(naming, judged.among.frame.phone));
  const boxes = spots.map(({ box }) => box).filter((box) => !off(box, judged));
  const inWay = near.filter((other) => boxes.some((box) => crowds(box, other.box)));
  for (const other of inWay.slice(0, WAYS_MADE)) {
    const theirs = given.get(other.id);
    const rest = near.filter((each) => each !== other);
    const stood = theirs === undefined ? undefined : laidBy(cuts, judged, rest);
    if (theirs !== undefined && stood !== undefined && crowds(stood.box, other.box)) {
      const among = [...placed.filter((each) => each !== other), stood];
      const asks = apartFrom(among);
      const [clear] = theirs.flatMap((naming, cut) => {
        const named = byMark(naming, judged, asks);
        return named === undefined ? [] : [cut === 0 ? named : { ...named, cut }];
      });
      const moved = clear ?? (mustBe(theirs[0]) ? laidBy(theirs, judged, among) : undefined);
      if (moved !== undefined) {
        placed[placed.indexOf(other)] = moved;
        placed.push(stood);
        given.set(stood.id, cuts);
        return true;
      }
    }
  }
  return false;
}

/** The names placed so far, and the cuts of each of them that may make way for another. */
interface Placed {
  readonly placed: Named[];
  readonly given: Map<string, readonly Naming[]>;
}

/**
 * Places each name of `names` among those placed `so` far, in their
 * order, each keeping clear of those before it. A name is given as its
 * cuts, the longest first, and stands as `clearly` finds it; one with no
 * clear place for any cut is left out, but one that must be said, which
 * is laid by its mark (`laidBy`), one of those given their cuts making way
 * where it must (`madeWay`), or off its mark (`laidOff`).
 */
function placeEach(
  names: readonly (readonly Naming[])[],
  judged: Judged,
  so: Placed,
  kept: ReadonlyMap<string, number> = new Map(),
): void {
  const { placed, given } = so;
  let many = 0;
  // A phone has room for so many that need him: those that stand already count toward it.
  let rung = [...given.values()].filter(([first]) => first?.ringed).length;
  for (const cuts of names) {
    const [first] = cuts;
    if (rung >= (first?.most ?? Number.POSITIVE_INFINITY)) {
      continue;
    }
    const near = inReach(placed, cuts);
    const clear = clearly(cuts, judged, near, kept.get(first?.id ?? ""));
    // One that must be said and has no clear place is laid, the first of them: a fleet
    // whose every cell needs him would else have most of them laid at every drawing.
    many += clear === undefined && mustBe(first) ? 1 : 0;
    const must = clear === undefined && mustBe(first) && many <= LAID_MOST;
    const stood = clear ?? (must ? laidBy(cuts, judged, near) : undefined);
    // One with no place by its mark has a name placed before it make way, and only where
    // none can stands off its mark.
    const hemmed = stood === undefined && must && !madeWay(cuts, judged, placed, given);
    const last = hemmed
      ? (laidOff(cuts, judged, near) ?? laidBy(cuts, judged, near, true))
      : undefined;
    const found = stood ?? last;
    if (found !== undefined) {
      placed.push(found);
      given.set(found.id, cuts);
      rung += first?.ringed ? 1 : 0;
    }
  }
}

/**
 * Each name of `names` placed among `among` (`placeEach`), each keeping
 * clear of those before it and of the names `beside` them, which stand
 * already and never move.
 */
function placedCuts(
  names: readonly (readonly Naming[])[],
  among: Among,
  kept: ReadonlyMap<string, number> = new Map(),
  beside: readonly Named[] = [],
): Named[] {
  const placed: Named[] = [...beside];
  placeEach(names, judgedOf(among), { placed, given: new Map() }, kept);
  return placed.slice(beside.length);
}

/**
 * The names that stand with each of `names` placed among them again: the
 * `fixed` one first, the keys' own, which never moves, then those at
 * rest it left standing; `names` are those that gave way to it. One that
 * must be said may have one of those at rest make way, each given as its
 * cuts by `cutsOf`.
 */
function placedAgain(
  names: readonly string[],
  among: Among,
  [fixed, ...stood]: readonly Named[],
  cutsOf: (id: string) => readonly Naming[],
): Named[] {
  const placed: Named[] = fixed === undefined ? [] : [fixed, ...stood];
  const given = new Map(stood.map(({ id }) => [id, cutsOf(id)]));
  placeEach(names.map(cutsOf), judgedOf(among), { placed, given });
  return placed.slice(1);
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
 * where it can, and else `over` them: over the quiet ones only, never one
 * of the `firm`, a cell's that needs him, which gives way to nothing.
 * Found in one pass over its places, since the page asks it of each cut
 * in turn.
 */
function cursorClear(
  naming: Naming,
  among: Among,
  standing: readonly Named[],
  firm: ReadonlySet<string> = new Set(),
): { beside: Named | undefined; over: Named | undefined } {
  const others = standing.filter((each) => each.id !== naming.id);
  const [apart, held] = [apartFrom(others), apartFrom(others.filter(({ id }) => firm.has(id)))];
  // The first place clear of the web is kept as it is passed; after it, only a place beside
  // the names is worth judging whole.
  const first: Named[] = [];
  const asks: Asks = {
    wanted: (box) => (first.length === 0 ? held.wanted(box) : apart.wanted(box)),
    takes: (found) => {
      if (first.length === 0 && held.takes(found)) {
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
export {
  busiest,
  chosen,
  cursorClear,
  givingWay,
  least,
  neighbours,
  place,
  placedAgain,
  placedCuts,
  tried,
};

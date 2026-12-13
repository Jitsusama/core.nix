// What the map draws of the web as it stands: where each mark falls on
// screen in the view, the lines between them with their weights, the names
// asked for and where each is said. Decided from the web, its places and the
// view alone, apart from the page that then draws it, so each can be tried
// alone.

import { type Box, type Frame, keepOf, type Place } from "./layout.ts";
import { bowed, type Line, type Point, quadAt, type Run, straight, stretchIn } from "./lines.ts";
import { brief, cut, telling } from "./names.ts";
import { saysOf } from "./opened.ts";
import type { Stroke } from "./paint.ts";
import {
  busiest,
  chosen,
  cursorClear,
  givingWay,
  least as byMark,
  type Named,
  neighbours,
  placedCuts,
} from "./said.ts";
import type { Naming } from "./spots.ts";
import { onScreen, seen, type View } from "./view.ts";
import type { Reached } from "./walk.ts";
import { type Mark, nearOf, radiusOf, type Web, widthOf } from "./web.ts";
import { plural, STANDING_WORD } from "./words.ts";
import { clearedAt } from "./zoom.ts";

/** What the map is asked to draw. */
interface Scene {
  readonly web: Web;
  readonly places: ReadonlyMap<string, Place>;
  readonly frame: Frame;
  readonly view: View;
  /** The cell opened, if one is. */
  readonly open: string | null;
  /** The cell the keys are on. */
  readonly cursor: string | null;
  /** The marks a find has found, or none while nothing is being found. */
  readonly found: ReadonlySet<string> | null;
  /** Whether the view has come to rest: while it glides, no name or outline is drawn. */
  readonly settled: boolean;
}

/** A mark as it falls on screen: its middle, its radius there and at the map's own size. */
interface Shown {
  readonly mark: Mark;
  readonly x: number;
  readonly y: number;
  readonly r: number;
  readonly own: number;
  /** Whether it steps back: not among an opened cell's own, or not found. */
  readonly recedes: boolean;
}

/** How bright what recedes is drawn beside what doesn't: talk, and everything else. */
const RECEDED_TALK = 0.22;
const RECEDED = 0.3;
/** How many parts of a px a mark's place is written to. */
const TENTHS = 10;
/** How far past its mark's edge the ring of one that needs him or is stuck reaches, in px. */
const RING = 5;
/** How far a making bends off the straight, of its length. */
const BEND = 0.16;
/**
 * How plain to see a line must be for a name to keep off it at the whole
 * web: its width in px times how bright it is drawn. A hair at full strength
 * is one, and so is a wide line half faded; a faint old tie is not, however
 * many there are. A name hides the same few px of a line however near the
 * view, and the line runs as many times longer as the view is in, so that
 * many times plainer a line must be for the name the keys are on to keep
 * off it there.
 */
const PLAIN = 0.5;
/**
 * How many times in the view is before a name at rest may lie over a line
 * that is plain to see at the whole web: twice. Until there the web's middle
 * is the web's, and a name at rest stands in open ground or is not said,
 * never on a plate laid across the lines; past it a line must be plainer by
 * each further time in, so the names come as the marks stand far enough
 * apart for a plate beside one to hide little of the lines between them.
 */
const OPEN_TO = 2;
/** How many straight runs a making's curve is kept off as. */
const CURVE_RUNS = 10;
/** How many characters of its name a cell says at rest, and the cell the keys are on. */
const AT_REST = 28;
const WHOLE = 64;
/** How many a name that needs him is cut to where no clear place holds the whole of that. */
const SHORTER = 20;
/** The classes a name at rest is drawn in: in the softer ink where it is `minor`. */
const classesOf = (name: Asked): string => `lbl${name.minor ? " minor" : ""}`;
/**
 * The rooms the name the keys are on is tried in, till one stands clear: no shorter than a
 * name at rest, since less says too little of the cell he is on. And, only where none does
 * and it lies by its mark, the rooms it is cut to there, till one fits the ground.
 */
const FITS = [WHOLE, 48, 36, AT_REST];
const SETTLES = [AT_REST, SHORTER];
/** How many names a find shows. */
const FOUND_NAMES = 12;
/** How many letters of what a cell says follow how many it talks with, under its name. */
const SUB_SAYS = 14;

/** Each mark of `scene` that has a place, as it falls on screen. */
function shownOf(scene: Scene): Map<string, Shown> {
  const { web, places, view, frame, open, found } = scene;
  const near = open === null ? null : nearOf(web, open);
  const shown = new Map<string, Shown>();
  for (const mark of web.marks.values()) {
    const place = places.get(mark.id);
    if (place === undefined) {
      continue;
    }
    const own = radiusOf(mark, frame.phone);
    const at = onScreen(place, view);
    shown.set(mark.id, {
      mark,
      // To the tenth of a px the page writes it at, so the keys walk the marks as drawn.
      x: Math.round(at.x * TENTHS) / TENTHS,
      y: Math.round(at.y * TENTHS) / TENTHS,
      // A receptor's square keeps its size as the map goes in; a cell grows with the view.
      r: mark.drawn === "receptor" ? own : own * Math.sqrt(view.z),
      own,
      recedes: near === null ? found !== null && !found.has(mark.id) : !near.has(mark.id),
    });
  }
  return shown;
}

/**
 * The marks of `shown` as the keys walk them: every mark at rest, an opened
 * cell's own while one is open, each said unseen where a person can't see
 * it, off the window or under `cleared`, the ground cleared under the
 * opened cell's outline and the head; and the mark the keys are on, which
 * they walk from though it fell back, and never to.
 */
function walkedOf(
  scene: Scene,
  shown: ReadonlyMap<string, Shown>,
  cleared: readonly Box[],
): Reached[] {
  const walked: Reached[] = [];
  for (const each of shown.values()) {
    const own = scene.open === null || !each.recedes;
    if (own || each.mark.id === scene.cursor) {
      const { x, y } = each;
      const unseen = !(own && seen({ x, y }, scene.frame, cleared));
      walked.push(unseen ? { id: each.mark.id, x, y, unseen } : { id: each.mark.id, x, y });
    }
  }
  return walked;
}

/** The lines of a scene, as painted, and the runs of them a name keeps off. */
interface Lines {
  readonly strokes: readonly Stroke[];
  /**
   * The lines plain to see and the makings, which a name at rest keeps off,
   * the same wherever the keys are, so no name that stands moves as they
   * walk: each weighed as it is drawn with the keys elsewhere, and an
   * opened cell's own ties, which stay lit.
   */
  readonly heavy: readonly Run[];
  /** Those of them the name the keys are on keeps off: closer, only the plainest. */
  readonly heaviest: readonly Run[];
  /** The lit ties: the opened cell's own, else the cursor's, which its own name keeps off too. */
  readonly lit: readonly Run[];
}

/** The lines of `scene` between the marks `shown`, the lightest first and the lit last. */
function linesOf(scene: Scene, shown: ReadonlyMap<string, Shown>): Lines {
  const { web, frame, open, cursor } = scene;
  const lit = open ?? cursor;
  const stepped = open !== null || scene.found !== null;
  const plainest = PLAIN * Math.max(1, scene.view.z);
  // With a cell open or a name being found the names are of what stands, over lines that
  // have stepped back: they keep off what the keys' own does.
  const plain = stepped ? plainest : PLAIN * Math.max(1, scene.view.z - OPEN_TO + 1);
  // A run among the heavy lines by how plain it is drawn; one `kept` is among them always.
  const heavy: Run[] = [];
  const heaviest: Run[] = [];
  const weighed = (run: Run, weight: number, kept: boolean): void => {
    if (kept || weight >= plain) {
      heavy.push(run);
    }
    if (kept || weight >= plainest) {
      heaviest.push(run);
    }
  };
  const between = (a: string, b: string): readonly [Point, Point] | undefined => {
    const [p, q] = [shown.get(a), shown.get(b)];
    return p === undefined || q === undefined
      ? undefined
      : [
          [p.x, p.y],
          [q.x, q.y],
        ];
  };
  // What steps back while a cell is open or a name is being found: every line
  // but the lit ones, and those between two marks that haven't stepped back.
  const back = (a: string, b: string): boolean =>
    stepped &&
    ((shown.get(a)?.recedes ?? true) || (shown.get(b)?.recedes ?? true) || open !== null);
  const under: Stroke[] = [];
  const over: Stroke[] = [];
  const mine: Run[] = [];
  for (const pair of web.pairs) {
    const ends = between(pair.a, pair.b);
    if (ends === undefined) {
      continue;
    }
    const line = straight(...ends);
    const run: Run = [...ends[0], ...ends[1]];
    const width = widthOf(pair.share, frame.phone);
    const own = pair.a === lit || pair.b === lit;
    const faded = back(pair.a, pair.b) ? RECEDED_TALK : 1;
    weighed(run, width * pair.fresh * faded, own && open !== null);
    if (own) {
      const wide = open === null ? width : width * 1.5;
      over.push({ line, width: wide, alpha: Math.max(0.75, pair.fresh), ink: "tint" });
      mine.push(run);
    } else {
      under.push({ line, width, alpha: pair.fresh * faded, ink: "talk" });
    }
  }
  for (const want of web.wants) {
    const ends = between(want.receptor, want.cell);
    if (ends !== undefined) {
      const faded = back(want.receptor, want.cell) ? RECEDED_TALK : 1;
      under.push({
        line: straight(...ends),
        width: 0.8,
        alpha: 0.8 * faded,
        ink: "talk",
        dotted: true,
      });
    }
  }
  for (const [at, making] of web.makings.entries()) {
    const ends = between(making.by, making.cell);
    if (ends === undefined) {
      continue;
    }
    const line: Line = bowed(...ends, at % 2 === 1 ? BEND : -BEND);
    const own = making.by === lit || making.cell === lit;
    const receded = back(making.by, making.cell) ? RECEDED : 1;
    const width = frame.phone ? 1.1 : 1.5;
    (own ? over : under).push({ line, width, alpha: 0.9 * (own ? 1 : receded), ink: "gold" });
    for (let along = 0; along < CURVE_RUNS; along += 1) {
      const [from, to] = [quadAt(line, along / CURVE_RUNS), quadAt(line, (along + 1) / CURVE_RUNS)];
      weighed([...from, ...to], width * 0.9 * (own && open !== null ? 1 : receded), false);
    }
  }
  return { strokes: [...under, ...over], heavy, heaviest, lit: mine };
}

/** A name asked for: whose, its words, its note, and how it is drawn. */
interface Asked {
  readonly id: string;
  readonly words: string;
  /**
   * What follows its name: that it needs him, or is stuck. Only the name the keys are on
   * says it: at rest a mark's ring does, and the foot's count beside its key.
   */
  readonly note: "needs you" | "stuck" | "";
  /** Whether it is drawn in the softer ink, as the busiest others and an opened cell's neighbours are. */
  readonly minor: boolean;
}

/** What follows a cell's name on the map. */
function noteOf(mark: Mark): Asked["note"] {
  if (mark.cell?.standing === "asks") {
    return "needs you";
  }
  return mark.cell?.standing === "stuck" ? "stuck" : "";
}

/**
 * The marks of `shown` in sight in `scene`, for a view closer than the
 * whole web: in the window and not under the head's words. None at the
 * whole web, where every mark is.
 */
function sightOf(scene: Scene, shown: ReadonlyMap<string, Shown> | undefined) {
  const { frame, view } = scene;
  if (shown === undefined || view.z <= 1) {
    return;
  }
  const cleared = clearedAt(frame, view);
  const within = [...shown.values()].filter(({ x, y }) => seen({ x, y }, frame, cleared));
  return new Set(within.map((each) => each.mark.id));
}

/**
 * The quiet names of a closer view as last drawn: how near it was, those
 * that `stood`, and those of them that `came` closer with him. A view
 * nearer than that keeps all that stood, and one as near those that came,
 * while their marks are in sight; a step back out lets them go.
 */
interface Came {
  readonly z: number;
  readonly stood: readonly string[];
  readonly came: readonly string[];
}

/** The quiet names of the drawing `before` that `scene`, as near or nearer, keeps. */
function cameTo(scene: Scene, before: Came | undefined): readonly string[] {
  const { z } = scene.view;
  if (before === undefined || z < before.z || scene.open !== null || scene.found !== null) {
    return [];
  }
  return z > before.z ? before.stood : before.came;
}

/**
 * The names `scene` asks for beside the cursor's own, in the order they
 * are placed, each cut short and none with a note: at rest, each cell that
 * needs him or is stuck and the busiest others, and in a closer view those
 * of them among the marks `shown` in sight, more of them the closer, and
 * the quiet ones that `came` closer with him; with a cell open, its
 * neighbours; while a name is being found, the cells found.
 */
function askedOf(
  scene: Scene,
  shown?: ReadonlyMap<string, Shown>,
  came: readonly string[] = [],
): Asked[] {
  const { web, frame, open, found } = scene;
  const named = (id: string, quiet: boolean): Asked[] => {
    const mark = web.marks.get(id);
    const words = brief(mark?.cell?.short ?? "", AT_REST);
    return mark?.cell ? [{ id, words, note: "", minor: quiet }] : [];
  };
  if (open !== null) {
    return neighbours(web, nearOf(web, open), open, frame.phone).flatMap((id) => named(id, true));
  }
  if (found !== null) {
    return busiest(web, found)
      .slice(0, FOUND_NAMES)
      .flatMap((id) => named(id, true));
  }
  const within = sightOf(scene, shown);
  const near = within === undefined ? undefined : { z: scene.view.z, within, came };
  const { urgent, minor } = chosen(web, frame.phone, scene.cursor, near);
  return [...urgent.flatMap((id) => named(id, false)), ...minor.flatMap((id) => named(id, true))];
}

/**
 * The cursor's own name, whole where it is no longer than a line holds,
 * and at rest on a desk the line under it; none on a husk or an opened cell.
 */
function cursorAsked(scene: Scene): (Asked & { readonly sub: string }) | undefined {
  const { web, cursor, open, frame } = scene;
  const mark = cursor === null || cursor === open ? undefined : web.marks.get(cursor);
  if (!mark?.cell) {
    return undefined;
  }
  const says = cut(saysOf(mark.cell), SUB_SAYS);
  const talks = `talks with ${plural(mark.degree, "cell")}`;
  const sub = open === null && !frame.phone ? `${talks} · ${says}` : "";
  return {
    id: mark.id,
    words: brief(mark.cell.short, WHOLE),
    note: open === null ? noteOf(mark) : "",
    minor: false,
    sub,
  };
}

/** A name as the map says it: what was asked for, where it stands, and how it is drawn. */
interface Saying {
  readonly asked: Asked;
  readonly named: Named;
  /** The classes its words are drawn in. */
  readonly classes: string;
  /** Whether it is the cursor's own, drawn with the sprig before it. */
  readonly here: boolean;
  /** The line of facts under it, or nothing. */
  readonly sub: string;
}

/** The names that give way to the cursor's own: its own standing name, and each it would crowd. */
interface Hides {
  readonly hidden: ReadonlySet<string>;
}

/** What the names of a scene are placed among, and how wide each draws. */
interface Standing {
  readonly shown: ReadonlyMap<string, Shown>;
  readonly lines: Lines;
  /** Where an opened cell's outline hangs, which no name may lie under. */
  readonly room: Box | null;
  /** The spot each standing name took in the last drawing, so it keeps it. */
  readonly kept: ReadonlyMap<string, number>;
  /** The quiet names of a closer view as last drawn, which come closer with him. */
  readonly came?: Came | undefined;
  /** How wide `asked` draws in `classes`, its note with it, in px. */
  readonly wide: (asked: Asked, classes: string) => number;
}

/**
 * Each name `scene` says and where: those that stand, each keeping the
 * spot it had while that is clear, then the cursor's own over them, to
 * which its own standing name and each it would crowd give way. The
 * cursor's is whole where that stands clear, by its mark or off it on a
 * hair, and cut as short as does where it doesn't, as on a phone. Answers
 * the spots the standing names took, to be kept, and the quiet names of a
 * closer view, which come closer with him.
 */
function saidOf(
  scene: Scene,
  on: Standing,
): { said: Saying[]; kept: Map<string, number>; came: Came | undefined } {
  const { frame, open, web } = scene;
  // Only what is in the window can lie under a name: closer, most of the web is out of it.
  const inside: Run = [0, 0, frame.width, frame.height];
  const within = (run: Run): boolean => stretchIn(run, inside) !== undefined;
  // A mark that has stepped back is faint ground, which a name of what stands may lie over.
  const stood = [...on.shown.values()].filter(
    ({ x, y, r, recedes }) => !recedes && within([x - r, y - r, x + r, y + r]),
  );
  // A mark that wears a ring is kept clear of as far as the ring reaches.
  const obstacle = ({ x, y, r, mark }: Shown) => ({
    at: [x, y] as const,
    r: r + (noteOf(mark) === "" ? 0 : RING),
  });
  const marks = stood.map(obstacle);
  const [heavy, lit] = [on.lines.heavy.filter(within), on.lines.lit.filter(within)];
  // Closer, the head keeps only the corner its ink takes, and a name may stand beside it;
  // with a cell open the ground clears under the whole of its band, so no name stands there.
  const closer = open === null && scene.view.z > 1;
  const head = closer ? clearedAt(frame, scene.view) : [keepOf(frame)];
  const among = { frame, marks, room: on.room, lines: heavy, head };
  const namingOf = (name: Asked, classes: string, sub?: string, ringed?: boolean): Naming[] => {
    const at = on.shown.get(name.id);
    if (at === undefined) {
      return [];
    }
    const under = sub ? on.wide({ ...name, words: sub, note: "" }, "sub") : 0;
    const [width, here] = [on.wide(name, classes), sub !== undefined];
    const ring = ringed ?? name.note !== "";
    return [{ id: name.id, width, at: [at.x, at.y], r: at.r, ringed: ring, here, sub: under }];
  };
  // A name that needs him is cut shorter sooner than go unsaid, and no name is said as one
  // word and an ellipsis, its ring, the foot's count and `n` saying more, but one with no
  // word's end to be cut at; where its longest cut tells too little, no shorter one is tried.
  const came = cameTo(scene, on.came);
  const asked = askedOf(scene, on.shown, came).flatMap((each) => {
    const whole = web.marks.get(each.id)?.cell?.short ?? each.words;
    const shorter = { ...each, words: brief(each.words, SHORTER) };
    const cuts = each.minor || shorter.words === each.words ? [each] : [each, shorter];
    const said = cuts.filter(({ words }) => telling(each.words, whole) && telling(words, whole));
    return said.length > 0 ? [said] : [];
  });
  // One that needs him or is stuck wears a ring, which its name keeps clear of.
  const standing = placedCuts(
    asked.map((cuts) =>
      cuts.flatMap((each) => namingOf(each, classesOf(each), undefined, !each.minor)),
    ),
    among,
    on.kept,
  );
  const here = `lbl ${open === null ? "here" : "here near"}`;
  /**
   * The cursor's own name over those standing: the longest cut of it that stands clear, by
   * its mark or off it on a hair, of the web and of each name that stands; with none, the
   * longest clear of the web that lies over names, which give way. Its line of facts is
   * said under it where the two stand clear together, and left out sooner than the name
   * lie over the web. Only with no cut clear either way is it said by its mark, over the
   * least of the web: cut as a name at rest is, so it hides little, without its facts.
   */
  const fitted = (keys: Asked & { readonly sub: string }): (Saying & Hides) | undefined => {
    const whole = web.marks.get(keys.id)?.cell?.short ?? keys.words;
    // A mark that talks with no one and wears no ring is small and faint, in the open ground
    // a long name needs: the cursor's own may lie over one for as long as the keys rest there.
    const faint = ({ mark }: Shown): boolean => mark.drawn === "silent" && noteOf(mark) === "";
    const talking = stood.filter((each) => !faint(each)).map(obstacle);
    const lines = on.lines.heaviest.filter(within);
    const ground = {
      ...among,
      marks: talking,
      faint: stood.filter(faint).map(obstacle),
      lines,
      lit,
    };
    const said = (words: Asked, named: Named, sub: string): Saying & Hides => {
      const hidden = givingWay(named, standing, keys.id);
      return { asked: words, named, classes: here, here: true, sub, hidden };
    };
    const cutsOf = (rooms: readonly number[], sub: string) =>
      rooms.flatMap((room) => {
        const words = { ...keys, words: brief(whole, room) };
        return namingOf(words, here, sub).map((naming) => ({ words, naming, sub }));
      });
    const bare = cutsOf(FITS, "");
    const forms = keys.sub === "" ? [bare] : [cutsOf(FITS, keys.sub), bare];
    for (const cuts of forms) {
      // Where its shortest cut stands nowhere clear, no longer one does: a web that fills
      // its ground is asked once, not once for each cut.
      const shortest = cuts.at(-1)?.naming;
      const anywhere = shortest !== undefined && cursorClear(shortest, ground, standing).over;
      let over: (Saying & Hides) | undefined;
      for (const { words, naming, sub } of anywhere ? cuts : []) {
        const clear = cursorClear(naming, ground, standing);
        if (clear.beside !== undefined) {
          return said(words, clear.beside, sub);
        }
        if (over === undefined && clear.over !== undefined) {
          over = said(words, clear.over, sub);
        }
      }
      if (over !== undefined) {
        return over;
      }
    }
    for (const { words, naming, sub } of cutsOf(SETTLES, "")) {
      const named = byMark(naming, ground, []);
      if (named !== undefined) {
        return said(words, named, sub);
      }
    }
    return undefined;
  };
  const own = cursorAsked(scene);
  const mine = own === undefined ? undefined : fitted(own);
  const byId = new Map(asked.map((cuts) => [cuts[0]?.id, cuts]));
  const hidden = mine === undefined ? new Set<string>() : mine.hidden;
  const said: Saying[] = [];
  for (const named of standing) {
    const words = byId.get(named.id)?.[named.cut ?? 0];
    if (words !== undefined && !hidden.has(named.id)) {
      said.push({ asked: words, named, classes: classesOf(words), here: false, sub: "" });
    }
  }
  if (mine !== undefined) {
    const { asked: words, named, classes, sub } = mine;
    said.push({ asked: words, named, classes, here: true, sub });
  }
  // The quiet names that stand here come closer with him, where this is a closer view.
  const quiet = standing.filter((each) => byId.get(each.id)?.[0]?.minor).map((each) => each.id);
  const near = closer && scene.found === null;
  return {
    said,
    kept: new Map(standing.map((each) => [each.id, each.spot])),
    came: near ? { z: scene.view.z, stood: quiet, came } : undefined,
  };
}

/** What a mark is, in words a screen reader says as the keys land on it. */
function described(mark: Mark): string {
  const { cell } = mark;
  if (cell === null) {
    return "A cell that has ended";
  }
  const talks =
    mark.degree === 0 ? "talks with no one" : `talks with ${plural(mark.degree, "cell")}`;
  return `${cell.short}, ${cell.receptor ? "a receptor" : STANDING_WORD[cell.standing]}, ${talks}`;
}

export type { Asked, Came, Lines, Saying, Scene, Shown, Standing };
export { askedOf, cameTo, cursorAsked, described, linesOf, saidOf, shownOf, walkedOf };

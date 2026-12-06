// The talk between two grounds, gathered. A mycelium binds the hyphae that
// run the same way into one strand, and the map does the same with talk: a
// hundred lines between the cells of two grounds covered the cells they
// joined and read as one mass, so they are drawn as one line from ground
// to ground, as heavy as all they carry. A strand ends at each ground's
// edge and never at its head, since it is the cells' talk and not the
// head's. Talk within one ground, a lone pair between two, the tie a
// head stands by and whatever the choice lifts run from cell to cell as
// they always did.

/** One line of talk as the map draws it. */
interface Drawn {
  /** The pair it opens: its own, or of a strand the strongest it gathers. */
  readonly pair: string;
  /** Where it runs from and to: two cells, or two grounds. */
  readonly ends: readonly [string, string];
  /** The strength of its strongest pair. */
  readonly strongest: number;
  /** All it carries: the strengths of its pairs, summed. */
  readonly carried: number;
  /** How many pairs it stands for. */
  readonly pairs: number;
  /**
   * Whether it is a strand: the talk of several pairs between two
   * grounds. Several pairs drawn over the same two ends are no strand
   * where a fold drew them so: a cell's talk into a folded ground.
   */
  readonly strand: boolean;
  /** Whether the choice touches any pair it stands for. */
  readonly hot: boolean;
}

/** How the map says where each end of a pair is drawn and what touches it. */
interface Placing {
  /** Where an end is drawn, or none where it is on no map. */
  readonly placed: (end: string) => string | null;
  /** The ground a placed end stands in, or the end itself where in none. */
  readonly groundOf: (end: string) => string;
  /**
   * Whether a pair is drawn by itself, between its own two ends: one the
   * choice lifts, or the tie a head stands by, which is the line that
   * says why its ring is where it is.
   */
  readonly alone: (pair: string) => boolean;
  /** Whether the choice touches a pair. */
  readonly touched: (pair: string) => boolean;
}

/** The key two ends are told by, whichever way round they are named. */
const pairKey = (one: string, other: string): string =>
  one < other ? `${one}|${other}` : `${other}|${one}`;

/** Where the two cells of `pair` are drawn, each of which is placed. */
const ends = (pair: string, how: Placing): readonly [string, string] => {
  const [from = "", to = ""] = pair.split("|").map((end) => how.placed(end) ?? end);
  return [from, to];
};

/** The narrowest a strand is drawn, in CSS px. */
const STRAND_LEAST = 2;
/** The widest a strand is drawn, in CSS px, so the heaviest still shows the cells beside it. */
const STRAND_MOST = 10;
/** How many px wider a strand is drawn each time what it carries doubles. */
const STRAND_GROWS = 1.5;

/**
 * The width a strand carrying `carried` is drawn at, in CSS px: wider by
 * [`STRAND_GROWS`] each time its talk doubles, so a strand ten times as
 * busy as another reads so without covering the map, and none past
 * [`STRAND_MOST`]. One the choice steps back, `faint`, is half as wide:
 * the canvas draws a strand at the width given here, so no stylesheet
 * rule thins it as one thins a faint arc.
 */
const strandWidth = (carried: number, faint = false): number => {
  const whole = Math.min(
    STRAND_MOST,
    STRAND_LEAST + STRAND_GROWS * Math.log2(1 + Math.max(0, carried)),
  );
  return faint ? whole / 2 : whole;
};

/** One line for the lines of `bound`, which run between the same `ends`. */
const bundle = (
  bound: readonly Drawn[],
  lineEnds: readonly [string, string],
  strand: boolean,
): Drawn => {
  const strongest = bound.reduce((most, each) => (each.strongest > most.strongest ? each : most));
  return {
    pair: strongest.pair,
    ends: lineEnds,
    strongest: strongest.strongest,
    carried: bound.reduce((sum, each) => sum + each.carried, 0),
    pairs: bound.length,
    strand,
    hot: bound.some((each) => each.hot),
  };
};

/** What says which line a pair is opened with. */
interface Gathering extends Pick<Placing, "placed" | "groundOf"> {
  /** Whether a pair is the tie a head stands by, a line of its own. */
  readonly stem: (pair: string) => boolean;
  /** Whether a pair is among the talk the map draws now. */
  readonly drawn: (pair: string) => boolean;
}

/**
 * The key a talk is told by, whichever way round `id` names its two
 * ends, as a link written by hand may name them either way. What names
 * no two ends is left as written, and opens nothing.
 */
const talkKey = (id: string): string => {
  const [one, other, ...more] = id.split("|");
  return one !== undefined && other !== undefined && more.length === 0 ? pairKey(one, other) : id;
};

/**
 * The key `pair` gathers under, or none where an end of it is on no map
 * or it is no longer drawn, since a talk stays open after its tie fades
 * and would otherwise lift every pair between its two grounds with
 * nothing lit: the two grounds its ends stand in where they differ, and its own
 * otherwise, since talk within one ground is never gathered, nor is the
 * tie a head stands by. A talk line opened steps back every line but
 * those of its own key, so two arcs inside one ring are never opened as
 * one, and the tie a ring stands by and the strand beside it each open
 * without the other.
 */
const gatherKey = (pair: string, how: Gathering): string | null => {
  const [from, to] = pair.split("|").map(how.placed);
  if (!(from && to && how.drawn(pair))) {
    return null;
  }
  const [one, other] = [how.groundOf(from), how.groundOf(to)];
  return one === other || how.stem(pair) ? pair : pairKey(one, other);
};

/**
 * The ground the placed end `end` stands in: its ring's, `g:` and the
 * ring's key, where the ring `homeOf` names for it `isGround`, and the
 * end itself otherwise, so a cell in no ring is its own end. A cell
 * folded into its ring is placed at the ring's head, `h:` and the
 * ring's key, and the ring is its ground all the same, so a strand ends
 * at a folded ring's edge as at an open one's.
 */
const groundFor = (
  end: string,
  homeOf: (cell: string) => string | undefined,
  isGround: (home: string) => boolean,
): string => {
  const at = end.slice(2);
  const home = end.startsWith("h:") ? at : end.startsWith("c:") ? homeOf(at) : undefined;
  return home !== undefined && isGround(home) ? `g:${home}` : end;
};

/** What the map says of a group of cells that bears on whether talk gathers to it. */
interface Group {
  /** Whether the map gathered its cells: those standing alone. */
  readonly gathered?: boolean | undefined;
  /** Whether it is the receptors' edge. */
  readonly edge?: boolean | undefined;
  /** Whether it is one cell with no ring. */
  readonly lone?: boolean | undefined;
}

/**
 * Whether `group` is a ring, a ground talk gathers to, folded or not.
 * The cells standing alone and the receptors' edge are gathered by the
 * map and not by any cell, and a cell with no ring has no ground but
 * itself, so the talk of each of those stays its own cell's.
 */
const isRing = (group: Group): boolean => !(group.gathered || group.edge || group.lone);

/** A point on the map. */
type Spot = readonly [number, number];

/** The most of the way between two marks their two ends take up together. */
const STRAND_REACH = 0.9;

/**
 * Where a line between two round marks leaves the first, `from`, a mark
 * of radius `radius` whose middle it names, toward `to`, a mark of
 * radius `other`: on its edge, on the straight way to `to`, wherever
 * the two edges leave the rest of the way between them, however much
 * the marks differ in size. Where the marks overlap, touch or nearly
 * do, the two ends share [`STRAND_REACH`] of the way as their radii
 * share it, so the line still runs the right way round, its ends never
 * cross, and it is never shorter between marks that just touch than
 * between marks that overlap.
 */
const leaves = (from: Spot, radius: number, to: Spot, other = 0): Spot => {
  const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
  const length = Math.hypot(dx, dy);
  if (!(length > 0)) {
    return from;
  }
  const [own, far] = [Math.max(0, radius), Math.max(0, other)];
  const step = own > 0 ? Math.min(own, (length * STRAND_REACH * own) / (own + far)) : 0;
  return [from[0] + (dx / length) * step, from[1] + (dy / length) * step];
};

/** Adds `line` to those kept under `key` in `kept`. */
const added = (kept: Map<string, Drawn[]>, key: string, line: Drawn): void => {
  const bound = kept.get(key);
  if (bound) {
    bound.push(line);
  } else {
    kept.set(key, [line]);
  }
};

/**
 * The lines the map draws of `talk`, which says each pair's strength: one
 * for each pair within a ground, for each drawn alone and for a pair that
 * is the only talk between its two grounds, and one strand for the rest
 * of the talk between each two grounds. Pairs drawn alone over the same
 * two ends, as a fold draws them, are one line and no strand. A pair
 * with an end on no map, or both ends drawn as one, is no line.
 */
const gathered = (talk: ReadonlyMap<string, number>, how: Placing): Drawn[] => {
  const apart = new Map<string, Drawn[]>();
  const between = new Map<string, Drawn[]>();
  for (const [pair, strength] of talk) {
    const [from, to] = pair.split("|").map(how.placed);
    if (!(from && to) || from === to) {
      continue;
    }
    const line = {
      pair,
      ends: [from, to] as const,
      strongest: strength,
      carried: strength,
      pairs: 1,
      strand: false,
      hot: how.touched(pair),
    };
    const grounds = [how.groundOf(from), how.groundOf(to)] as const;
    const alone = how.alone(pair) || grounds[0] === grounds[1];
    if (alone) {
      added(apart, pairKey(from, to), line);
    } else {
      added(between, pairKey(...grounds), { ...line, ends: grounds });
    }
  }
  // The only pair between two grounds runs between its own two ends, as
  // a pair drawn alone does, and one line is drawn over two ends however
  // many pairs a fold places there and however each came to be alone.
  for (const [key, bound] of between) {
    const [first] = bound;
    if (first && bound.length === 1) {
      const placed = ends(first.pair, how);
      added(apart, pairKey(...placed), { ...first, ends: placed });
      between.delete(key);
    }
  }
  const lines: Drawn[] = [];
  for (const bound of apart.values()) {
    const [first] = bound;
    if (first) {
      lines.push(bound.length === 1 ? first : bundle(bound, first.ends, false));
    }
  }
  for (const bound of between.values()) {
    const [first] = bound;
    if (first) {
      lines.push(bundle(bound, first.ends, true));
    }
  }
  return lines;
};

export type { Drawn, Gathering, Group, Placing, Spot };
export {
  gathered,
  gatherKey,
  groundFor,
  isRing,
  leaves,
  STRAND_GROWS,
  STRAND_LEAST,
  STRAND_MOST,
  STRAND_REACH,
  strandWidth,
  talkKey,
};

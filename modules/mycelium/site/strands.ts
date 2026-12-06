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
 * [`STRAND_MOST`].
 */
const strandWidth = (carried: number): number =>
  Math.min(STRAND_MOST, STRAND_LEAST + STRAND_GROWS * Math.log2(1 + Math.max(0, carried)));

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

/**
 * The key `pair` gathers under, or none where an end of it is on no map:
 * the two grounds its ends stand in where they differ, and its own
 * otherwise, since talk within one ground is never gathered. A talk
 * line opened steps back every line but those of its own key, so two
 * arcs inside one ring are never opened as one.
 */
const gatherKey = (pair: string, how: Pick<Placing, "placed" | "groundOf">): string | null => {
  const [from, to] = pair.split("|").map(how.placed);
  if (!(from && to)) {
    return null;
  }
  const [one, other] = [how.groundOf(from), how.groundOf(to)];
  return one === other ? pair : pairKey(one, other);
};

/** A point on the map. */
type Spot = readonly [number, number];

/** How near the middle between two grounds a strand's end may come, of the way. */
const STRAND_REACH = 0.45;

/**
 * Where a line between two round marks leaves the first, `from`, a mark
 * of radius `radius` whose middle it names, toward `to`: on its edge,
 * on the straight way to `to`. An end is never stepped past
 * [`STRAND_REACH`] of the way, so two grounds that touch or overlap
 * still have a line between them that runs the right way round.
 */
const leaves = (from: Spot, radius: number, to: Spot): Spot => {
  const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
  const length = Math.hypot(dx, dy);
  if (!(length > 0)) {
    return from;
  }
  const step = Math.min(Math.max(0, radius), length * STRAND_REACH);
  return [from[0] + (dx / length) * step, from[1] + (dy / length) * step];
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
    const [into, key] = alone ? [apart, pairKey(from, to)] : [between, pairKey(...grounds)];
    into.set(key, [...(into.get(key) ?? []), alone ? line : { ...line, ends: grounds }]);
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
      const lone = bound.length === 1;
      lines.push(bundle(bound, lone ? ends(first.pair, how) : first.ends, !lone));
    }
  }
  return lines;
};

export type { Drawn, Placing, Spot };
export {
  gathered,
  gatherKey,
  leaves,
  STRAND_GROWS,
  STRAND_LEAST,
  STRAND_MOST,
  STRAND_REACH,
  strandWidth,
};

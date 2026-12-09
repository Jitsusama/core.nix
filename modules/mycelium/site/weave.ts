// What the map lays its cells out by, which is two kinds of edge and
// nothing else: MADE, a cell and the cell that made it, and TALKS, two
// cells that exchanged lines in the last day, as strong as the node says
// their tie is. A quest, an orchestration, a repository and a machine
// place nothing: each is a word on a cell.
//
// Every cell hangs from at most one other, its stem: the cell that made
// it, where that is known and drawn, else the cell it says its purpose
// split from, where that one doesn't hang from it, else the cell it talks
// with most, where that one carries more talk than it does, and otherwise
// none. A split is the cell's own word, so it moves that cell and no
// other: it is hung last, over the stem the cell's talk gave it. The
// stems make a forest, each tree's root the cell the rest hang from, so a
// cell half the realm talks with stands at the middle of a star because
// that is what the realm is. A tie that is no stem is still drawn where
// it is warm (`drawnOf`); a cell that made none, was made by none drawn
// and talked with none stands alone.
//
// A cell's talk moves all day, and a map that moved with every line would
// be read by nobody, so a cell keeps the stem it had while that tie still
// carries a fair share of its strongest, and the cell it hangs from a
// fair share of the talk it carries itself (KEEP_SHARE); and a cell that
// hung from none goes on hanging from none while it carries a fair share
// of the talk the cell it talks with most does. The drawing passes in
// the forest it last drew. A stem kept so says whether it is still its
// cell's strongest tie (`most`), since the words on the page say "talks
// with most" only of one that is.

/** How a cell came to hang from its stem: made by it, split from it, or talking with it. */
type By = "made" | "split" | "talks";

/**
 * A cell and the cell that made it, or that its purpose split from. One
 * `asked` is a making by word alone: the cell its start said asked for
 * it, which the node keeps as said and proves nothing of.
 */
interface Made {
  readonly cell: string;
  readonly by: string;
  readonly split?: true;
  readonly asked?: true;
}

/** A tie between two cells, as strong as the node says it is now. */
interface Talk {
  readonly ends: readonly [string, string];
  readonly strength: number;
}

/**
 * What a cell hangs from and how; for a tie, how strong it is and whether
 * it is the cell's strongest, which one kept from an earlier drawing need
 * not be.
 */
interface Stem {
  readonly from: string;
  readonly by: By;
  /** Whether a made stem is by a start's word of who asked, not the node's book. */
  readonly asked?: true;
  readonly strength?: number;
  readonly most?: boolean;
}

/** The talk between each two cells, read by either. */
type Talks = ReadonlyMap<string, ReadonlyMap<string, number>>;

/**
 * The forest: each hanging cell's stem; each cell's own, those it made
 * first, then those that talk with it, the strongest first; the cells
 * that hang from none but have their own or talk with a cell drawn, the
 * one carrying most talk first; the cells that neither made a cell
 * drawn, nor were made by one, nor talk with one; and the talk it was
 * woven from, so what the page counts of a cell's talk is what placed it.
 */
interface Weave {
  readonly stems: ReadonlyMap<string, Stem>;
  readonly kids: ReadonlyMap<string, readonly string[]>;
  readonly roots: readonly string[];
  readonly alone: readonly string[];
  readonly talks: Talks;
}

/** What a forest drawn before holds still: its stems and the cells that hung from none. */
type Before = Pick<Weave, "stems" | "roots">;

/**
 * What a page keeps of its forest between readings: the one it last wove
 * with the ties heard, and how much of what places a cell the node had
 * said then (`saidOf`).
 */
interface Woven {
  before: Before;
  said: number;
}

/**
 * A cell with cells hanging from it, and those of them that carry none of
 * their own, which stand round it; `within` is the cell it hangs from
 * itself, whose family it branches out of, or none for a root.
 */
interface Family {
  readonly head: string;
  readonly within: string | null;
  readonly by: By | null;
  readonly cells: readonly string[];
}

/**
 * The share of a cell's strongest tie its last stem's must still carry,
 * and of the cell's own talk the cell it hangs from must, for the cell to
 * stay hanging there; and the share of the talk carried by the cell it
 * talks with most that a cell hanging from none must carry to stay so.
 * One line more to another cell moves nothing, nor trades which of two
 * cells is the middle, and a day of talk elsewhere does both.
 */
const KEEP_SHARE = 0.5;

const collate = new Intl.Collator("en-CA").compare;

/**
 * The ties among `cells`, by cell, and how much talk each cell carries in
 * all. Each tie's ends are put in the order of their names, so the
 * forest is the same whichever end the node wrote first, and of a pair
 * told twice the first told counts.
 */
function talksAmong(
  cells: ReadonlySet<string>,
  ties: readonly Talk[],
): { among: Talk[]; with: Talks; carries: Map<string, number> } {
  const among: Talk[] = [];
  const withEach = new Map<string, Map<string, number>>();
  const carries = new Map<string, number>();
  for (const tie of ties) {
    const [one, other] = [...tie.ends].sort(collate) as [string, string];
    if (one === other || !cells.has(one) || !cells.has(other) || !(tie.strength > 0)) {
      continue;
    }
    if (withEach.get(one)?.has(other)) {
      continue;
    }
    among.push({ ends: [one, other], strength: tie.strength });
    for (const [a, b] of [
      [one, other],
      [other, one],
    ] as const) {
      const its = withEach.get(a) ?? new Map<string, number>();
      its.set(b, tie.strength);
      withEach.set(a, its);
      carries.set(a, (carries.get(a) ?? 0) + tie.strength);
    }
  }
  among.sort(
    (one, other) =>
      other.strength - one.strength ||
      collate(one.ends[0], other.ends[0]) ||
      collate(one.ends[1], other.ends[1]),
  );
  return { among, with: withEach, carries };
}

/** The cell a tree hangs from in all: `cell` itself where it hangs from none. */
function rootOf(stems: ReadonlyMap<string, Stem>, cell: string): string {
  let at = cell;
  // A stem is only ever given where it closes no loop, so this ends.
  for (let stem = stems.get(at); stem !== undefined; stem = stems.get(at)) {
    at = stem.from;
  }
  return at;
}

/**
 * Hangs each cell a start made by a cell drawn from its maker: the first
 * said of each, and none that would hang a cell from one hanging from it.
 * Then each cell another is said to have asked for from that one, in
 * place of the stem its start gave it, and only where the asker doesn't
 * hang from it: an asking is a word the node proves nothing of, so it
 * changes the stem of the cell it is said of alone and unseats no stem
 * the node's book gave another. The cells hanging from it go where it
 * goes. In the order of the cells' names, so of a ring of askers the
 * same one is refused however they were told. A cell hung by its asker
 * may free a stem refused before it, so both are gone over until a pass
 * hangs no cell by its asker; each pass before that hangs one more,
 * which nothing takes back, so this ends.
 */
function hangMade(stems: Map<string, Stem>, cells: ReadonlySet<string>, made: readonly Made[]) {
  const said = made.filter(
    (each) => !each.split && cells.has(each.cell) && cells.has(each.by) && each.cell !== each.by,
  );
  const book = said.filter((each) => !each.asked);
  const asked = said
    .filter((each) => each.asked)
    .sort((one, other) => collate(one.cell, other.cell) || collate(one.by, other.by));
  const hung = new Set<string>();
  let more = true;
  while (more) {
    more = false;
    for (const { cell, by } of book) {
      if (!stems.has(cell) && rootOf(stems, by) !== cell) {
        stems.set(cell, { from: by, by: "made" });
      }
    }
    for (const { cell, by } of asked) {
      if (!(hung.has(cell) || under(stems, by, cell))) {
        stems.set(cell, { from: by, by: "made", asked: true });
        hung.add(cell);
        more = true;
      }
    }
  }
}

/** Whether `cell` hangs from `head`, however many stems between them. */
function under(stems: ReadonlyMap<string, Stem>, cell: string, head: string): boolean {
  for (let stem = stems.get(cell); stem !== undefined; stem = stems.get(stem.from)) {
    if (stem.from === head) {
      return true;
    }
  }
  return false;
}

/**
 * Hangs each cell no start made from the cell it says it split from,
 * once every other stem is hung, in place of the one its talk gave it,
 * and only where the cell it names doesn't hang from it. So a cell's own
 * word changes that cell's stem alone: it unseats no stem another cell
 * has, and a cell can't put the cell it stands round under itself by
 * saying so. The cells hanging from it go where it goes. In
 * the order of the cells' names, so of two that name each other the same
 * one hangs however they were told.
 */
function hangSplit(stems: Map<string, Stem>, cells: ReadonlySet<string>, made: readonly Made[]) {
  const split = made
    .filter((each) => each.split)
    .sort((one, other) => collate(one.cell, other.cell) || collate(one.by, other.by));
  const hung = new Set<string>();
  for (const { cell, by } of split) {
    const drawn = cells.has(cell) && cells.has(by) && cell !== by;
    const taken = hung.has(cell) || stems.get(cell)?.by === "made";
    if (drawn && !taken && !under(stems, by, cell)) {
      stems.set(cell, { from: by, by: "split" });
      hung.add(cell);
    }
  }
}

/**
 * Keeps each cell hanging by talk from the cell it last hung from, while
 * that one carries KEEP_SHARE of the talk the cell does, their tie still
 * carries KEEP_SHARE of the cell's strongest and it closes no loop, so
 * the map holds still while who talks with whom does.
 */
function keepTalk(
  stems: Map<string, Stem>,
  before: ReadonlyMap<string, Stem>,
  talks: Talks,
  carries: ReadonlyMap<string, number>,
) {
  const kept = [...before].filter(([, stem]) => stem.by === "talks");
  for (const [cell, { from }] of kept.sort(([one], [other]) => collate(one, other))) {
    const its = talks.get(cell);
    const strength = its?.get(from);
    if (stems.has(cell) || its === undefined || strength === undefined) {
      continue;
    }
    const strongest = Math.max(...its.values());
    const heavy = (carries.get(from) ?? 0) >= (carries.get(cell) ?? 0) * KEEP_SHARE;
    if (heavy && strength >= strongest * KEEP_SHARE && rootOf(stems, from) !== cell) {
      stems.set(cell, { from, by: "talks", strength, most: strength >= strongest });
    }
  }
}

/**
 * Hangs each cell that hangs from nothing yet by its strongest tie, of
 * two as strong the one whose other end comes first by name, where the
 * cell at its other end carries more talk in all, or as much and comes
 * first by name, and doesn't hang from it. A cell whose strongest tie is
 * with one carrying less hangs from none: it never falls to a lesser
 * tie, so what it stands by is always the cell it talks with most, and
 * the cell most of the realm talks with hangs from nobody. One of
 * `roots`, which hung from none in the forest last drawn, stays so while
 * it carries KEEP_SHARE of the talk the other end does.
 */
function hangTalk(
  stems: Map<string, Stem>,
  among: readonly Talk[],
  carries: ReadonlyMap<string, number>,
  roots: ReadonlySet<string>,
) {
  const carried = (cell: string): number => carries.get(cell) ?? 0;
  const lighter = (one: string, other: string): boolean =>
    carried(one) < carried(other) || (carried(one) === carried(other) && collate(one, other) > 0);
  const held = (cell: string, from: string): boolean =>
    roots.has(cell) && carried(cell) >= carried(from) * KEEP_SHARE;
  // The ties come strongest first, and of two as strong a cell's tie
  // with the cell first by name first, each tie's ends being in the
  // order of their names. So the first to name a cell is its strongest,
  // and the only one weighed for it.
  const weighed = new Set<string>();
  for (const { ends, strength } of among) {
    for (const [cell, from] of [ends, [ends[1], ends[0]]] as const) {
      if (weighed.has(cell)) {
        continue;
      }
      weighed.add(cell);
      const hangs = lighter(cell, from) && !held(cell, from);
      if (hangs && !stems.has(cell) && rootOf(stems, from) !== cell) {
        stems.set(cell, { from, by: "talks", strength, most: true });
      }
    }
  }
}

/** Orders a cell's own: those it made, then split, then by talk the strongest first, then by name. */
function kidsOf(stems: ReadonlyMap<string, Stem>): Map<string, string[]> {
  const rank: Record<By, number> = { made: 0, split: 1, talks: 2 };
  const kids = new Map<string, string[]>();
  for (const [cell, { from }] of stems) {
    const its = kids.get(from) ?? [];
    its.push(cell);
    kids.set(from, its);
  }
  const stem = (cell: string): Stem => stems.get(cell) ?? { from: "", by: "talks" };
  for (const its of kids.values()) {
    its.sort(
      (one, other) =>
        rank[stem(one).by] - rank[stem(other).by] ||
        (stem(other).strength ?? 0) - (stem(one).strength ?? 0) ||
        collate(one, other),
    );
  }
  return kids;
}

/**
 * The forest `cells` make by who made whom and who talks with whom, each
 * cell told once. `made` names only a maker the node knows made the cell,
 * never the orchestrator a cell's quest hangs under, and `ties` are those
 * the node serves, of the last day. `before` is the forest last drawn.
 */
function weaveOf(
  cells: readonly string[],
  made: readonly Made[],
  ties: readonly Talk[],
  before: Before = { stems: new Map(), roots: [] },
): Weave {
  const drawn = new Set(cells);
  const talk = talksAmong(drawn, ties);
  const stems = new Map<string, Stem>();
  hangMade(stems, drawn, made);
  keepTalk(stems, before.stems, talk.with, talk.carries);
  hangTalk(stems, talk.among, talk.carries, new Set(before.roots));
  hangSplit(stems, drawn, made);
  const kids = kidsOf(stems);
  const free = [...drawn].filter((cell) => !stems.has(cell));
  const carried = (cell: string): number => talk.carries.get(cell) ?? 0;
  const joined = (cell: string): boolean => kids.has(cell) || talk.with.has(cell);
  const roots = free
    .filter(joined)
    .sort((one, other) => carried(other) - carried(one) || collate(one, other));
  const alone = free.filter((cell) => !joined(cell)).sort(collate);
  return { stems, kids, roots, alone, talks: talk.with };
}

/**
 * The families of `weave`: each root, and each cell others hang from,
 * with those of them that carry none of their own, a root's first and
 * each branch after the family it grows out of. A root nothing hangs
 * from is a family of one.
 */
function familiesOf(weave: Weave): Family[] {
  const families: Family[] = [];
  const grow = (head: string): void => {
    const its = weave.kids.get(head) ?? [];
    const stem = weave.stems.get(head);
    families.push({
      head,
      within: stem?.from ?? null,
      by: stem?.by ?? null,
      cells: [head, ...its.filter((kid) => !weave.kids.has(kid))],
    });
    for (const kid of its.filter((each) => weave.kids.has(each))) {
      grow(kid);
    }
  };
  for (const root of weave.roots) {
    grow(root);
  }
  return families;
}

/**
 * The ties the map draws of `ties`, the strongest first: each a cell
 * hangs by, however faint, since the cell stands where it does because
 * of it; the strongest tie of each cell that talks but hangs from none
 * and has none hanging from it, so no cell stands in the forest with no
 * line saying why; and of the rest the strongest `most` that are at
 * least `warm`, so a busy day stays a map. With no forest, only those.
 */
function drawnOf<T extends Talk>(
  weave: Weave | null,
  ties: readonly T[],
  most: number,
  warm: number,
): T[] {
  const hangs = (cell: string, from: string): boolean => {
    const stem = weave?.stems.get(cell);
    return stem?.by === "talks" && stem.from === from;
  };
  const lineless = new Set(weave?.roots.filter((root) => !weave.kids.has(root)));
  const drawn: T[] = [];
  let others = 0;
  for (const tie of [...ties].sort((one, other) => other.strength - one.strength)) {
    const [one, other] = tie.ends;
    if (hangs(one, other) || hangs(other, one)) {
      drawn.push(tie);
    } else if (lineless.has(one) || lineless.has(other)) {
      lineless.delete(one);
      lineless.delete(other);
      drawn.push(tie);
    } else if (others < most && tie.strength >= warm) {
      others += 1;
      drawn.push(tie);
    }
  }
  return drawn;
}

/** What a reading says of what places its cells, each none until heard. */
type Heard = {
  /** Who made whom, and who says it split from whom. */
  readonly made?: readonly Made[] | null;
  /** Who talks with whom. */
  readonly ties?: readonly Talk[] | null;
  /** The cells whose forages answered, which say who split from whom. */
  readonly foraged?: readonly string[] | null;
};

/**
 * How much of what places a cell a reading says, which only rises while a
 * page is open: one for who talks with whom, two more for who split from
 * whom (the cells' forages say it). The page watches each apart and draws
 * without waiting on either.
 */
function saidOf(now: Pick<Heard, "ties" | "foraged">): number {
  return (Array.isArray(now.ties) ? 1 : 0) + (Array.isArray(now.foraged) ? 2 : 0);
}

/**
 * The forest of `cells` as the reading `now` says they stand, woven from
 * the one kept in `woven`, which then keeps this one. The first reading to
 * say more ([`saidOf`]) is woven from no memory, as a load that heard it
 * all at once is, so which socket answered first hangs no cell. Until the
 * node says who talks with whom (`ties` none) the cells hang by who made
 * whom alone; that forest is kept too and holds nothing, since no cell
 * hangs by talk in it and the reading that first says who talks says more.
 */
function weaveAfter(woven: Woven, cells: readonly string[], now: Heard): Weave {
  const said = saidOf(now);
  if (said !== woven.said) {
    woven.before = { stems: new Map(), roots: [] };
    woven.said = said;
  }
  const ties = Array.isArray(now.ties) ? now.ties : [];
  const weave = weaveOf(cells, now.made ?? [], ties, woven.before);
  woven.before = weave;
  return weave;
}

export type { Before, By, Family, Heard, Made, Stem, Talk, Weave, Woven };
export { drawnOf, familiesOf, KEEP_SHARE, saidOf, weaveAfter, weaveOf };

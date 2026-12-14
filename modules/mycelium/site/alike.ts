// Names that read alike once cut. A fleet names its cells by what they work
// on, and the cells of one piece of work open with the same words: cut at
// their ends, four of a fleet's read "Mycelium Module Cell..." and told him
// nothing of which was which. Where two or more of the names asked for in
// one view are cut to the same words, in any room one of them may be said
// in, each is cut to say what sets it apart: the opening they share goes,
// behind three stops, and the part that differs stands. A name no other is
// cut alike to is cut at its end, as every name is. Decided from the names
// alone, apart from where each stands, which said.ts decides.

import { brief } from "./names.ts";

/** What stands for an opening left out: three full stops, as the map writes every cut. */
const STOPS = "...";

/** What splits a name into words. */
const SPACES = /\s+/u;

/** A name asked for: whose it is, the name whole, and the rooms it may be said in, in characters. */
interface Whole {
  readonly id: string;
  readonly whole: string;
  readonly rooms: readonly number[];
}

/** What is said of a name: what leads it, where its opening is left out, and the words it is cut from. */
interface Part {
  readonly lead: string;
  readonly words: string;
}

/** A name whose opening is left out: what is said of it, and whose names it was cut alike to. */
interface Apart extends Part {
  readonly alike: readonly string[];
}

/** A name as its words, the rooms it may be said in, and how many words its opening left out holds. */
interface Split {
  readonly id: string;
  readonly words: readonly string[];
  readonly rooms: readonly number[];
  readonly from: number;
}

/** What is said of `name` in `room` characters: its stops where its opening is left out, then its cut. */
function saidIn({ lead, words }: Part, room: number): string {
  return `${lead}${brief(words, room - lead.length)}`;
}

/** What is said of `split`: the words past the opening it left out, behind the stops where it left one. */
function partOf({ words, from }: Split): Part {
  return { lead: from === 0 ? "" : STOPS, words: words.slice(from).join(" ") };
}

/**
 * How many more opening words every one of `alike` shares past those left
 * out already, each keeping a word of its own at the least.
 */
function shared(alike: readonly Split[]): number {
  const [first] = alike;
  let more = 0;
  const same = (): boolean =>
    alike.every(
      ({ words, from }) =>
        words.length > from + more + 1 && words[from + more] === first?.words[first.from + more],
    );
  while (same()) {
    more += 1;
  }
  return more;
}

/**
 * The names of `splits` by the words each is cut to, in each room it may
 * be said in: those of one key read alike there. A name said whole is told
 * from every other already, and is under no key.
 */
function alikeOf(splits: readonly Split[]): Map<string, Split[]> {
  const groups = new Map<string, Split[]>();
  for (const split of splits) {
    const part = partOf(split);
    const cuts = new Set(split.rooms.map((room) => saidIn(part, room)));
    cuts.delete(`${part.lead}${part.words}`);
    for (const said of cuts) {
      groups.set(said, [...(groups.get(said) ?? []), split]);
    }
  }
  return groups;
}

/**
 * What is said of each of `names`, by whose it is: those cut to the same
 * words, in any room one may be said in, each lose the opening they
 * share, round after round until none reads as another or nothing more is
 * shared, as two of one name do. The names no other reads as are not
 * among them.
 */
function apart(names: readonly Whole[]): Map<string, Apart> {
  let splits: Split[] = names.map(({ id, whole, rooms }) => ({
    id,
    words: whole.split(SPACES).filter(Boolean),
    rooms,
    from: 0,
  }));
  const told = new Map<string, Apart>();
  const others = new Map<string, string[]>();
  let moved = true;
  while (moved) {
    moved = false;
    const next = new Map<string, Split>();
    for (const alike of alikeOf(splits).values()) {
      const more = alike.length > 1 ? shared(alike) : 0;
      for (const split of more > 0 ? alike : []) {
        const from = Math.max(split.from + more, next.get(split.id)?.from ?? 0);
        next.set(split.id, { ...split, from });
        const read = others.get(split.id) ?? [];
        others.set(split.id, [...read, ...alike.map((each) => each.id)]);
        moved = true;
      }
    }
    splits = splits.map((split) => next.get(split.id) ?? split);
  }
  for (const split of splits) {
    if (split.from > 0) {
      const alike = [...(others.get(split.id) ?? [])].filter((id) => id !== split.id);
      told.set(split.id, { ...partOf(split), alike });
    }
  }
  return told;
}

export type { Part, Whole };
export { apart, saidIn };

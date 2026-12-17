// What the map reads of a cell's forage (the node's `forage` kind): the
// purpose its quest states, the documents it keeps for it, plans first, each
// with how many of its steps are ticked, and its lineage, which lineage.ts
// reads who made it from. The node serves a forage for each cell of this
// machine that works on a quest, and none crosses a link, so only this
// machine's cells have one. Every field read off a forage's record is read
// here, off `record`, and the feed passes exactly those
// (forage-feed-passes-only-what-the-map-reads). A purpose and a document's
// title are a quest's own words, a stranger's: kept as text here, cut to
// the node's own length, and written as text by rows.ts.

import {
  type Fields,
  type Held,
  isObject,
  number,
  object,
  text,
} from "../../local-sites/kit/records.ts";

/** One document a cell keeps for its purpose: a plan, research, a brief or a report. */
interface Document {
  /** What it is, in the node's word: `plan`, `research`, `brief` or `report`. */
  readonly kind: string;
  readonly title: string;
  /** How many of its steps are ticked, and how many it has; none where it lists no steps. */
  readonly ticked: number;
  readonly steps: number;
}

/** What an opened cell says of its forage: what it is for, and what it keeps. */
interface Forage {
  readonly cell: string;
  /** The first sentence of its quest's Summary, or nothing where none is written. */
  readonly purpose: string;
  readonly documents: readonly Document[];
}

/** A forage as the node told it, with the lineage its makers are read from. */
interface Told extends Forage {
  readonly lineage: Fields;
}

/** The kinds of document a quest keeps, in the order a cell's are listed. */
const KINDS: readonly string[] = ["plan", "research", "brief", "report"];

/** The longest purpose the node says, in characters, and so the longest kept of one. */
const LONGEST_PURPOSE = 280;

/** What a purpose cut at its length ends in: three full stops, as the node cuts one. */
const CUT = "...";

/**
 * A purpose that shows nothing: spaces and breaks, controls, the characters
 * Unicode says draw nothing by default (a zero-width space, a word joiner, a
 * soft hyphen) and the blank braille cell, which a pasted purpose can carry.
 */
const SAYS_NOTHING = /^[\s\p{Cc}\p{Default_Ignorable_Code_Point}\u2800]*$/u;

/** A count of steps as the node says one: a whole number, none below nothing. */
function count(value: Fields, field: string): number {
  return Math.max(0, Math.floor(number(value, field) ?? 0));
}

/** The document `value` describes, or none where it has no id, as a quest's file always has. */
function documentOf(value: unknown): Document | undefined {
  const id = isObject(value) ? text(value, "id") : undefined;
  if (!isObject(value) || id === undefined) {
    return undefined;
  }
  const ticked = count(value, "ticked");
  return {
    kind: text(value, "kind") ?? "",
    title: text(value, "title") ?? id,
    ticked,
    steps: ticked + count(value, "open"),
  };
}

/** The documents `listed` holds, plans first, each kind in the order the node told its own. */
function documentsOf(listed: unknown): Document[] {
  const rank = (kind: string): number => {
    const at = KINDS.indexOf(kind);
    return at === -1 ? KINDS.length : at;
  };
  return (Array.isArray(listed) ? listed : [])
    .map(documentOf)
    .filter((each) => each !== undefined)
    .sort((one, other) => rank(one.kind) - rank(other.kind));
}

/**
 * A purpose as the page keeps it: nothing where it shows nothing, and never
 * longer than the node says one, cut as the node cuts. The page still cuts
 * what it draws of it at two lines.
 */
function purposeOf(said: string | undefined): string {
  if (said === undefined || SAYS_NOTHING.test(said)) {
    return "";
  }
  const trimmed = said.trim();
  // Read by character, never by half of one; the slice first, so a record of any size costs little.
  const characters = [...trimmed.slice(0, 2 * LONGEST_PURPOSE)];
  if (characters.length <= LONGEST_PURPOSE && trimmed.length <= 2 * LONGEST_PURPOSE) {
    return trimmed;
  }
  return `${characters
    .slice(0, LONGEST_PURPOSE - CUT.length)
    .join("")
    .trimEnd()}${CUT}`;
}

/** Each forage `held` holds, as the node told it; a record naming no cell is none. */
function foragesOf(held: Held): Told[] {
  return held.all().flatMap((record) => {
    const cell = text(record, "cell");
    return cell === undefined
      ? []
      : [
          {
            cell,
            purpose: purposeOf(text(record, "purpose")),
            documents: documentsOf(record["documents"]),
            lineage: object(record, "lineage") ?? {},
          },
        ];
  });
}

export type { Document, Forage, Told };
export { foragesOf, purposeOf };

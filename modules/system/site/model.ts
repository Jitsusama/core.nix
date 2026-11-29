// What the system page draws, read from the system daemon's records: the
// summary, a part record for each part and a record for each thing in one
// (modules/system/src/record.rs). Nothing here touches the page, so every
// case is proven in node, and a reading the page couldn't make sense of is
// said rather than drawn as if it were whole.

import type { Fields, Held, Record } from "../../local-sites/kit/records.ts";
import { isObject, object, text, texts } from "../../local-sites/kit/records.ts";
import { copyable, type Ties, tiesOf } from "./ties.ts";

/** How a part or thing stands, as the daemon words it. */
type Health = "good" | "watch" | "bad" | "unread";

/**
 * One thing in a part: a machine, or a builder the machines send builds to,
 * which is no machine of the realm and has no ties.
 */
interface Thing {
  /** Its kind, as its key opens: machine or builder. */
  readonly kind: string;
  /**
   * Its record's key, which no other thing's is: its kind and the node's own
   * name for it, encoded as `keyOf` encodes one, or its place among those the
   * node named none (the daemon's keys.rs). Two shown by one name are told
   * apart by it, so every row drawn of a thing is keyed by it.
   */
  readonly key: string;
  /** The name it is shown by, the node's made plain. */
  readonly name: string;
  /**
   * The name the node gave it, where the daemon shows it by another made
   * plain: the map knows a machine or a builder by the node's own, so a link
   * there goes by this one. Never shown.
   */
  readonly called?: string;
  readonly health: Health;
  readonly says: string;
  /** What in it is worth a look, worded for a side, worst first. */
  readonly side: readonly string[];
  /**
   * Every look in it, worst first, each with why it matters, as the daemon
   * judged it; none from a daemon too old to say them, which leaves the
   * side to say what is worth a look.
   */
  readonly looks: readonly ThingLook[] | undefined;
  /** Its home's address from the sites' root, when its home publishes one. */
  readonly address: string | undefined;
  /** What ties it to the other parts, a machine's (ties.ts). */
  readonly ties: Ties;
}

/** One look in a thing: its words for a side, and why it matters to Joel. */
interface ThingLook {
  readonly side: string;
  readonly matters: string;
  /** How bad it is by itself, where the daemon says; its thing's otherwise. */
  readonly health?: Health;
}

/** The ways deeper into a part. */
interface Deeper {
  readonly command: string;
  readonly site: string;
  readonly launcher: string;
}

/** One part of the system, as the page draws it. */
interface Part {
  readonly part: string;
  readonly health: Health;
  readonly says: string;
  /** What in it is worth a look, an item each, the last maybe "and N more". */
  readonly side: readonly string[];
  /** What it holds, counted in a few words; none when it wasn't read. */
  readonly holds: string | undefined;
  readonly things: readonly Thing[];
  /** The name of each thing it lists, its record read or not. */
  readonly named: readonly string[];
  /** How many things it names whose records haven't arrived yet. */
  readonly untold: number;
  /** How many of those are machines, as a headline counts them. */
  readonly machinesUntold: number;
  readonly deeper: Deeper;
}

/** The whole system as the page draws it. */
interface System {
  readonly machine: string;
  readonly readAt: string;
  readonly health: Health;
  readonly parts: readonly Part[];
  /** What the records held that couldn't be read, for the page to say. */
  readonly unread: readonly string[];
  /**
   * The parts the summary names whose records haven't arrived: the summary
   * and each part are told apart, so a page can be drawn before its parts.
   */
  readonly untold: readonly string[];
}

/** Each health by the word the daemon says it in (modules/system's Health::word). */
const HEALTHS: ReadonlyMap<string, Health> = new Map([
  ["good", "good"],
  ["watch", "watch"],
  ["bad", "bad"],
  ["not read", "unread"],
]);

const NAMES: { readonly [part: string]: string } = {
  machines: "Machines",
  mycelium: "Mycelium",
  network: "Network",
  code: "Code",
};

/**
 * How each health is said, in the system's own words as the `system`
 * command says them: in the legend and to a screen reader.
 */
const WORDS: { readonly [health in Health]: string } = {
  good: "Good",
  watch: "Watch",
  bad: "Bad",
  unread: "Not read",
};

/** The numbers a headline says in words, as a sentence would. */
const NUMBERS = [
  "no",
  "one",
  "two",
  "three",
  "four",
  "five",
  "six",
  "seven",
  "eight",
  "nine",
  "ten",
];

/** The health the daemon's word `value` says, or unread when it says none. */
function healthOf(value: string | undefined): Health {
  return (value === undefined ? undefined : HEALTHS.get(value)) ?? "unread";
}

/** The part's name as the page says it. */
function named(part: string): string {
  return Object.hasOwn(NAMES, part) ? (NAMES[part] ?? part) : part;
}

/** Figures as en-CA writes them, their thousands grouped. */
const FIGURES = new Intl.NumberFormat("en-CA");

/** `count` as a sentence says it: in words to ten, then in figures. */
function numbered(count: number): string {
  return NUMBERS[count] ?? FIGURES.format(count);
}

/** `said` with its first letter a capital, as a sentence starts. */
function capital(said: string): string {
  return `${said.charAt(0).toUpperCase()}${said.slice(1)}`;
}

/**
 * A thing's looks, or none when its record carries no list of them, or one
 * with a look missing its words: its side then says them all, as from a
 * daemon that lists none, rather than a list that leaves one out. A look
 * missing its why is kept with none, and one whose health isn't a word the
 * daemon says a health in has none of its own, so it ranks with its thing.
 */
function looksOf(record: Fields): readonly ThingLook[] | undefined {
  const looks: unknown = record["looks"];
  if (!Array.isArray(looks)) {
    return undefined;
  }
  const read = looks.flatMap((look: unknown) => {
    const side = isObject(look) ? text(look, "side") : undefined;
    if (!isObject(look) || side === undefined || side === "") {
      return [];
    }
    // Only the daemon's own word gives a look its health: the page's unread
    // for a word it doesn't know would rank a look it did read above every
    // bad one, where its thing's health says how bad it is.
    const word = text(look, "health");
    const health = word === undefined ? undefined : HEALTHS.get(word);
    const own = health === undefined ? {} : { health };
    return [{ side, matters: text(look, "matters") ?? "", ...own }];
  });
  return read.length === looks.length ? read : undefined;
}

/** The most items a side says, the last saying how many more past it, as the daemon's does. */
const SIDE_ITEMS = 3;

/** A side of `items`, cut to `SIDE_ITEMS` as the daemon cuts one. */
function sideOf(items: readonly string[]): readonly string[] {
  if (items.length <= SIDE_ITEMS) {
    return items;
  }
  const more = items.length - (SIDE_ITEMS - 1);
  return [...items.slice(0, SIDE_ITEMS - 1), `and ${more} more worth a look`];
}

/**
 * The thing `key` names, read from its record. A thing not told yet is left
 * out unsaid: its part and its record are two watches, so a new machine can
 * reach its part one push before its own record arrives.
 */
function thingOf(held: Holds, key: string, unread: string[]): Thing | undefined {
  const record = held.get(key);
  if (record === undefined) {
    return undefined;
  }
  const name = text(record, "name");
  if (name === undefined) {
    unread.push(`${key} has no name`);
    return undefined;
  }
  const sided = texts(record, "side");
  const listed = looksOf(record);
  // A list and a side that disagree on whether there is anything to look at
  // are a record caught between its two fields, either way round, so the side
  // says them, as the machine's health is read beside it. A side the page
  // can't read is no tear: the list is then all there is to go by.
  const called = text(record, "called");
  const torn =
    listed !== undefined && sided !== undefined && (listed.length === 0) !== (sided.length === 0);
  const looksLost =
    record["looks"] !== undefined && record["looks"] !== null && listed === undefined;
  const sideLost = record["side"] !== undefined && record["side"] !== null && sided === undefined;
  // A side sent but unreadable is said too, since beside an empty list a bad
  // machine would otherwise read as having nothing worth a look. Where no look
  // is listed either, nothing is left to go by, and one line says so.
  if (sideLost && listed !== undefined && listed.length > 0) {
    unread.push(`${key}'s side, so the page goes by its looks alone`);
  } else if (sideLost || (looksLost && sided === undefined)) {
    let lost = "looks";
    if (sideLost) {
      lost = looksLost ? "looks and side" : "side";
    }
    unread.push(`${key}'s ${lost}, so whether anything there is worth a look can't be told`);
  } else if (looksLost || torn) {
    unread.push(`${key}'s looks, so the page goes by its side alone, with no whys`);
  }
  return {
    kind: kindOf(key),
    key,
    name,
    ...(called === undefined ? {} : { called }),
    health: healthOf(text(record, "health")),
    says: text(record, "says") ?? "",
    // A side absent, null or unreadable is said from the looks listed beside it, so the
    // machine's standing line names what they do, cut as the daemon cuts one.
    side: sided ?? sideOf((listed ?? []).map((look) => look.side)),
    looks: torn ? undefined : listed,
    address: text(record, "address"),
    ties: tiesOf(record["ties"]),
  };
}

/** Where a thing's record is found by its key: one watch's, or several kinds'. */
interface Holds {
  get(key: string): Record | undefined;
}

/**
 * The things of the two watches as one, each key found in its kind's: a
 * machine's record and a builder's come on watches of their own.
 */
function thingsHeld(machines: Held, builders: Held): Holds {
  return {
    get: (key) => (kindOf(key) === "builder" ? builders : machines).get(key),
  };
}

/** The kind a thing's key names, as `machine:kestrel` opens. */
function kindOf(key: string): string {
  return key.slice(0, Math.max(0, key.indexOf(":")));
}

/** The bytes a key holds as they are, as the daemon's does (its homes.rs). */
const UNRESERVED = /^[A-Za-z0-9._~-]$/u;

/**
 * The key of a thing of `kind` the node named `name`, as the daemon keys one
 * (its keys.rs): each byte of the name but letters, digits and `-._~`
 * percent-encoded, so an address naming a machine as its node does finds
 * the one so named and no other shown alike. One the node named none is
 * keyed by its place, so no name finds it.
 */
function keyOf(kind: string, name: string): string {
  const encoded = [...new TextEncoder().encode(name)].map((byte) => {
    const char = String.fromCodePoint(byte);
    return UNRESERVED.test(char) ? char : `%${byte.toString(16).toUpperCase().padStart(2, "0")}`;
  });
  return `${kind}:${encoded.join("")}`;
}

/**
 * Whether `thing` is the machine `here` names, the one the summary says it
 * was read on, by its key rather than the name shown: a peer whose node
 * name differs from this one's only by a hidden character is shown by the
 * same plain name, a second given one name is keyed past it (`kite#2`),
 * and one the node named none is keyed by its place, so none is this one.
 */
function isHere(thing: Pick<Thing, "key">, here: string): boolean {
  return thing.key === keyOf("machine", here);
}

/**
 * A thing's key past its kind, which no other thing of its kind holds, for a
 * row drawn of it to be told from one drawn of another shown alike.
 */
function keyName(thing: Pick<Thing, "key">): string {
  return thing.key.slice(thing.key.indexOf(":") + 1);
}

/**
 * The name the map knows `thing` by, the node's own: the one it is called by
 * where it is shown by another, its shown one where the two agree. None for
 * a thing the node named none, keyed by its place (`machine:#1`), which has
 * no place on the map to open, while the unnamed it is shown as may open
 * the one the node named so. Two the node gave one name share it, and the
 * map, which finds a machine by the node's name, can't tell them apart, so
 * the second's link opens the map where it finds the first (`kite#2`).
 */
function mapName(thing: Pick<Thing, "key" | "name" | "called">): string | undefined {
  return keyName(thing).startsWith("#") ? undefined : (thing.called ?? thing.name);
}

/** The things of the kind `kind` in `part`, in its order. */
function thingsOf(part: Part | undefined, kind: string): readonly Thing[] {
  return part?.things.filter((thing) => thing.kind === kind) ?? [];
}

/** The part `name`, read from its record and its things'. */
function partOf(parts: Held, things: Holds, name: string, unread: string[]): Part | undefined {
  const record = parts.get(`part:${name}`);
  if (record === undefined) {
    unread.push(`part:${name} wasn't told`);
    return undefined;
  }
  const deeper = object(record, "deeper") ?? {};
  const says = (field: string): string => {
    const value = deeper[field];
    return typeof value === "string" ? value : "";
  };
  const keys = texts(record, "things") ?? [];
  const untold = keys.filter((key) => things.get(key) === undefined);
  return {
    part: name,
    health: healthOf(text(record, "health")),
    says: text(record, "says") ?? "",
    side: texts(record, "side") ?? [],
    holds: text(record, "holds"),
    things: keys.map((key) => thingOf(things, key, unread)).filter((thing) => thing !== undefined),
    named: keys.map((key) => key.slice(key.indexOf(":") + 1)),
    untold: untold.length,
    machinesUntold: untold.filter((key) => kindOf(key) === "machine").length,
    deeper: {
      command: copyable(says("command")) ? says("command") : "",
      site: says("site"),
      launcher: says("launcher"),
    },
  };
}

/**
 * The system the watches hold, or none until the summary is told: the
 * summary's, the parts' and the things' (`thingsHeld`).
 */
function systemOf(summaries: Held, parts: Held, things: Holds): System | undefined {
  const summary = summaries.get("summary");
  if (summary === undefined) {
    return undefined;
  }
  const unread: string[] = [];
  const names = texts(summary, "parts");
  if (names === undefined) {
    unread.push("the summary named no parts");
  }
  return {
    untold: (names ?? []).filter((name) => parts.get(`part:${name}`) === undefined),
    machine: text(summary, "machine") ?? "",
    readAt: text(summary, "read_at") ?? "",
    health: healthOf(text(summary, "health")),
    parts: (names ?? [])
      .map((name) => partOf(parts, things, name, unread))
      .filter((part) => part !== undefined),
    unread,
  };
}

/**
 * Whether the page may draw: once every watch in `kinds` has told its records
 * whole, or can't, since it's broken or stale. Drawn sooner, a page paints
 * the summary's half and then jumps as each later kind lands.
 */
function allTold(
  kinds: readonly string[],
  told: ReadonlySet<string>,
  standings: ReadonlyMap<string, { readonly state: string }>,
): boolean {
  return kinds.every((kind) => {
    const state = standings.get(kind)?.state;
    return told.has(kind) || state === "broken" || state === "stale";
  });
}

export type { Deeper, Health, Part, System, Thing, ThingLook };
export {
  allTold,
  capital,
  keyName,
  isHere,
  keyOf,
  mapName,
  named,
  numbered,
  systemOf,
  thingsHeld,
  thingsOf,
  WORDS,
};

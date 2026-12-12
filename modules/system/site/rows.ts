// The words of the rows that stand for many: each part of the cloud and those at hand past the
// eight drawn whole, how many machines each holds and what asks among them; the one quiet
// sentence naming those stopped on purpose; what a row says of a machine it keeps only while
// the reader holds it; what the machines of a row share; the days those
// out of reach were last heard over; and each part across the machines, the mycelium, the
// network, the code and the builders, with its one figure. What one machine is said in is
// machine.ts's. Nothing here touches the page, and nothing is said of what wasn't read or told
// but that it wasn't.

import { asksSaid, cellsSaid, daySaid, few, many, NOT_READ, type Phrase, size } from "./machine.ts";
import { capital, numbered, type Part, type System, type Thing, thingsOf } from "./model.ts";
import { asking, type Listed, STOPPED_NAMED } from "./outline.ts";
import { cellsOn, type Heard, type Tone, tailOf, toneOf, worse } from "./readings.ts";
import { type Figures, lost } from "./ties.ts";

/** The note a part carries when read from its owner's last answer (the daemon's kept.rs). */
const KEPT = /^as read at /u;

/** The item a side ends with when it had more than it lists, as the daemon says it. */
const MORE = /^and (?<count>\d+) more worth a look$/u;

/** What a look that names a nearly full disk opens with, as the daemon words it. */
const NEARLY_FULL = /^nearly full disk\b/u;

/**
 * What asks among the machines of one row, in a few words: how many disks are nearly full
 * where that is all that asks, else how many are in trouble and how many worth a look. Every
 * machine with a look of its own is among them, whatever its tone, as the tab counts it.
 */
function asksAmong(machines: readonly Thing[]): Pick<Phrase, "asks" | "tone"> {
  const asks = machines.map((each) => asksSaid(each)).filter((each) => each.asks !== "");
  if (asks.length === 0) {
    return { asks: "", tone: "well" };
  }
  const tone = asks.reduce<Tone>((worst, each) => worse(worst, each.tone), "look");
  if (asks.every((each) => NEARLY_FULL.test(each.asks))) {
    const disks = asks.length === 1 ? "one disk" : `${few(asks.length)} disks`;
    return { asks: `${disks} nearly full`, tone };
  }
  const troubled = asks.filter((each) => each.tone === "trouble").length;
  const looked = asks.length - troubled;
  const said = [
    troubled === 0 ? "" : `${few(troubled)} in trouble`,
    looked === 0 ? "" : `${few(looked)} worth a look`,
  ].filter(Boolean);
  return { asks: said.join(" and "), tone };
}

/** What the row of the cloud's machines at work says: how many, and what asks among them. */
function workPhrase(machines: readonly Thing[]): Phrase {
  return { said: many(machines.length, "machine"), ...asksAmong(machines) };
}

/** What machines that hold no cells are said to hold, when every one's cells were read. */
const NOTHING = "holding nothing";

/**
 * What `machines` holding no cells are said to hold: nothing, or how many had no cells read
 * where the mycelium's health wasn't, since those may hold some.
 */
function holdingSaid(machines: readonly Thing[]): string {
  const unread = machines.filter((each) => cellsOn(each) === undefined).length;
  if (unread === 0) {
    return NOTHING;
  }
  return unread === machines.length ? "their cells not read" : `${few(unread)} with cells not read`;
}

/** `said`, then that cells among `machines` weren't read, where any weren't. */
function cellsUnread(said: string, machines: readonly Thing[]): string {
  const holding = holdingSaid(machines);
  return holding === NOTHING ? said : `${said}, ${holding}`;
}

/**
 * What the row of the cloud's idle machines says: how many are ready and hold nothing, with how
 * many had no cells read, since those may hold some.
 */
function idlePhrase(machines: readonly Thing[]): Phrase {
  const ready = `${machines.length.toLocaleString("en-CA")} ready`;
  return { said: `${ready}, ${holdingSaid(machines)}`, ...asksAmong(machines) };
}

/**
 * What asks among machines some of which are out of reach: how many of those still hold cells,
 * said as `where` places them, then what any other carries, since the tab counts both. Each
 * machine is said once, as the tab counts it: one that holds cells and carries a look too is
 * among those that hold cells, and its look is said on its own row, its tone kept here.
 */
function leftAndAsks(machines: readonly Thing[], where: string): Pick<Phrase, "asks" | "tone"> {
  const holds = (each: Thing): boolean => lost(each.ties) && (cellsOn(each) ?? 0) > 0;
  const stranded = machines.filter(holds).length;
  const hold =
    stranded === 1 ? `one ${where}still holds cells` : `${few(stranded)} ${where}still hold cells`;
  const carried = asksAmong(machines.filter((each) => !holds(each)));
  return {
    asks: [stranded === 0 ? "" : hold, carried.asks].filter(Boolean).join(" · "),
    tone: worse(stranded === 0 ? "well" : "look", asksAmong(machines).tone),
  };
}

/**
 * What the row of the cloud's machines out of reach says: how many, with how many had no cells
 * read, then how many still hold cells and what else any of them carries.
 */
function awayPhrase(machines: readonly Thing[]): Phrase {
  return {
    said: cellsUnread(many(machines.length, "machine"), machines),
    ...leftAndAsks(machines, ""),
  };
}

/**
 * What the row folding the machines at hand past those drawn whole says: how many, with how
 * many the daemon doesn't tell from the cloud's yet, which are at hand only until it does, then
 * what asks among them.
 */
function morePhrase(machines: readonly Thing[]): Phrase {
  const untold = machines.filter((each) => each.ties.figures.lent === undefined).length;
  const count = many(machines.length, "machine");
  const from = "not yet told from the cloud's";
  let said = count;
  if (untold === machines.length) {
    said = `${count}, ${from}`;
  } else if (untold > 0) {
    said = `${count}, ${few(untold)} ${from}`;
  }
  return { said, ...leftAndAsks(machines, "out of reach ") };
}

/** The rows that name only some of their machines, as each counts the rest. */
type Counting = "idle" | "away" | "more";

/**
 * The quiet line counting the machines `rest` that the row `of` doesn't name, or none where it
 * names them all: the idle ready and holding nothing, those out of reach holding nothing, at
 * hand or the cloud's. Nothing is said to be held only where cells were read, and of the rest
 * only that theirs weren't, since those may hold some.
 */
function restSaid(rest: readonly Thing[], of: Counting): string {
  const count = rest.length.toLocaleString("en-CA");
  const holding = holdingSaid(rest);
  if (rest.length === 0) {
    return "";
  }
  if (of === "idle") {
    return `and ${count} more, each ready${holding === NOTHING ? " and " : ", "}${holding}`;
  }
  if (of === "more") {
    return `and ${count} more out of reach, ${holding}`;
  }
  const unread = rest.filter((each) => cellsOn(each) === undefined).length;
  const none = rest.length - unread;
  const whose = none === 0 ? `${count} of them` : few(unread);
  return [
    none === 0 ? "" : `${none.toLocaleString("en-CA")} of them hold nothing`,
    unread === 0 ? "" : `${whose} with cells not read`,
  ]
    .filter(Boolean)
    .join(", ");
}

/** The cells the machines of a row hold between them. */
function cellsAmong(machines: readonly Thing[]): number {
  return machines.reduce((sum, each) => sum + (cellsOn(each) ?? 0), 0);
}

/**
 * The most cells the machines of a row could hold between them, where every one declares its
 * most; none where any doesn't, since that one takes any number and the row has no most.
 */
function mostAmong(machines: readonly Thing[]): number | undefined {
  const mosts = machines.map((each) => each.ties.figures.cellsAtMost);
  return mosts.length === 0 || mosts.includes(undefined)
    ? undefined
    : mosts.reduce<number>((sum, most) => sum + (most ?? 0), 0);
}

/**
 * The cells a row's machines hold against the `most` they could, in words: "79 of the 300 they
 * hold at most", as its ground draws them. Said of `who` where not every machine of the row
 * could take a cell, and of `what`, where no label beside the words says cells.
 */
function againstSaid(held: number, most: number, who = "they", what = ""): string {
  const count = held === 0 ? "none" : held.toLocaleString("en-CA");
  return `${count} of the ${most.toLocaleString("en-CA")} ${what}${who} hold at most`;
}

/**
 * What a row for many says where `kept` of the machines it `lists` are there only because
 * the reader holds them: `own`, what it says of the rest, and nothing of those kept, whose
 * own rows say how they stand, so no reading lengthens the line above them; where it lists
 * no other, that it keeps them. What asks is said of all it lists, those out of reach as
 * `where` places them, so the tab counts no look the row doesn't say.
 */
function keptPhrase(own: Phrase, kept: number, lists: readonly Thing[], where: string): Phrase {
  if (kept === 0) {
    return own;
  }
  const held =
    kept === 1 ? "one kept here while you have it" : `${few(kept)} kept here while you have them`;
  return { said: lists.length === kept ? held : own.said, ...leftAndAsks(lists, where) };
}

/**
 * A machine's name as a sentence says it: whole where its node's entry says it is Joel's own,
 * and by its last digits otherwise, as the cloud's go.
 */
function nameSaid(thing: Thing): string {
  if (thing.ties.figures.lent === false) {
    return thing.name;
  }
  const tail = tailOf(thing.name);
  return `${tail.cut ? "\u2026" : ""}${tail.said}`;
}

/** The machines stopped on purpose, in the one quiet sentence that names them. */
interface StoppedSaid {
  /** How many are stopped, as "Two machines stopped". */
  readonly count: string;
  /** Their names, the first few, and how many more. */
  readonly names: string;
}

/**
 * The machines stopped on purpose, in one sentence, since being stopped is nothing wrong: how
 * many, then the first nine by name and the rest counted.
 */
function stoppedSaid(stopped: readonly Thing[]): StoppedSaid {
  const names = stopped.slice(0, STOPPED_NAMED).map(nameSaid);
  const past = stopped.length - names.length;
  let listed = names.join(", ");
  if (past > 0) {
    listed = `${listed} and ${past.toLocaleString("en-CA")} more`;
  } else if (names.length > 1) {
    listed = `${names.slice(0, -1).join(", ")} and ${names.at(-1) ?? ""}`;
  }
  const machines = stopped.length === 1 ? "machine" : "machines";
  return { count: `${capital(numbered(stopped.length))} ${machines} stopped`, names: listed };
}

/**
 * What asks among those stopped, said after the sentence naming them, since stopped, a disk
 * nearly full is still Joel's to know of: the one machine's own look where one is stopped, and
 * how many among them where several are, so it never reads as another row's count.
 */
function stoppedAsks(stopped: readonly Thing[]): Pick<Phrase, "asks" | "tone"> {
  const [only] = stopped;
  if (stopped.length === 1 && only !== undefined) {
    return asksSaid(only);
  }
  const among = asksAmong(stopped);
  return among.asks === "" ? among : { ...among, asks: `${among.asks} among them` };
}

/** What every machine of a row shares, said once under them: its cores, memory and disk. */
function eachSaid(machines: readonly Thing[]): string {
  const same = <T>(of: (figures: Figures) => T | undefined): T | undefined => {
    const first = machines[0] === undefined ? undefined : of(machines[0].ties.figures);
    return machines.every((each) => of(each.ties.figures) === first) ? first : undefined;
  };
  const cores = same((figures) => figures.cores);
  const memory = same((figures) => figures.memory);
  const disk = same((figures) => figures.disk);
  return [
    cores === undefined ? "" : many(cores, "core"),
    memory === undefined ? "" : `${size(memory)} of memory`,
    disk === undefined ? "" : `a ${size(disk)} disk`,
  ]
    .filter(Boolean)
    .join(", ");
}

/** The days machines were last heard over, as the words beside their bars say them. */
function daysSaid(heard: Heard, now: number): string {
  if (heard.days.length === 0) {
    return "";
  }
  const first = new Date(heard.from);
  const last = new Date(now);
  const sameMonth =
    first.getMonth() === last.getMonth() && first.getFullYear() === last.getFullYear();
  const from = sameMonth ? String(first.getDate()) : daySaid(heard.from, now);
  if (heard.days.length === 1) {
    return "all today";
  }
  return `a bar a day, ${heard.earlier ? "from before " : ""}${from} to ${daySaid(now, now)}`;
}

/** One part across the machines: its name, how it stands, what it says and its one figure. */
interface Across {
  readonly part: string;
  readonly name: string;
  readonly tone: Tone;
  readonly says: string;
  readonly figure: string;
  /** Whether its record hasn't come, so nothing is known of it: no look, and no way to it. */
  readonly untold?: true;
}

/** The other parts, said across the machines, in the order they are drawn. */
const PARTS: readonly (readonly [string, string])[] = [
  ["mycelium", "Mycelium"],
  ["network", "Network"],
  ["code", "Code"],
];

/** How a part's side opens when it counts what the network holds. */
const DEVICES = /^(?<count>[\d,]+) devices?\b/u;

/** What one part says across the machines: what is worth a look in it, or that nothing is. */
function partSays(part: Part): string {
  if (part.health === "unread") {
    return `${NOT_READ}: ${part.says}`;
  }
  const kept = part.side.filter((words) => KEPT.test(words));
  const own = part.side.filter((words) => !KEPT.test(words));
  const [first, ...rest] = own;
  if (first === undefined) {
    return ["nothing in it is worth a look", ...kept].join("; ");
  }
  // The daemon's own count of what its side left out is added to those it lists.
  const more = rest.reduce(
    (sum, words) => sum + Number(MORE.exec(words)?.groups?.["count"] ?? 1),
    0,
  );
  return [`${first}${more === 0 ? "" : `, and ${more} more`}`, ...kept].join("; ");
}

/** The one figure of each part: the cells on every machine, the devices, this machine's trees. */
function partFigure(part: Part, machines: readonly Thing[]): string {
  if (part.part === "mycelium") {
    return machines.some((each) => cellsOn(each) !== undefined)
      ? cellsSaid(cellsAmong(machines))
      : "";
  }
  if (part.part === "network") {
    const count = DEVICES.exec(part.holds ?? "")?.groups?.["count"];
    return count === undefined ? "" : `${count} ${count === "1" ? "device" : "devices"}`;
  }
  const trees = machines.find((each) => each.ties.code !== undefined)?.ties.code?.trees;
  return trees === undefined ? "" : many(trees, "tree");
}

/** The builders the machines send builds to, as one row: the worst one's line, and how many. */
function buildersAcross(builders: readonly Thing[]): Across | undefined {
  const tone = builders.reduce<Tone>((worst, each) => worse(worst, toneOf(each.health)), "well");
  const lead = builders.find((each) => toneOf(each.health) === tone);
  if (lead === undefined) {
    return undefined;
  }
  const more = builders.length > 1 ? `, and ${builders.length - 1} more` : "";
  return {
    part: "builders",
    name: "Builders",
    tone,
    says: `${lead.name} ${lead.says}${more}`,
    figure: builders.length.toLocaleString("en-CA"),
  };
}

/**
 * The parts across the machines, a row each: the mycelium, the network and the code, one whose
 * record hasn't come said not read yet, then the builders where the node names any.
 */
function acrossOf(system: System): readonly Across[] {
  const machinesPart = system.parts.find((part) => part.part === "machines");
  const machines = thingsOf(machinesPart, "machine");
  const parts = PARTS.map(([part, name]): Across => {
    const told = system.parts.find((each) => each.part === part);
    return told === undefined
      ? { part, name, tone: "unread", says: `${NOT_READ} yet`, figure: "", untold: true }
      : {
          part,
          name,
          tone: toneOf(told.health),
          says: partSays(told),
          figure: partFigure(told, machines),
        };
  });
  const builders = buildersAcross(thingsOf(machinesPart, "builder"));
  return builders === undefined ? parts : [...parts, builders];
}

/** `rows` by name, as a sentence lists them: "the mycelium, the network and your code". */
function partsNamed(rows: readonly Across[]): string {
  const names = rows.map((row) => (row.part === "code" ? "your code" : `the ${row.part}`));
  return names.length < 2
    ? (names[0] ?? "")
    : `${names.slice(0, -1).join(", ")} and ${names.at(-1) ?? ""}`;
}

/**
 * What the row of the parts across the machines says: which are worth a look, by name, and
 * which aren't read yet, their records not having come. That nothing in them is worth a look
 * is said only once every one has told.
 */
function acrossPhrase(rows: readonly Across[]): Phrase {
  const untold = rows.filter((row) => row.untold);
  const asks = rows.filter((row) => row.tone !== "well" && !row.untold);
  if (untold.length + asks.length === 0) {
    return { said: "nothing in them is worth a look", asks: "", tone: "well" };
  }
  return {
    said: untold.length === 0 ? "" : `${partsNamed(untold)} ${NOT_READ} yet`,
    asks: partsNamed(asks),
    tone: asks.reduce<Tone>((worst, row) => worse(worst, row.tone), "unread"),
  };
}

/**
 * How many things are worth a look, as the tab counts them: each machine that asks, in reach,
 * out of reach or stopped, and each part across them that was told. A row says each one it
 * counts, so the tab never counts a look the page doesn't say.
 */
function worthOf(listed: Listed, rows: readonly Across[]): number {
  const machines = [
    ...listed.hand,
    ...listed.more,
    ...listed.work,
    ...listed.idle,
    ...listed.away,
    ...listed.stopped,
  ];
  return (
    machines.filter(asking).length + rows.filter((row) => row.tone !== "well" && !row.untold).length
  );
}

/**
 * What the machines part says that no machine does: the note it carries when it was read from
 * its owner's last answer, as a sentence. It is no look: the daemon leaves a read missed once
 * its kept answer is too old to stand on, so one it still stands on is how the page was read,
 * said where the page says how live it is.
 */
function machinesKept(system: System): string {
  const part = system.parts.find((each) => each.part === "machines");
  if (part === undefined || part.health === "unread") {
    return "";
  }
  const own = part.side.filter((words) => KEPT.test(words));
  return own.length === 0 ? "" : `Machines ${own.join("; ")}.`;
}

/** The tab's title: the page's name, and how many things are worth a look when any is. */
function tabOf(worth: number): string {
  return worth === 0
    ? "Your Machines"
    : `Your Machines: ${worth.toLocaleString("en-CA")} worth a look`;
}

export type { Across, StoppedSaid };
export {
  acrossOf,
  acrossPhrase,
  againstSaid,
  awayPhrase,
  cellsAmong,
  daysSaid,
  eachSaid,
  holdingSaid,
  idlePhrase,
  keptPhrase,
  machinesKept,
  morePhrase,
  mostAmong,
  nameSaid,
  restSaid,
  stoppedAsks,
  stoppedSaid,
  tabOf,
  workPhrase,
  worthOf,
};

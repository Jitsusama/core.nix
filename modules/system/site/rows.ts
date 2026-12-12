// The words of the rows that stand for many: each part of the cloud, how many machines it holds
// and what asks among them; the one quiet sentence naming those stopped on purpose; what the
// machines of a row share; the days those out of reach were last heard over; and each part
// across the machines, the mycelium, the network, the code and the builders, with its one
// figure. What one machine is said in is machine.ts's. Nothing here touches the page.

import { asksSaid, cellsSaid, daySaid, few, many, NOT_READ, type Phrase, size } from "./machine.ts";
import { capital, numbered, type Part, type System, type Thing, thingsOf } from "./model.ts";
import {
  asksOf,
  cellsOn,
  type Heard,
  type Listed,
  STOPPED_NAMED,
  strandedOf,
  type Tone,
  tailOf,
  toneOf,
  worse,
} from "./outline.ts";
import { type Figures, lost } from "./ties.ts";

/** The note a part carries when read from its owner's last answer (the daemon's kept.rs). */
const KEPT = /^as read at /u;

/** The item a side ends with when it had more than it lists, as the daemon says it. */
const MORE = /^and (?<count>\d+) more worth a look$/u;

/** What a look that names a nearly full disk opens with, as the daemon words it. */
const NEARLY_FULL = /^nearly full disk\b/u;

/**
 * What asks among the machines of one row of the cloud, in a few words: how many disks are
 * nearly full where that is all that asks, else how many are in trouble and how many worth a
 * look.
 */
function groupAsks(machines: readonly Thing[]): Pick<Phrase, "asks" | "tone"> {
  const asking = machines
    .map((each) => asksSaid(each))
    .filter((each) => each.tone === "look" || each.tone === "trouble");
  if (asking.length === 0) {
    return { asks: "", tone: "well" };
  }
  const tone = asking.reduce<Tone>((worst, each) => worse(worst, each.tone), "well");
  if (asking.every((each) => NEARLY_FULL.test(each.asks))) {
    const disks = asking.length === 1 ? "one disk" : `${few(asking.length)} disks`;
    return { asks: `${disks} nearly full`, tone };
  }
  const troubled = asking.filter((each) => each.tone === "trouble").length;
  const looked = asking.length - troubled;
  const said = [
    troubled === 0 ? "" : `${few(troubled)} in trouble`,
    looked === 0 ? "" : `${few(looked)} worth a look`,
  ].filter(Boolean);
  return { asks: said.join(" and "), tone };
}

/** What the row of the cloud's machines at work says: how many, and what asks among them. */
function workPhrase(machines: readonly Thing[]): Phrase {
  return { said: many(machines.length, "machine"), ...groupAsks(machines) };
}

/**
 * What the row of the cloud's idle machines says: how many are ready and hold nothing, with how
 * many had no cells read where the mycelium's health wasn't, since those may hold some.
 */
function idlePhrase(machines: readonly Thing[]): Phrase {
  const unread = machines.filter((each) => cellsOn(each) === undefined).length;
  const ready = `${machines.length.toLocaleString("en-CA")} ready`;
  let holding = "holding nothing";
  if (unread === machines.length) {
    holding = "their cells not read";
  } else if (unread > 0) {
    holding = `${few(unread)} with cells not read`;
  }
  return { said: `${ready}, ${holding}`, ...groupAsks(machines) };
}

/** What the row of the cloud's machines out of reach says: how many, and how many hold cells. */
function awayPhrase(machines: readonly Thing[]): Phrase {
  const stranded = strandedOf(machines).length;
  const hold = stranded === 1 ? "one still holds cells" : `${few(stranded)} still hold cells`;
  return {
    said: many(machines.length, "machine"),
    asks: stranded === 0 ? "" : hold,
    tone: stranded === 0 ? "well" : "look",
  };
}

/** The cells the machines of a row hold between them. */
function cellsAmong(machines: readonly Thing[]): number {
  return machines.reduce((sum, each) => sum + (cellsOn(each) ?? 0), 0);
}

/** A machine's name as a sentence says it: a cloud machine's by its last digits. */
function nameSaid(thing: Thing): string {
  if (thing.ties.figures.costsMoney !== true) {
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
 * The parts across the machines, a row each: the mycelium, the network and the code, each where
 * its record was told, then the builders where the node names any.
 */
function acrossOf(system: System): readonly Across[] {
  const machinesPart = system.parts.find((part) => part.part === "machines");
  const machines = thingsOf(machinesPart, "machine");
  const parts = PARTS.flatMap(([part, name]) => {
    const told = system.parts.find((each) => each.part === part);
    return told === undefined
      ? []
      : [
          {
            part,
            name,
            tone: toneOf(told.health),
            says: partSays(told),
            figure: partFigure(told, machines),
          },
        ];
  });
  const builders = buildersAcross(thingsOf(machinesPart, "builder"));
  return builders === undefined ? parts : [...parts, builders];
}

/** What the row of the parts across the machines says: which are worth a look, by name. */
function acrossPhrase(rows: readonly Across[]): Phrase {
  const asking = rows.filter((row) => row.tone !== "well");
  if (asking.length === 0) {
    return { said: "nothing in them is worth a look", asks: "", tone: "well" };
  }
  const names = asking.map((row) => (row.part === "code" ? "your code" : `the ${row.part}`));
  const listed =
    names.length === 1 ? names[0] : `${names.slice(0, -1).join(", ")} and ${names.at(-1) ?? ""}`;
  return {
    said: "",
    asks: listed ?? "",
    tone: asking.reduce<Tone>((worst, row) => worse(worst, row.tone), "well"),
  };
}

/**
 * How many things are worth a look, as the tab counts them: each machine in reach that is, each
 * out of reach that still holds cells, and each part across them.
 */
function worthOf(listed: Listed, rows: readonly Across[]): number {
  const asking = (machines: readonly Thing[]): number =>
    machines.filter((each) => asksOf(each).length > 0).length;
  const hand = listed.hand.filter(
    (each) => asksOf(each).length > 0 || (lost(each.ties) && (cellsOn(each) ?? 0) > 0),
  ).length;
  return (
    hand +
    asking(listed.work) +
    asking(listed.idle) +
    strandedOf(listed.away).length +
    rows.filter((row) => row.tone !== "well").length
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
  awayPhrase,
  cellsAmong,
  daysSaid,
  eachSaid,
  idlePhrase,
  machinesKept,
  stoppedSaid,
  tabOf,
  workPhrase,
  worthOf,
};

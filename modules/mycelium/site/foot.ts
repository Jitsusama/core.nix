// The one small line at the map's foot, and the page's one live region: how
// many cells there are and how many pairs talk, how many need him, and when
// it was read; reaching, until the node has said who talks with whom, or
// that it never will, where the node is too old to; and, only while it is
// so, how many machines or builders want tending, and that the realm is out
// of balance. Machines and builders are not drawn on the map, so this line
// is where their trouble shows: as a count in the line's own quiet words,
// which leads to the first of their rows, where each says why. Decided
// from the reading alone, apart from the drawing, so each can be tried alone.

import type { Standing } from "../../local-sites/kit/feed.ts";
import { clockTime, said } from "../../local-sites/kit/status.ts";
import { cellsOf } from "./cells.ts";
import { heldFlags, type MachineFacts, machineTrouble } from "./health.ts";
import type { Now } from "./model.ts";
import type { Web } from "./web.ts";
import { type Builder, builderFails, NUMBER, plural } from "./words.ts";

/** A machine or a builder in trouble: its row's key in the outline, its name and why. */
interface Trouble {
  readonly key: string;
  readonly name: string;
  readonly why: string;
}

/** What the foot says, each part apart, so the page can set its links among them. */
interface Foot {
  /** How the line stands, for its dot. */
  readonly state: Standing["state"];
  /** What it says first: the cells, or that it is reaching, or that it isn't live. */
  readonly lead: string;
  /** How many pairs talk, which a phone leaves out, and a note or a network takes the place of. */
  readonly pairs: string;
  /**
   * What is said of the one network the map is opened on (network.ts), or nothing: after
   * who needs him and what wants tending, so a phone's line, cut at its third, loses neither.
   */
  readonly network: string;
  /** How many cells need him, or none. */
  readonly needs: number;
  /** How many looks wait on him under a cell on the map, and the first cell that holds one. */
  readonly looks: number;
  readonly look: string;
  /** When it was read, or how it stands where it isn't live; a phone leaves it out. */
  readonly read: string;
  readonly troubles: readonly Trouble[];
  /** Whether the realm is out of balance. */
  readonly unbalanced: boolean;
  /** What the page last had to say of an act: a way with nothing along it, new work sent. */
  readonly note: string;
}

/** What the foot is told of. */
interface Told {
  readonly now: Now | undefined;
  /** The web as drawn: none until it is laid out. */
  readonly web: Web | undefined;
  /** The worst of the watches' standings. */
  readonly standing: Standing | undefined;
  /** The machine whose node is read, where the page is told. */
  readonly home: string | undefined;
  /** What the watches couldn't read. */
  readonly unread: readonly string[];
  /** Whether the node tells its cells and refused to tell its ties, as one too old does. */
  readonly tieless: boolean;
  readonly note: string;
  /** What is said of the network held, where one is. */
  readonly network?: string;
  /** Whether the reading is of an earlier moment of the day (past.ts), read at no clock. */
  readonly past?: boolean;
  /**
   * The web as it stands now, where `web` is of an earlier moment: who needs him and which
   * looks wait are of now whatever moment is drawn, since they are his to act on now.
   */
  readonly live?: Web | undefined;
}

/** A machine as the reading holds one, read as the facts its health is judged by. */
function machinesOf(now: Now): readonly MachineFacts[] {
  return now.machines.filter(
    (machine): machine is MachineFacts & Now["machines"][number] =>
      typeof machine["name"] === "string",
  );
}

/**
 * The machines and builders of `now` in trouble, the machines first: a
 * machine that wants tending, with why in a few words, and a builder that
 * didn't answer when last reached. Each one's row in the outline says the
 * rest of how it stands. A machine that isn't answering and holds no cell
 * is no trouble, since nothing of his is on it: a lent machine whose time
 * ran out stays in the node's record, and a day leaves dozens.
 */
function troublesOf(now: Now): Trouble[] {
  const read = troublesRead.get(now) ?? troublesIn(now);
  troublesRead.set(now, read);
  return read;
}

/**
 * What each reading's troubles were read as: the foot is said again at
 * each key, and reading which machines hold a cell reads every cell, which
 * at ten thousand took a key 15 ms it had no use for.
 */
const troublesRead = new WeakMap<Now, Trouble[]>();

/** The troubles of `now`, read whole. */
function troublesIn(now: Now): Trouble[] {
  const holds = new Set(cellsOf(now).map((cell) => cell.machine));
  const machines = machinesOf(now).flatMap((machine) => {
    const gone = machine.state !== "ready" && !holds.has(machine.name);
    const why = gone ? [] : machineTrouble(machine);
    return why.length > 0
      ? [{ key: `m:${machine.name}`, name: machine.name, why: why.join("; ") }]
      : [];
  });
  const builders = now.builders.filter(builderFails).map((builder: Builder) => ({
    key: `b:${builder.name}`,
    name: builder.name,
    why: "a builder, not answering",
  }));
  return [...machines, ...builders];
}

/** What the foot says of those in trouble: the row it leads to, the words, and each by name. */
interface TroubleSaid {
  readonly key: string;
  readonly words: string;
  /** Each in trouble by name with why, which resting on the words says. */
  readonly each: string;
}

/**
 * What the foot says of `troubles`, with the row it leads to: how many
 * want tending, in one phrase that leads to the first, so the foot stays
 * one quiet line whatever the day, no longer for one than a short
 * machine's name and why were. A name of 37 characters and why, in the
 * ink of trouble, was most of the foot and the loudest words on the page;
 * the row it leads to says both.
 */
function troubleWords(troubles: readonly Trouble[]): readonly TroubleSaid[] {
  const [first] = troubles;
  if (first === undefined) {
    return [];
  }
  const many = troubles.length;
  const words = `${NUMBER.format(many)} ${many === 1 ? "wants" : "want"} tending`;
  return [
    { key: first.key, words, each: troubles.map((one) => `${one.name}: ${one.why}`).join("; ") },
  ];
}

/** Whose node the page reads: the machine's, by name once the page is told it. */
function nodeOf(home: string | undefined): string {
  return home ? `${home}'s node` : "this machine's node";
}

/** How many of `web`'s marks are cells, husks and receptors left out, and how many need him. */
function countsOf(web: Web): { cells: number; needs: number } {
  const cells = [...web.marks.values()].filter((mark) => mark.cell?.receptor === false);
  return {
    cells: cells.length,
    needs: cells.filter((mark) => mark.cell?.standing === "asks").length,
  };
}

/** What `told` says of a network held, or nothing where none is. */
const networkOf = (told: Told): string => told.network ?? "";

/** What the foot says of `told`. */
function footOf(told: Told): Foot {
  const { now, web, standing } = told;
  const trouble = told.unread.length > 0 ? ` Couldn't read: ${told.unread.join("; ")}.` : "";
  const state = standing?.state ?? "connecting";
  const network = networkOf(told);
  const quiet = {
    pairs: "",
    network: "",
    needs: 0,
    looks: 0,
    look: "",
    troubles: [],
    unbalanced: false,
  };
  if (web === undefined && told.tieless) {
    // The web is laid out by who talks with whom, so a node that will never say draws none:
    // said once, as a thing that has stopped, and no longer as reaching.
    const lead = `No map can be drawn: ${nodeOf(told.home)} is too old to say who talks with whom.`;
    return { ...quiet, note: told.note, state: "broken", lead: `${lead}${trouble}`, read: "" };
  }
  if (now === undefined || web === undefined) {
    // Nothing drawn yet: reaching the node, or why it can't be.
    const lead =
      standing === undefined || state === "connecting" || state === "live"
        ? `Reaching ${nodeOf(told.home)}.`
        : said(standing);
    return { ...quiet, note: told.note, state, lead: `${lead}${trouble}`, read: "" };
  }
  const counts = countsOf(web);
  const { looks } = told.live ?? web;
  const stopped = standing !== undefined && (state === "stale" || state === "broken");
  // What the page says of an act takes the place of how many pairs talk, the quietest of
  // the line's parts, until the next act: so a fleet's line with a machine that wants
  // tending and a realm out of balance is still one line at a desk with a note said. So
  // does what it says of a network held, for as long as it is.
  const talking = `${web.pairs.length === 1 ? "pair" : "pairs"} talking`;
  // An earlier moment was read at no clock: the line says of when it is, as it stood.
  const when = `${told.past === true ? "as it stood at" : "read"} ${clockTime(Date.parse(web.at))}`;
  const pairs = `${NUMBER.format(web.pairs.length)} ${talking}`;
  return {
    state,
    lead: plural(counts.cells, "cell"),
    pairs: `${told.note}${network}` === "" ? pairs : "",
    network,
    needs: told.live === undefined ? counts.needs : countsOf(told.live).needs,
    looks: [...looks.values()].reduce((sum, each) => sum + each.length, 0),
    look: looks.keys().next().value ?? "",
    read: `${stopped ? said(standing) : when}${trouble}`,
    troubles: troublesOf(now),
    unbalanced: heldFlags(now.balance).length > 0,
    note: told.note,
  };
}

/** How many need him, as the foot's link says it. */
function needsWords(needs: number): string {
  return `${NUMBER.format(needs)} ${needs === 1 ? "needs" : "need"} you`;
}

/** How many looks wait on him, as the foot's link says it. */
function looksWords(looks: number): string {
  return `${NUMBER.format(looks)} ${looks === 1 ? "look waits" : "looks wait"}`;
}

/**
 * The foot's words in one line, as a screen reader hears them and as the
 * page knows whether they moved.
 */
function footWords(foot: Foot): string {
  return [
    foot.lead,
    foot.pairs,
    foot.needs > 0 ? needsWords(foot.needs) : "",
    foot.looks > 0 ? looksWords(foot.looks) : "",
    foot.read,
    ...troubleWords(foot.troubles).map((each) => each.words),
    foot.unbalanced ? "unbalanced" : "",
    foot.network,
    foot.note,
  ]
    .filter(Boolean)
    .join(" · ");
}

export type { Foot, Told, Trouble };
export { footOf, footWords, looksWords, needsWords, troublesOf, troubleWords };

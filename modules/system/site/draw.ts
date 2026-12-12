// The machines drawn as one outline: a row for each machine at hand, eight at most and the rest
// folded into one, the cloud as three rows (at work, idle, out of reach), those stopped on
// purpose as one quiet line, and the parts across them as the last row. Each opens in place,
// under itself: a machine at hand to its readings, a row of many to a row for each machine it
// names under one line of heads, and a machine inside that to its own readings. A row's
// children are drawn when it opens, not before, so a hundred machines draw as five rows. A
// machine the reader holds is drawn in the row that listed it, its own row saying how it
// stands now. Which
// row a machine falls in is outline.ts's, what each says machine.ts's and rows.ts's, each
// drawing marks.ts's, and a row's own markup and an opened machine opened.ts's. The cursor is
// never in the markup: the kit marks it on the rows drawn, so moving it draws nothing. Every
// word read from a record is escaped before it reaches the page.

import { ownAddress } from "./address.ts";
import {
  cellsSaid,
  type Fact,
  handPhrase,
  type Phrase,
  readingSaid,
  threeSaid,
  whenSaid,
} from "./machine.ts";
import { across, bars, heap, laptop, MARK, standing } from "./marks.ts";
import { capital, ended, mapName, numbered, type System, type Thing, thingsOf } from "./model.ts";
import {
  carried,
  type Drawing,
  escaped,
  facts,
  HEADS,
  line,
  looksOf,
  machineOpened,
  machineRow,
  type Noted,
  node,
  type Path,
  underNote,
  ways,
} from "./opened.ts";
import {
  ACROSS,
  AWAY,
  IDLE,
  idleNamed,
  type Listed,
  listedOf,
  MORE,
  namedAway,
  rowsOf,
  STOPPED,
  type Stays,
  squaresOf,
  WORK,
} from "./outline.ts";
import { cellsOn, goldOf, heardOf, type Readings, readingsOf, sharedOf } from "./readings.ts";
import {
  type Across,
  acrossOf,
  acrossPhrase,
  againstSaid,
  awayPhrase,
  cellsAmong,
  daysSaid,
  eachSaid,
  idlePhrase,
  keptPhrase,
  morePhrase,
  mostAmong,
  nameSaid,
  restSaid,
  stoppedAsks,
  stoppedSaid,
  workPhrase,
} from "./rows.ts";
import { lost } from "./ties.ts";

/** What a row says after its name: the rest, then what asks, in its tone behind its mark. */
function said({ said: rest, asks, tone }: Phrase): string {
  const asking =
    asks === "" ? "" : `<span class="asks ${tone}">${standing(tone)}${escaped(asks)}</span>`;
  return [escaped(rest), asking].filter(Boolean).join(" · ");
}

/** The four cells of a first-level row: its drawing, its name, what it says and its figure. */
function cells(drawing: string, name: string, says: string, figure: string): string {
  return `<span class="sap">${drawing}</span>${name}<span class="says">${says}</span><span class="when">${escaped(figure)}</span>`;
}

/** The readings of a machine the node can't reach: none of them read. */
const UNREAD: Readings = {
  processor: undefined,
  memory: undefined,
  disk: undefined,
  battery: undefined,
};

/**
 * A machine at hand: its screen, its name, its phrase and the cells it carries. Its three
 * readings are heard in words, as they are drawn.
 */
function handNode(thing: Thing, drawing: Drawing): string {
  const { system, now } = drawing;
  const away = lost(thing.ties);
  const readings = away ? UNREAD : readingsOf(thing);
  const screen = laptop(readings, goldOf(thing), (each) => readingSaid(each, readings[each]));
  const heard = away ? "" : `<span class="sr">${escaped(threeSaid(thing))}</span>`;
  const name = `<span class="name" translate="no">${escaped(thing.name)}</span>`;
  return node(
    {
      id: thing.key,
      level: 1,
      classes: `hand${away ? " lost" : ""}`,
      href: ownAddress(thing),
      home: thing,
      cells: cells(
        `${screen}${heard}`,
        name,
        said(handPhrase(thing, system.machine, now)),
        carried(cellsOn(thing)),
      ),
      inside: (deepest) => machineOpened(thing, { here: system.machine, now, deepest }),
    },
    drawing,
  );
}

/** The ground a row's heap stands on: the cells held, the most that could be, and whose. */
interface Ground {
  readonly held: number;
  readonly most: number;
  /** Who holds them, as the words say: "they", or "those in reach" where some aren't. */
  readonly who: string;
}

/**
 * The ground of a row: the cells its machines that could take one hold, against the most
 * those same machines hold between them. None out of reach takes a cell, so none is counted
 * either side. No ground where any of them declares no most, where none is in reach, or
 * where any of their cells weren't read, since nothing is said of what wasn't read.
 */
function groundOf(machines: readonly Thing[]): Ground | undefined {
  const reached = machines.filter((each) => !lost(each.ties));
  const most = mostAmong(reached);
  if (!most || reached.some((each) => cellsOn(each) === undefined)) {
    return undefined;
  }
  const who = reached.length === machines.length ? "they" : "those in reach";
  return { held: cellsAmong(reached), most, who };
}

/**
 * What every machine of a row shares and how each is named, said once under them, with the
 * cells they hold against the most they could, where they declare it, as their ground draws.
 */
function sharedFacts(machines: readonly Thing[]): string {
  const shared = sharedOf(machines.map((each) => each.name));
  const alike = machines.length > 1 ? eachSaid(machines) : "";
  const ground = groundOf(machines);
  const pairs: Fact[] = [];
  if (ground !== undefined) {
    pairs.push({ label: "cells", value: againstSaid(ground.held, ground.most, ground.who) });
  }
  if (alike !== "") {
    pairs.push({ label: "each", value: alike });
  }
  if (shared !== undefined) {
    const rest = shared.whole ? "and the digits shown" : "then digits, the last six shown";
    pairs.push({ label: "named", value: `${shared.lead} ${rest}` });
  }
  if (pairs.length === 0) {
    return "";
  }
  // The shared part of a name is a name, set in the mono face, and the rest are words.
  const drawn = pairs.map(({ label, value }) =>
    label === "named" && shared !== undefined
      ? `<div><dt>named</dt><dd><span class="code" translate="no">${escaped(shared.lead)}</span>${escaped(value.slice(shared.lead.length))}</dd></div>`
      : `<div><dt>${escaped(label)}</dt><dd>${escaped(value)}</dd></div>`,
  );
  return `<dl class="facts">${drawn.join("")}</dl>`;
}

/** The way to the mycelium map, which holds every machine a row only counts. */
const THE_MAP = { href: "../mycelium/", words: "the mycelium map", key: "m" };

/** A row that stands for many machines: its heap, its name, its phrase and what it opens to. */
interface Group {
  readonly id: string;
  readonly name: string;
  readonly machines: readonly Thing[];
  readonly phrase: Phrase;
  readonly inside: (deepest: boolean) => string;
}

/**
 * One row that stands for many machines, drawn where it holds one. Where every machine in it
 * that could take a cell declares the most it holds, the heap stands on a ground filled as far
 * as the cells those hold of the most they could (`groundOf`), said in words where the pointer
 * rests on it, after the row's phrase, heard there and seen where no pointer can rest, and
 * inside the row once it's open.
 */
function groupNode({ id, name, machines, phrase, inside }: Group, drawing: Drawing): string {
  const held = cellsAmong(machines);
  const ground = id === AWAY ? undefined : groundOf(machines);
  const words =
    ground === undefined ? "" : againstSaid(ground.held, ground.most, ground.who, "cells ");
  const most = words === "" ? "" : `<span class="sr most">${escaped(words)}</span>`;
  return node(
    {
      id,
      level: 1,
      classes: "group",
      cells: cells(
        ground === undefined
          ? heap(squaresOf(machines))
          : heap(squaresOf(machines), ground.held / ground.most, words),
        `<span class="name">${name}</span>`,
        `${said(phrase)}${most}`,
        held === 0 ? "" : cellsSaid(held),
      ),
      inside,
    },
    drawing,
  );
}

/** A quiet line under a row's machines, counting those it doesn't name; nothing for none. */
function counted(words: string): string {
  return words === "" ? "" : `<p class="fact more">${escaped(words)}</p>`;
}

/**
 * The machines at hand folded into one row, opened: a row for each in reach under the heads
 * and for each out of reach that asks, the rest out of reach counted, then what they share and
 * the way to the map, which has every one. Each opens to what any machine holds.
 */
function moreInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const reached = machines.filter((each) => !lost(each.ties));
  const named = namedAway(machines, drawing.listed.held);
  const rest = machines.filter((each) => !named.includes(each));
  const rows = named.map((each) => machineRow(each, drawing));
  const foot = deepest ? `${sharedFacts(machines)}${rest.length === 0 ? "" : ways([THE_MAP])}` : "";
  return `${reached.length === 0 ? "" : HEADS}${rows.join("")}${counted(restSaid(rest, "more"))}${foot}`;
}

/** The cloud's machines at work, opened: a row each under the heads, then what they share. */
function workInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const rows = machines.map((each) => machineRow(each, drawing)).join("");
  return `${HEADS}${rows}${deepest ? sharedFacts(machines) : ""}`;
}

/**
 * The cloud's idle machines, opened: nine named under the heads, and the rest counted, said to
 * hold nothing only where their cells were read.
 */
function idleInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const named = idleNamed(machines, new Set([...drawing.path, ...drawing.listed.held]));
  const rest = machines.filter((each) => !named.includes(each));
  const rows = named.map((each) => machineRow(each, drawing)).join("");
  const foot = deepest ? `${sharedFacts(machines)}${rest.length === 0 ? "" : ways([THE_MAP])}` : "";
  return `${HEADS}${rows}${counted(restSaid(rest, "idle"))}${foot}`;
}

/**
 * The cloud's machines out of reach, opened: only those that still hold cells or carry a look
 * of their own are named, each with when it was last heard; then when all of them were last
 * heard, a bar a day, what the rest hold, the one longest unheard, and the way to the map,
 * which has every one.
 */
function awayInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const { now } = drawing;
  const named = namedAway(machines, drawing.listed.held);
  // One the reader holds here that is back in reach is drawn, and is none of those unheard.
  const gone = machines.filter((each) => lost(each.ties));
  const heardAt = heardOf(gone, now);
  const rest = machines.filter((each) => !named.includes(each));
  const last =
    heardAt.days.length === 0
      ? ""
      : line({
          mark: MARK.heard,
          name: "Last heard",
          drawn: bars(heardAt.days),
          said: {
            quiet: daysSaid(heardAt, now),
            figure: (gone.length - heardAt.never).toLocaleString("en-CA"),
          },
        });
  const pairs: Fact[] = [];
  if (heardAt.oldest !== undefined) {
    pairs.push({
      label: "the oldest",
      value: whenSaid(new Date(heardAt.oldest).toISOString(), now),
    });
  }
  if (heardAt.never > 0) {
    pairs.push({ label: "never heard here", value: heardAt.never.toLocaleString("en-CA") });
  }
  const rows = named.map((each) => machineRow(each, drawing)).join("");
  const nothing = counted(restSaid(rest, "away"));
  const heads = gone.length === machines.length ? "" : HEADS;
  return `${heads}${rows}${last}${nothing}${deepest ? `${facts(pairs)}${ways([THE_MAP])}` : ""}`;
}

/**
 * The machines stopped on purpose: one quiet line naming them and saying what asks among them,
 * opened to each look one of them still carries, by its name, and the way to the map.
 */
function stoppedNode(stopped: readonly Thing[], drawing: Drawing): string {
  const { count, names } = stoppedSaid(stopped);
  const asks = said({ said: "", ...stoppedAsks(stopped) });
  const looks = stopped.map((each) => looksOf(each, nameSaid(each))).join("");
  return node(
    {
      id: STOPPED,
      level: 1,
      classes: "stopped",
      cells: `<span class="sap"></span><span class="says wide">${escaped(count)}: <span translate="no">${escaped(names)}</span>.${asks === "" ? "" : ` ${asks}`}</span>`,
      inside: (deepest) => `${looks}${deepest ? ways([THE_MAP]) : ""}`,
    },
    drawing,
  );
}

/** Where the builders are on the map: the first the node named, which the map lands on. */
function buildersWay(system: System): { href: string; words: string; key: string } | undefined {
  const builders = thingsOf(
    system.parts.find((part) => part.part === "machines"),
    "builder",
  );
  const name = builders.map(mapName).find((each) => each !== undefined);
  return name === undefined
    ? undefined
    : { href: `../mycelium/#builder=${encodeURIComponent(name)}`, words: "the builders", key: "b" };
}

/** The ways out of the parts across the machines, each where its part was told. */
function acrossWays(system: System, rows: readonly Across[]): string {
  const told = (part: string): boolean => rows.some((row) => row.part === part && !row.untold);
  const site = (part: string): string =>
    `../${system.parts.find((each) => each.part === part)?.site ?? ""}`;
  return ways([
    told("mycelium") ? { ...THE_MAP, href: site("mycelium") } : undefined,
    told("network") ? { href: site("network"), words: "the network", key: "n" } : undefined,
    told("code") ? { href: site("code"), words: "your code", key: "c" } : undefined,
    told("builders") ? buildersWay(system) : undefined,
  ]);
}

/** The parts across the machines: a mark each at rest, and opened, a line for each part. */
function acrossNode(drawing: Drawing): string {
  const { system } = drawing;
  const rows = acrossOf(system);
  const lines = rows
    .map((row) =>
      line({
        mark: standing(row.tone),
        name: row.name,
        drawn: "",
        said: { quiet: row.says, figure: row.figure },
      }),
    )
    .join("");
  return node(
    {
      id: ACROSS,
      level: 1,
      classes: "group across",
      cells: cells(
        across(rows.map((row) => row.tone)),
        '<span class="name">Across them</span>',
        said(acrossPhrase(rows)),
        "",
      ),
      inside: (deepest) => `${lines}${deepest ? acrossWays(system, rows) : ""}`,
    },
    drawing,
  );
}

/**
 * What is said of the machines that no row draws: that those the part names haven't been read
 * yet, a record being one push behind its part's, and, where no machine can be drawn at all,
 * that they weren't told or the part's own words for why it holds none, ended once whatever
 * they end on.
 */
function bareOf(system: System, listed: Listed): string {
  const part = system.parts.find((one) => one.part === "machines");
  const drawn = rowsOf(listed).length > 1;
  const untold = part?.machinesUntold ?? 0;
  let words = "";
  if (untold > 0) {
    const named = `${capital(numbered(untold))}${drawn ? " more" : ""} ${untold === 1 ? "machine" : "machines"} named`;
    words = `${named}, ${drawn || untold === 1 ? "not" : "none"} read yet.`;
  } else if (part === undefined) {
    words = "Your machines haven't been told yet; they show once the system daemon reads them.";
  } else if (!drawn && part.says !== "") {
    words = ended(capital(part.says));
  }
  return words === "" ? "" : `<p class="empty">${escaped(words)}</p>`;
}

/** What the reader has made of the page, beside what is open, which a drawing keeps. */
interface Kept {
  /** What the last landing had to say, and the row whose line it stands under. */
  readonly noted?: Noted | undefined;
  /** The machines at hand a reading left where the reader has them. */
  readonly stays?: Stays | undefined;
}

/**
 * The outline: each machine at hand, those folded past them, the cloud's three rows, those
 * stopped and the parts, the machines `kept` names left where the reader has them. What the
 * last landing had to say stands under the line of the row it names, or first of all where
 * that row isn't drawn.
 */
function outline(system: System, path: Path, now: number, { noted, stays }: Kept = {}): string {
  const listed = listedOf(system, stays);
  const drawing: Drawing = { system, listed, path, now, noted };
  // A row says what it says of the machines a reading lists in it. One the reader holds,
  // which the reading would list elsewhere, says how it stands on its own row (keptPhrase).
  const phrase = (
    id: string,
    machines: readonly Thing[],
    of: (own: readonly Thing[]) => Phrase,
  ): Phrase => {
    const own = machines.filter((each) => !listed.strays.has(each.key));
    const where = id === AWAY ? "" : "out of reach ";
    return keptPhrase(of(own), machines.length - own.length, machines, where);
  };
  const groups: readonly Group[] = [
    {
      id: MORE,
      name: "More at hand",
      machines: listed.more,
      phrase: phrase(MORE, listed.more, morePhrase),
      inside: (deepest) => moreInside(listed.more, drawing, deepest),
    },
    {
      id: WORK,
      name: "At work in the cloud",
      machines: listed.work,
      phrase: phrase(WORK, listed.work, workPhrase),
      inside: (deepest) => workInside(listed.work, drawing, deepest),
    },
    {
      id: IDLE,
      name: "Idle in the cloud",
      machines: listed.idle,
      phrase: phrase(IDLE, listed.idle, idlePhrase),
      inside: (deepest) => idleInside(listed.idle, drawing, deepest),
    },
    {
      id: AWAY,
      name: "Out of reach",
      machines: listed.away,
      phrase: phrase(AWAY, listed.away, awayPhrase),
      inside: (deepest) => awayInside(listed.away, drawing, deepest),
    },
  ];
  const rows = [
    ...listed.hand.map((each) => handNode(each, drawing)),
    ...groups.filter((each) => each.machines.length > 0).map((each) => groupNode(each, drawing)),
    listed.stopped.length === 0 ? "" : stoppedNode(listed.stopped, drawing),
    bareOf(system, listed),
    acrossNode(drawing),
  ].join("");
  return underNote(rows, noted);
}

export { outline };

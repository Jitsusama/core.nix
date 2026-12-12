// The machines drawn as one outline: a row for each machine at hand, the cloud as three rows
// (at work, idle, out of reach), those stopped on purpose as one quiet line, and the parts
// across them as the last row. Each opens in place, under itself: a machine at hand to its
// readings, a part of the cloud to a row for each machine in it under one line of heads, and a
// cloud machine inside that to its own readings. A row's children are drawn when it opens, not
// before, so a hundred machines draw as five rows. Which row a machine falls in is outline.ts's,
// what each says machine.ts's, each drawing marks.ts's and an opened machine opened.ts's. The
// cursor is never in the markup: page.ts marks it on the rows drawn, so moving it draws nothing.
// Every word read from a record is escaped before it reaches the page.

import { HERE, ownAddress } from "./address.ts";
import { cellsSaid, type Fact, handPhrase, type Phrase, whenSaid } from "./machine.ts";
import { across, bars, heap, laptop, MARK, meter, standing } from "./marks.ts";
import { capital, mapName, numbered, type System, type Thing, thingsOf } from "./model.ts";
import { cloudOpened, escaped, facts, handOpened, line, quiet, ways } from "./opened.ts";
import {
  ACROSS,
  AWAY,
  cellsOn,
  goldOf,
  heardOf,
  IDLE,
  type InRow,
  idleNamed,
  type Listed,
  listedOf,
  readingsOf,
  rowsOf,
  STOPPED,
  sharedOf,
  squaresOf,
  strandedOf,
  tailOf,
  toneOf,
  WORK,
} from "./outline.ts";
import {
  type Across,
  acrossOf,
  acrossPhrase,
  awayPhrase,
  cellsAmong,
  daysSaid,
  eachSaid,
  idlePhrase,
  stoppedSaid,
  workPhrase,
} from "./rows.ts";
import { lost } from "./ties.ts";

/** What the reader has made of the outline: the rows opened in place, the outermost first. */
type Path = readonly string[];

/** What a drawing reads all the way down. */
interface Drawing {
  readonly system: System;
  readonly listed: Listed;
  readonly path: Path;
  /** The time it's drawn at, which every time said is told against. */
  readonly now: number;
}

/** What a row is, for `node` to draw: its name among the rows, its line and what it opens to. */
interface Row {
  readonly id: string;
  readonly level: 1 | 2;
  readonly classes: string;
  /** Where it's home, when it has an address a link can carry; else it's pressed, not followed. */
  readonly href?: string | undefined;
  /** What names it to the page besides its id, as attributes. */
  readonly naming?: string;
  readonly cells: string;
  /** What it holds once open, told whether it's the row open deepest. */
  readonly inside: (deepest: boolean) => string;
}

/** One row of the outline, and under it what it holds when it's on the open path. */
function node(row: Row, path: Path): string {
  const open = path.includes(row.id);
  const deepest = path.at(-1) === row.id;
  const [pressed, held] = row.level === 1 ? ["line", "in"] : ["kid", "deep"];
  const lineOf =
    row.href === undefined
      ? `<button type="button" class="${pressed}" tabindex="-1">${row.cells}</button>`
      : `<a class="${pressed}" href="${escaped(row.href)}" tabindex="-1">${row.cells}</a>`;
  const group = open ? `<div class="${held}" role="group">${row.inside(deepest)}</div>` : "";
  const marks = `${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  return `<div class="node ${row.classes}${marks}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${row.level}" aria-expanded="${open}" aria-selected="false"${row.naming ?? ""}>${lineOf}${group}</div>`;
}

/** What a row says after its name: the rest, then what asks, in its tone behind its mark. */
function said({ said: rest, asks, tone }: Phrase): string {
  const asking =
    asks === "" ? "" : `<span class="asks ${tone}">${standing(tone)}${escaped(asks)}</span>`;
  return [escaped(rest), asking].filter(Boolean).join(" · ");
}

/** The four cells of a first-level row: its drawing, its name, its phrase and its figure. */
function cells(drawing: string, name: string, phrase: Phrase, figure: string): string {
  return `<span class="sap">${drawing}</span>${name}<span class="says">${said(phrase)}</span><span class="when">${escaped(figure)}</span>`;
}

/**
 * The row's `data-home`, when the sites say this page is the machine's home: its address as
 * the daemon read it from the rows. A machine homed elsewhere, or nowhere, claims none.
 */
function homeHere(thing: Thing): string {
  return thing.address?.startsWith(HERE) === true ? ` data-home="${escaped(thing.address)}"` : "";
}

/** The cells a row carries, as its far edge says them, or nothing where none was read. */
function carried(count: number | undefined): string {
  return count === undefined ? "" : cellsSaid(count);
}

/** A machine at hand: its screen, its name, its phrase and the cells it carries. */
function handNode(thing: Thing, { system, path, now }: Drawing): string {
  const away = lost(thing.ties);
  const drawing = laptop(
    away ? { processor: undefined, memory: undefined, disk: undefined } : readingsOf(thing),
    goldOf(thing),
  );
  const name = `<span class="name" translate="no">${escaped(thing.name)}</span>`;
  return node(
    {
      id: thing.key,
      level: 1,
      classes: `hand${away ? " lost" : ""}`,
      href: ownAddress(thing),
      naming: homeHere(thing),
      cells: cells(drawing, name, handPhrase(thing, system.machine, now), carried(cellsOn(thing))),
      inside: (deepest) => handOpened(thing, { here: system.machine, now, deepest }),
    },
    path,
  );
}

/** What a cloud machine goes by in its row: the end of its name, in the mono face. */
function tail(thing: Thing): string {
  const { said: digits, cut } = tailOf(thing.name);
  return `<span class="what tail${cut ? " cut" : ""}" translate="no">${escaped(digits)}</span>`;
}

/** A share as a screen reader hears it, or that it wasn't read. */
function heard(share: number | undefined, of: string): string {
  return share === undefined ? `${of} not read` : `${of} ${Math.round(share * 100)}%`;
}

/** A cloud machine's three readings in three columns, each on the one scale, and said in words. */
function columns(thing: Thing): string {
  const shares = readingsOf(thing);
  const tones = goldOf(thing);
  const spoken = [
    heard(shares.processor, "processor busy"),
    heard(shares.memory, "memory in use"),
    heard(shares.disk, "disk full"),
  ].join(", ");
  return `<span class="tri">${meter(shares.processor, tones.get("processor"))}${meter(shares.memory, tones.get("memory"))}${meter(shares.disk, tones.get("disk"))}</span><span class="sr">${spoken}</span>`;
}

/** The one line of heads over the three columns. */
const HEADS =
  '<p class="kid heads" aria-hidden="true"><span class="g"></span><span class="what"></span><span class="says"><span class="tri"><i>processor</i><i>memory</i><i>disk</i></span></span><span class="num"></span></p>';

/** A cloud machine in reach, a row inside its part of the cloud: its columns and its cells. */
function cloudNode(thing: Thing, { path, now }: Drawing): string {
  const tone = toneOf(thing.health);
  const asks = tone === "look" || tone === "trouble";
  const held = cellsOn(thing) ?? 0;
  return node(
    {
      id: thing.key,
      level: 2,
      classes: `cloud${asks ? ` ${tone}` : ""}`,
      href: ownAddress(thing),
      naming: homeHere(thing),
      cells: `<span class="g">${asks ? standing(tone) : MARK.machine}</span>${tail(thing)}<span class="says">${columns(thing)}</span><span class="num">${held === 0 ? "" : cellsSaid(held)}</span>`,
      inside: (deepest) => cloudOpened(thing, now, deepest),
    },
    path,
  );
}

/** A cloud machine out of reach that still holds cells: when it was last heard, and the cells. */
function strandedNode(thing: Thing, { path, now }: Drawing): string {
  const { heardAt } = thing.ties;
  const last =
    heardAt === undefined ? "not heard here yet" : `last heard ${whenSaid(heardAt, now)}`;
  return node(
    {
      id: thing.key,
      level: 2,
      classes: "cloud stranded",
      href: ownAddress(thing),
      naming: homeHere(thing),
      cells: `<span class="g">${standing("look")}</span>${tail(thing)}<span class="says">${quiet(last)}</span><span class="num">${carried(cellsOn(thing))}</span>`,
      inside: (deepest) => cloudOpened(thing, now, deepest),
    },
    path,
  );
}

/** What every machine of a row shares and how each is named, said once under them. */
function sharedFacts(machines: readonly Thing[]): string {
  const shared = sharedOf(machines.map((each) => each.name));
  const alike = machines.length > 1 ? eachSaid(machines) : "";
  const pairs: Fact[] = [];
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

/** A part of the cloud as a row: its heap, its name, its phrase and the cells it carries. */
interface Group {
  readonly id: InRow;
  readonly name: string;
  readonly machines: readonly Thing[];
  readonly phrase: Phrase;
  readonly inside: (deepest: boolean) => string;
}

/** One part of the cloud, drawn where it holds a machine. */
function groupNode({ id, name, machines, phrase, inside }: Group, path: Path): string {
  const held = cellsAmong(machines);
  return node(
    {
      id,
      level: 1,
      classes: "group",
      cells: cells(
        heap(squaresOf(machines, id)),
        `<span class="name">${name}</span>`,
        phrase,
        held === 0 ? "" : cellsSaid(held),
      ),
      inside,
    },
    path,
  );
}

/** The cloud's machines at work, opened: a row each under the heads, then what they share. */
function workInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const rows = machines.map((each) => cloudNode(each, drawing)).join("");
  return `${HEADS}${rows}${deepest ? sharedFacts(machines) : ""}`;
}

/** The cloud's idle machines, opened: nine named under the heads, and the rest counted. */
function idleInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const named = idleNamed(machines, new Set(drawing.path));
  const past = machines.length - named.length;
  const more =
    past === 0
      ? ""
      : `<p class="fact more">and ${past.toLocaleString("en-CA")} more, each ready and holding nothing</p>`;
  const rows = named.map((each) => cloudNode(each, drawing)).join("");
  const foot = deepest ? `${sharedFacts(machines)}${past === 0 ? "" : ways([THE_MAP])}` : "";
  return `${HEADS}${rows}${more}${foot}`;
}

/**
 * The cloud's machines out of reach, opened: only those that still hold cells are named, each
 * with when it was last heard; then when all of them were last heard, a bar a day, how many
 * hold nothing, the one longest unheard, and the way to the map, which has every one.
 */
function awayInside(machines: readonly Thing[], drawing: Drawing, deepest: boolean): string {
  const { now } = drawing;
  const stranded = strandedOf(machines);
  const heardAt = heardOf(machines, now);
  const quietOnes = machines.length - stranded.length;
  const last =
    heardAt.days.length === 0
      ? ""
      : line({
          mark: MARK.heard,
          name: "Last heard",
          drawn: bars(heardAt.days),
          said: {
            quiet: daysSaid(heardAt, now),
            figure: (machines.length - heardAt.never).toLocaleString("en-CA"),
          },
        });
  const nothing =
    quietOnes === 0
      ? ""
      : `<p class="fact more">${escaped(`${quietOnes.toLocaleString("en-CA")} of them hold nothing`)}</p>`;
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
  const rows = stranded.map((each) => strandedNode(each, drawing)).join("");
  return `${rows}${last}${nothing}${deepest ? `${facts(pairs)}${ways([THE_MAP])}` : ""}`;
}

/** The machines stopped on purpose: one quiet line naming them, opened to the way to the map. */
function stoppedNode(stopped: readonly Thing[], path: Path): string {
  const { count, names } = stoppedSaid(stopped);
  return node(
    {
      id: STOPPED,
      level: 1,
      classes: "stopped",
      cells: `<span class="sap"></span><span class="says wide">${escaped(count)}: <span translate="no">${escaped(names)}</span>.</span>`,
      inside: (deepest) => (deepest ? ways([THE_MAP]) : ""),
    },
    path,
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
  const told = (part: string): boolean => rows.some((row) => row.part === part);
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
function acrossNode({ system, path }: Drawing): string {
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
        acrossPhrase(rows),
        "",
      ),
      inside: (deepest) => `${lines}${deepest ? acrossWays(system, rows) : ""}`,
    },
    path,
  );
}

/**
 * What is said of the machines that no row draws: that those the part names haven't been read
 * yet, a record being one push behind its part's, and, where no machine can be drawn at all,
 * that they weren't told or the part's own words for why it holds none.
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
  } else if (!drawn) {
    words = `${capital(part.says)}.`;
  }
  return words === "" ? "" : `<p class="empty">${escaped(words)}</p>`;
}

/** The outline: each machine at hand, the cloud's three rows, those stopped and the parts. */
function outline(system: System, path: Path, now: number): string {
  const listed = listedOf(system);
  const drawing: Drawing = { system, listed, path, now };
  const groups: readonly Group[] = [
    {
      id: WORK,
      name: "At work in the cloud",
      machines: listed.work,
      phrase: workPhrase(listed.work),
      inside: (deepest) => workInside(listed.work, drawing, deepest),
    },
    {
      id: IDLE,
      name: "Idle in the cloud",
      machines: listed.idle,
      phrase: idlePhrase(listed.idle),
      inside: (deepest) => idleInside(listed.idle, drawing, deepest),
    },
    {
      id: AWAY,
      name: "Out of reach",
      machines: listed.away,
      phrase: awayPhrase(listed.away),
      inside: (deepest) => awayInside(listed.away, drawing, deepest),
    },
  ];
  return [
    ...listed.hand.map((each) => handNode(each, drawing)),
    ...groups.filter((each) => each.machines.length > 0).map((each) => groupNode(each, path)),
    listed.stopped.length === 0 ? "" : stoppedNode(listed.stopped, path),
    bareOf(system, listed),
    acrossNode(drawing),
  ].join("");
}

export { outline, type Path };

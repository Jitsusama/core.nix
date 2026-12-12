// What every row of the outline is made of, a machine's row inside a row of many, and what a
// machine's row holds once it's opened in place: a line for each of its readings, a meter with
// what is free at the far edge, its cells as dots, where it meets the network and its code;
// then a line for each thing worth a look that no reading's line says, its label and value
// pairs, and on the row open deepest the ways out of it, words wearing a key each. A reading a
// look names is drawn in that look's tone and says its words. A machine opens to the same
// whichever row it stands in, at hand or the cloud's, and differs only as its record does: a
// battery where it has one, the network where it is seen there or is Joel's own, its code
// where that was read. The outline's first level is draw.ts's; what each line says is
// machine.ts's and how it's drawn marks.ts's. Every word read from a record is escaped before
// it reaches the page, by the one `escaped` the drawings keep.

import { HERE, ownAddress } from "./address.ts";
import {
  asksSaid,
  batterySaid,
  cellsLine,
  cellsSaid,
  codeLine,
  type Fact,
  factsOf,
  fillingSaid,
  networkLine,
  processorSaid,
  readingSaid,
  roomSaid,
  type Said,
  threeSaid,
  whenSaid,
} from "./machine.ts";
import { dots, dottedOf, escaped, MARK, meter, standing } from "./marks.ts";
import { isHere, mapName, type System, type Thing } from "./model.ts";
import type { Listed } from "./outline.ts";
import {
  asksOf,
  cellsOn,
  goldOf,
  nearestOf,
  type Reading,
  readingsOf,
  THREE,
  type Tone,
  tailOf,
  toneOf,
  worse,
} from "./readings.ts";
import { lost } from "./ties.ts";

/** What the reader has made of the outline: the rows opened in place, the outermost first. */
type Path = readonly string[];

/** What the last landing from an address had to say, and the row whose line it stands under. */
interface Noted {
  readonly under: string;
  readonly words: string;
}

/** What a drawing reads all the way down. */
interface Drawing {
  readonly system: System;
  readonly listed: Listed;
  readonly path: Path;
  /** The time it's drawn at, which every time said is told against. */
  readonly now: number;
  readonly noted?: Noted | undefined;
}

/** What a row is, for `node` to draw: its name among the rows, its line and what it opens to. */
interface Row {
  readonly id: string;
  readonly level: 1 | 2;
  readonly classes: string;
  /** Where it's home, when it has an address a link can carry; else it's pressed, not followed. */
  readonly href?: string | undefined;
  /** The machine it is the row of, which it says it is the home of where the sites say so. */
  readonly home?: Thing;
  readonly cells: string;
  /** What it holds once open, told whether it's the row open deepest. */
  readonly inside: (deepest: boolean) => string;
}

/**
 * A landing's note as the outline stands it, where the reader's eye is: seen, and unheard
 * there, since the foot's line says it to a screen reader.
 */
function landed(words: string): string {
  return `<p class="empty landed" aria-hidden="true">${escaped(words)}</p>`;
}

/**
 * `rows`, the outline's, with what the last landing had to say first of all where no row
 * drawn is the one it stands under, so a note is never left unseen.
 */
function underNote(rows: string, noted: Noted | undefined): string {
  const note = noted === undefined ? "" : landed(noted.words);
  return note === "" || rows.includes(note) ? rows : `${note}${rows}`;
}

/**
 * One row of the outline, under its line the note of a landing on it, and under that what it
 * holds when it's on the open path.
 */
function node(row: Row, { path, noted }: Pick<Drawing, "path" | "noted">): string {
  const open = path.includes(row.id);
  const deepest = path.at(-1) === row.id;
  const [pressed, inner] = row.level === 1 ? ["line", "in"] : ["kid", "deep"];
  const lineOf =
    row.href === undefined
      ? `<button type="button" class="${pressed}" tabindex="-1">${row.cells}</button>`
      : `<a class="${pressed}" href="${escaped(row.href)}" tabindex="-1">${row.cells}</a>`;
  const note = noted?.under === row.id ? landed(noted.words) : "";
  const group = open ? `<div class="${inner}" role="group">${row.inside(deepest)}</div>` : "";
  const marks = `${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  const home = row.home === undefined ? "" : homeHere(row.home);
  return `<div class="node ${row.classes}${marks}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${row.level}" aria-expanded="${open}" aria-selected="false"${home}>${lineOf}${note}${group}</div>`;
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

/** A way out of a thing: where it goes, the words for it and the key that follows it. */
interface Way {
  readonly href: string;
  readonly words: string;
  readonly key: string;
}

/** The ways out of the row open deepest, each a link wearing its own key; nothing for none. */
function ways(found: readonly (Way | undefined)[]): string {
  const links = found
    .filter((each) => each !== undefined)
    .map(
      ({ href, words, key }) =>
        `<a href="${escaped(href)}" data-way="${key}">${escaped(words)} <kbd>${key}</kbd></a>`,
    );
  return links.length === 0 ? "" : `<p class="ways"><i>open in</i> ${links.join(" ")}</p>`;
}

/** Label and value pairs, a label in the quiet voice and a name in the mono face. */
function facts(pairs: readonly Fact[]): string {
  const drawn = pairs.map(({ label, value, code }) => {
    const said = code
      ? `<span class="code" translate="no">${escaped(value)}</span>`
      : escaped(value);
    return `<div><dt>${escaped(label)}</dt><dd>${said}</dd></div>`;
  });
  return drawn.length === 0 ? "" : `<dl class="facts">${drawn.join("")}</dl>`;
}

/** Words in the quiet voice, beside a drawing; nothing for none. */
function quiet(words: string): string {
  return words === "" ? "" : `<span class="quiet">${escaped(words)}</span>`;
}

/** One line of an opened row: its mark, its name, what is drawn and said, and its figure. */
interface Line {
  readonly mark: string;
  readonly name: string;
  /** What is drawn before the quiet words: a meter, or dots. */
  readonly drawn: string;
  readonly said: Said;
  /** The tone of the look that names it, where one does. */
  readonly tone?: Tone | undefined;
}

/** One line, on the marks' one edge, its figure at the far one. */
function line({ mark, name, drawn, said, tone }: Line): string {
  const asks = tone === "look" || tone === "trouble";
  return `<p class="kid${asks ? ` ${tone}` : ""}"><span class="g">${asks ? standing(tone) : mark}</span><span class="what">${escaped(name)}</span><span class="says">${drawn}${quiet(said.quiet)}</span><span class="num">${escaped(said.figure)}</span></p>`;
}

/**
 * What the look naming `reading` says of it, without the figure and the name its line already
 * holds: "nearly full" of a disk said "nearly full disk, 54 GB free".
 */
function lookWords(thing: Thing, reading: Reading): string {
  const side = asksOf(thing).find((each) => each.reading === reading)?.side ?? "";
  const [words = ""] = side.split(",");
  return words.endsWith(` ${reading}`) ? words.slice(0, -reading.length - 1) : words;
}

/**
 * `said`, with the words of the look naming its reading after its own; a look that opens with
 * the line's own words, as "on battery at 9%" does beside "on battery" and the charge, adds
 * none, so each thing is said once.
 */
function asked(said: Said, thing: Thing, reading: Reading): Said {
  const words = lookWords(thing, reading);
  return words === "" || (said.quiet !== "" && words.startsWith(said.quiet))
    ? said
    : { ...said, quiet: [said.quiet, words].filter(Boolean).join(" · ") };
}

/** A machine's three readings, and its battery where it has one, a line each. */
function readingLines(thing: Thing): string {
  const { figures } = thing.ties;
  const shares = readingsOf(thing);
  const tones = goldOf(thing);
  const nearest = nearestOf(shares);
  const metered = (reading: Reading, name: string, share: number | undefined, said: Said) =>
    line({
      mark: MARK[reading],
      name,
      drawn: meter(share, { tone: tones.get(reading), near: reading === nearest }),
      said: asked(said, thing, reading),
      tone: tones.get(reading),
    });
  const battery = batterySaid(figures);
  return [
    metered("processor", "Processor", shares.processor, processorSaid(figures)),
    metered("memory", "Memory", shares.memory, roomSaid(figures.memory, figures.memoryAvailable)),
    metered("disk", "Disk", shares.disk, roomSaid(figures.disk, figures.diskFree)),
    battery === undefined ? "" : metered("battery", "Battery", shares.battery, battery),
  ].join("");
}

/**
 * The readings `thing` has a line for once it's opened: none where the node doesn't reach it,
 * and its battery only where it has one.
 */
function linesOf(thing: Thing): ReadonlySet<Reading> {
  if (!thing.ties.reached) {
    return new Set();
  }
  const lines: readonly Reading[] = ["processor", "memory", "disk"];
  return new Set(thing.ties.figures.charge === undefined ? lines : [...lines, "battery"]);
}

/**
 * A machine's cells, as dots where they were read, saying how many cells a dot stands for
 * where there are more than a row of dots can hold.
 */
function cellsOf(thing: Thing): string {
  const { cells } = thing.ties;
  const said = cellsLine(thing.ties);
  const each = cells === undefined ? 1 : dottedOf(cells.busy, cells.idle).each;
  return line({
    mark: MARK.cells,
    name: "Cells",
    drawn: cells === undefined ? "" : dots(cells.busy, cells.idle),
    said: each === 1 ? said : { ...said, quiet: `${said.quiet}, a dot for every ${each}` },
  });
}

/**
 * Each look of a machine that no reading's line says, a line of its own saying why it matters:
 * one that names no reading, and every one of a machine out of reach or stopped, which has no
 * reading's line to say it. Said after `whose`, the machine's name, where the row holds several.
 */
function looksOf(thing: Thing, whose = ""): string {
  const lines = linesOf(thing);
  const lead = whose === "" ? "" : `<span translate="no">${escaped(whose)}</span> · `;
  return asksOf(thing)
    .filter((each) => each.reading === undefined || !lines.has(each.reading))
    .map(
      ({ side, matters, tone }) =>
        `<p class="kid worth ${tone}"><span class="g">${standing(tone)}</span><span class="says wide">${lead}${escaped(side)} ${quiet(matters)}</span></p>`,
    )
    .join("");
}

/** Where a machine is on the mycelium map, by the node's own name; none for one it named none. */
function onTheMap(thing: Thing): Way | undefined {
  const name = mapName(thing);
  return name === undefined
    ? undefined
    : {
        href: `../mycelium/#machine=${encodeURIComponent(name)}`,
        words: "the mycelium map",
        key: "m",
      };
}

/** A machine's row in the launcher, where the daemon gives one. */
function inTheLauncher(thing: Thing): Way | undefined {
  const { launcher } = thing.ties;
  return launcher === undefined ? undefined : { href: launcher, words: "the launcher", key: "l" };
}

/** How a machine is opened: where and when it's read, and how its row shows it. */
interface Opening {
  readonly here: string;
  readonly now: number;
  readonly deepest: boolean;
  /** Whether its row shows only the end of its name, so its pairs say it whole. */
  readonly tailed?: boolean;
}

/**
 * Where a machine meets the network, as a line: its signal as a meter where it has one radio.
 * A cloud machine has the line only where the network names a place for it: one it names
 * none for was never at home, and where the network wasn't read nothing says it ever was.
 */
function networkOf(thing: Thing): { readonly drawn: string; readonly device: string | undefined } {
  const said = networkLine(thing.ties);
  const none = (thing.ties.network ?? []).length === 0 && thing.ties.figures.lent === true;
  const signal = said.signal === undefined ? "" : meter(said.signal);
  return {
    drawn: none ? "" : line({ mark: MARK.network, name: "Network", drawn: signal, said }),
    device: said.device,
  };
}

/**
 * A machine, opened, read on the machine `here` names: its readings, its cells, where it meets
 * the network and its code, what else is worth a look, its pairs, and its ways out where it's
 * the row open `deepest`. The same lines whichever row it stands in: its code is said where it
 * was read, and on the machine it is read on, where none read is a read that failed. One out
 * of reach has its cells, what it still carries and its pairs to say.
 */
function machineOpened(thing: Thing, { here, now, deepest, tailed }: Opening): string {
  const itself = isHere(thing, here);
  const pairs = facts(factsOf(thing, now, tailed));
  if (lost(thing.ties)) {
    const out = deepest ? ways([inTheLauncher(thing), onTheMap(thing)]) : "";
    return `${cellsOf(thing)}${looksOf(thing)}${pairs}${out}`;
  }
  const network = networkOf(thing);
  const code = codeLine(thing.ties, thing.name, itself);
  const out = [
    inTheLauncher(thing),
    onTheMap(thing),
    network.device === undefined
      ? undefined
      : {
          href: `../network/#device=${encodeURIComponent(network.device)}`,
          words: "the network",
          key: "n",
        },
    code.read ? { href: "../code/", words: "your code", key: "c" } : undefined,
    itself ? { href: "../disk/", words: "its disk", key: "d" } : undefined,
  ];
  return [
    readingLines(thing),
    cellsOf(thing),
    network.drawn,
    code.read || itself ? line({ mark: MARK.code, name: "Code", drawn: "", said: code }) : "",
    looksOf(thing),
    pairs,
    deepest ? ways(out) : "",
  ].join("");
}

/** What a machine goes by in a row inside a row of many: the end of its name, in the mono face. */
function tail(thing: Thing): string {
  const { said: digits, cut } = tailOf(thing.name);
  return `<span class="what tail${cut ? " cut" : ""}" translate="no">${escaped(digits)}</span>`;
}

/**
 * A machine's three readings in three columns, each on the one scale, the one nearest full the
 * brightest; each says itself in words where the pointer rests on it, and all three are heard.
 * After them, for a machine that is filling and where the line has the room, the words its
 * row would say at rest alone: the room it has left, which the sheet lets go where it would
 * take a second line. One with room to spare says none, so a column of rows isn't a column of
 * the same words.
 */
function columns(thing: Thing): string {
  const shares = readingsOf(thing);
  const tones = goldOf(thing);
  const nearest = nearestOf(shares);
  const meters = THREE.map((each) =>
    meter(shares[each], {
      tone: tones.get(each),
      near: each === nearest,
      said: readingSaid(each, shares[each]),
    }),
  );
  const filling = fillingSaid(thing);
  const short =
    filling === "" ? "" : `<span class="quiet short" aria-hidden="true">${escaped(filling)}</span>`;
  return `<span class="tri">${meters.join("")}</span>${short}<span class="sr">${escaped(threeSaid(thing))}</span>`;
}

/** The one line of heads over the three columns. */
const HEADS =
  '<p class="kid heads" aria-hidden="true"><span class="g"></span><span class="what"></span><span class="says"><span class="tri"><i>processor</i><i>memory</i><i>disk</i></span></span><span class="num"></span></p>';

/**
 * A machine as a row inside a row of many, opening to what any machine does. In reach: its
 * columns and its cells. Out of reach: when it was last heard, what it still carries, in its
 * tone, and the cells left on it.
 */
function machineRow(thing: Thing, drawing: Drawing): string {
  const { system, now } = drawing;
  const away = lost(thing.ties);
  const { heardAt } = thing.ties;
  const cells = cellsOn(thing);
  const left = away && (cells ?? 0) > 0;
  const carries = asksSaid(thing);
  // In reach, a look of any tone marks its row, as its part counts it among those that ask.
  const looked = carries.asks === "" ? "well" : worse("look", carries.tone);
  const tone = away
    ? worse(left ? "look" : "well", carries.tone)
    : worse(toneOf(thing.health), looked);
  const asks = tone === "look" || tone === "trouble";
  const last =
    heardAt === undefined ? "not heard here yet" : `last heard ${whenSaid(heardAt, now)}`;
  const also =
    carries.asks === ""
      ? ""
      : ` · <span class="asks ${carries.tone}">${escaped(carries.asks)}</span>`;
  const says = away ? `${quiet(last)}${also}` : columns(thing);
  const figure = cells === 0 ? "" : carried(cells);
  return node(
    {
      id: thing.key,
      level: 2,
      classes: `cloud${left ? " stranded" : ""}${!away && asks ? ` ${tone}` : ""}`,
      href: ownAddress(thing),
      home: thing,
      cells: `<span class="g">${asks ? standing(tone) : MARK.machine}</span>${tail(thing)}<span class="says">${says}</span><span class="num">${figure}</span>`,
      inside: (deepest) =>
        machineOpened(thing, { here: system.machine, now, deepest, tailed: true }),
    },
    drawing,
  );
}

export type { Drawing, Noted, Path, Way };
export {
  carried,
  escaped,
  facts,
  HEADS,
  line,
  looksOf,
  machineOpened,
  machineRow,
  node,
  quiet,
  underNote,
  ways,
};

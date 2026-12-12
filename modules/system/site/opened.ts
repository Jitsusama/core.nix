// What a machine's row holds once it's opened in place: a line for each of its readings, a
// meter with what is free at the far edge, its cells as dots, where it meets the network and
// its code; then a line for each thing worth a look that names no reading, its label and value
// pairs, and on the row open deepest the ways out of it, words wearing a key each. A reading a
// look names is drawn in that look's tone and says its words. The outline's rows are draw.ts's;
// what each line says is machine.ts's and how it's drawn marks.ts's.

import {
  batterySaid,
  cellsLine,
  codeLine,
  type Fact,
  factsOf,
  networkLine,
  processorSaid,
  roomSaid,
  type Said,
} from "./machine.ts";
import { dots, dottedOf, MARK, meter, standing } from "./marks.ts";
import { isHere, mapName, type Thing } from "./model.ts";
import { asksOf, goldOf, type Reading, readingsOf, type Tone } from "./outline.ts";
import { lost } from "./ties.ts";

/** `words` made safe to put in markup, as text or an attribute's value. */
function escaped(words: string): string {
  return words.replace(
    /[&<>"']/gu,
    (character) => `&#${character.codePointAt(0)?.toString() ?? ""};`,
  );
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

/** `said`, with the words of the look naming its reading after its own. */
function asked(said: Said, thing: Thing, reading: Reading): Said {
  const words = lookWords(thing, reading);
  return words === "" ? said : { ...said, quiet: [said.quiet, words].filter(Boolean).join(" · ") };
}

/** A machine's three readings, and its battery where it has one, a line each. */
function readingLines(thing: Thing): string {
  const { figures } = thing.ties;
  const shares = readingsOf(thing);
  const tones = goldOf(thing);
  const metered = (reading: Reading, name: string, share: number | undefined, said: Said) =>
    line({
      mark: MARK[reading],
      name,
      drawn: meter(share, tones.get(reading)),
      said: asked(said, thing, reading),
      tone: tones.get(reading),
    });
  const battery = batterySaid(figures);
  return [
    metered("processor", "Processor", shares.processor, processorSaid(figures)),
    metered("memory", "Memory", shares.memory, roomSaid(figures.memory, figures.memoryAvailable)),
    metered("disk", "Disk", shares.disk, roomSaid(figures.disk, figures.diskFree)),
    battery === undefined || figures.charge === undefined
      ? ""
      : metered("battery", "Battery", figures.charge / 100, battery),
  ].join("");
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

/** Each look of a machine that names no reading, a line of its own saying why it matters. */
function looksOf(thing: Thing): string {
  return asksOf(thing)
    .filter((each) => each.reading === undefined)
    .map(
      ({ side, matters, tone }) =>
        `<p class="kid worth ${tone}"><span class="g">${standing(tone)}</span><span class="says wide">${escaped(side)} ${quiet(matters)}</span></p>`,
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

/**
 * A machine at hand, opened, read on the machine `here` names: its readings, its cells, where
 * it meets the network and its code, what else is worth a look, its pairs, and its ways out
 * where it's the row open `deepest`. One out of reach has only its cells and its pairs to say.
 */
function handOpened(
  thing: Thing,
  {
    here,
    now,
    deepest,
  }: { readonly here: string; readonly now: number; readonly deepest: boolean },
): string {
  const itself = isHere(thing, here);
  if (lost(thing.ties)) {
    const out = deepest ? ways([inTheLauncher(thing), onTheMap(thing)]) : "";
    return `${cellsOf(thing)}${facts(factsOf(thing, now))}${out}`;
  }
  const network = networkLine(thing.ties);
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
    line({ mark: MARK.network, name: "Network", drawn: "", said: network }),
    line({ mark: MARK.code, name: "Code", drawn: "", said: code }),
    looksOf(thing),
    facts(factsOf(thing, now)),
    deepest ? ways(out) : "",
  ].join("");
}

/**
 * A cloud machine, opened inside its row: the same readings and its cells, what else is worth
 * a look, its whole name among its pairs, and the ways into the launcher and the map. One out
 * of reach has no readings to draw.
 */
function cloudOpened(thing: Thing, now: number, deepest: boolean): string {
  return [
    lost(thing.ties) ? "" : readingLines(thing),
    cellsOf(thing),
    looksOf(thing),
    facts(factsOf(thing, now)),
    deepest ? ways([inTheLauncher(thing), onTheMap(thing)]) : "",
  ].join("");
}

export type { Way };
export { cloudOpened, escaped, facts, handOpened, line, quiet, ways };

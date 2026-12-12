// The words one machine is said in: the phrase after its name in its own row, what asks set
// apart from the rest, each of its readings once it's opened with its figure, and its label
// and value pairs. What is worth a look is said on the row it belongs to, never in a list of
// its own. What the rows that stand for many say is rows.ts's. Nothing here touches the page,
// and nothing is said of what wasn't read but that it wasn't.

import { isHere, type Thing } from "./model.ts";
import {
  asksOf,
  cellsOn,
  dayOf,
  daysBack,
  nearestOf,
  readingsOf,
  THREE,
  type Tone,
  tailOf,
  worse,
} from "./readings.ts";
import { type Figures, lost, type Place, type Ties } from "./ties.ts";

/** A gigabyte and a terabyte, as a node counts bytes. */
const GIGABYTE = 1e9;
const TERABYTE = 1e12;

/** The bars at or over which a radio's signal is said strong, and fair, and the most it has. */
const STRONG_BARS = 4;
const FAIR_BARS = 3;
const BARS_MOST = 5;

/** A full charge, and a whole as a share of a hundred. */
const FULL = 100;

/** How each system a node names is said. */
const SYSTEMS: { readonly [system: string]: string } = {
  linux: "Linux",
  macos: "macOS",
};

/** What a reading its node didn't say is said as. */
const NOT_READ = "not read";

/** What a row says after its name: what asks of Joel, apart, and the rest. */
interface Phrase {
  /** What follows the name in the row's own voice; empty when what asks says it all. */
  readonly said: string;
  /** What is worth a look in it, drawn in its tone; empty when nothing is. */
  readonly asks: string;
  /** How what asks stands: worth a look, or in trouble. */
  readonly tone: Tone;
}

/** One line of an opened row: what goes beside its drawing, and its figure at the far edge. */
interface Said {
  readonly quiet: string;
  readonly figure: string;
}

/** `count` of `one`, its plural `more` past one, as a row says it. */
function many(count: number, one: string, more = `${one}s`): string {
  return `${count.toLocaleString("en-CA")} ${count === 1 ? one : more}`;
}

/** `count` as the phrase of a row counts a few of its machines: one in a word, more in figures. */
function few(count: number): string {
  return count === 1 ? "one" : count.toLocaleString("en-CA");
}

/** The cells a row carries, as its far edge says them. */
function cellsSaid(count: number): string {
  return many(count, "cell");
}

/** A size in bytes, in gigabytes, or terabytes from a thousand of them. */
function size(bytes: number): string {
  if (bytes >= TERABYTE) {
    const terabytes = Math.round((bytes / TERABYTE) * 10) / 10;
    return `${terabytes.toLocaleString("en-CA")} TB`;
  }
  return `${Math.round(bytes / GIGABYTE).toLocaleString("en-CA")} GB`;
}

/** The months as a date says them, short. */
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** The day of `time` as a date says it, with its year when that isn't `now`'s. */
function daySaid(time: number, now: number): string {
  const day = new Date(time);
  const year = day.getFullYear() === new Date(now).getFullYear() ? "" : ` ${day.getFullYear()}`;
  return `${day.getDate()} ${MONTHS[day.getMonth()] ?? ""}${year}`;
}

/**
 * A time as a row says it, seen from `now`, locally: "today, 02:19", "yesterday, 23:05", or
 * "12 Nov, 09:00" on any other day, so an update from days ago never reads as this morning's.
 */
function whenSaid(at: string, now: number): string {
  const time = Date.parse(at);
  if (Number.isNaN(time)) {
    return "an unknown time";
  }
  const when = new Date(time);
  const clock = `${String(when.getHours()).padStart(2, "0")}:${String(when.getMinutes()).padStart(2, "0")}`;
  const today = dayOf(now);
  if (time >= today && time < daysBack(today, -1)) {
    return `today, ${clock}`;
  }
  if (time < today && time >= daysBack(today, 1)) {
    return `yesterday, ${clock}`;
  }
  return `${daySaid(time, now)}, ${clock}`;
}

/** How a node's system is said, its own word for one the page doesn't know. */
function systemSaid(figures: Figures): string | undefined {
  const { os, system } = figures;
  if (os !== undefined || system === undefined) {
    return os;
  }
  return Object.hasOwn(SYSTEMS, system) ? SYSTEMS[system] : system;
}

/** A machine's power, in a few words, or none where its node says nothing of it. */
function powerSaid(figures: Figures): string {
  if (figures.onBattery === true) {
    return "on battery";
  }
  return figures.onBattery === false ? "plugged in" : "";
}

/** A share as a figure says it: a whole number in a hundred. */
function percent(share: number): string {
  return `${Math.round(share * FULL)}%`;
}

/** How each of a machine's three is said in use. */
const IN_USE = { processor: "busy", memory: "in use", disk: "full" } as const;

/** One of a machine's three in words, as "disk 64% full", or that it wasn't read. */
function readingSaid(reading: (typeof THREE)[number], share: number | undefined): string {
  return share === undefined
    ? `${reading} ${NOT_READ}`
    : `${reading} ${percent(share)} ${IN_USE[reading]}`;
}

/** A machine's three in words, as a drawing of them is heard and a row of them says them. */
function threeSaid(thing: Thing): string {
  const readings = readingsOf(thing);
  return THREE.map((each) => readingSaid(each, readings[each])).join(", ");
}

/**
 * The room a machine has left, as its row says it at rest: which of its processor, memory and
 * disk is nearest full, and how near. One on battery says how far it is charged instead, since
 * that is what runs out first. Nothing where its node says none of them.
 */
function shortSaid(thing: Thing): string {
  const { onBattery, charge } = thing.ties.figures;
  if (onBattery === true) {
    return charge === undefined ? "on battery" : `on battery at ${Math.min(FULL, charge)}%`;
  }
  const readings = readingsOf(thing);
  const nearest = nearestOf(readings);
  return nearest === undefined ? "" : readingSaid(nearest, readings[nearest]);
}

/**
 * How full the fullest of a machine's three is before its row inside a row of many says so
 * in words: three quarters, where the disk guard calls a disk filling.
 */
const FILLING = 0.75;

/**
 * The room a machine has left, as its row inside a row of many says it: what its own row
 * would say at rest, but only of one that is filling, its fullest reading three quarters full
 * or more, or on battery. Nothing of one with room to spare, which its meters say.
 */
function fillingSaid(thing: Thing): string {
  const readings = readingsOf(thing);
  const nearest = nearestOf(readings);
  const full = nearest === undefined ? 0 : (readings[nearest] ?? 0);
  return thing.ties.figures.onBattery === true || full >= FILLING ? shortSaid(thing) : "";
}

/** What asks in a machine, as its row says it: the first, and how many more. */
function asksSaid(thing: Thing): Pick<Phrase, "asks" | "tone"> {
  const asks = asksOf(thing);
  const [first] = asks;
  if (first === undefined) {
    return { asks: "", tone: "well" };
  }
  const more = asks.length > 1 ? `, and ${asks.length - 1} more` : "";
  return {
    asks: `${first.side}${more}`,
    tone: asks.reduce<Tone>((tone, each) => worse(tone, each.tone), "well"),
  };
}

/**
 * What the row of a machine at hand says: that it's this machine, then what asks, else the
 * room it has left. What it is, its model and system, is said once, inside it. One out of
 * reach says so and when it was last heard, with the cells still on it and anything else it
 * carries as what asks, since the tab counts both; one not read says so.
 */
function handPhrase(thing: Thing, here: string, now: number): Phrase {
  const { heardAt } = thing.ties;
  if (lost(thing.ties)) {
    const heard =
      heardAt === undefined ? "not heard here yet" : `last heard ${whenSaid(heardAt, now)}`;
    // Cells that weren't read are said of in its opened row, never here as none.
    const cells = cellsOn(thing) ?? 0;
    const carried = asksSaid(thing);
    const left = cells === 0 ? "" : `${cellsSaid(cells)} still on it`;
    return {
      said: `out of reach · ${heard}`,
      asks: [left, carried.asks].filter(Boolean).join(" · "),
      tone: worse(cells === 0 ? "well" : "look", carried.tone),
    };
  }
  const asked = asksSaid(thing);
  const rest = thing.health === "unread" ? NOT_READ : shortSaid(thing);
  return {
    said: [isHere(thing, here) ? "this machine" : "", asked.asks === "" ? rest : ""]
      .filter(Boolean)
      .join(" · "),
    ...asked,
  };
}

/**
 * A machine's processor: how many cores it has, and how many of them are free, or the share
 * that is where its node says no cores.
 */
function processorSaid(figures: Figures): Said {
  const { cores, cpuBusy } = figures;
  const of = cores === undefined ? "" : `of ${many(cores, "core")}`;
  if (cpuBusy === undefined) {
    return { quiet: [of, NOT_READ].filter(Boolean).join(" · "), figure: "" };
  }
  const free =
    cores === undefined
      ? percent(1 - cpuBusy)
      : Math.max(0, cores - Math.round(cpuBusy * cores)).toLocaleString("en-CA");
  return { quiet: of, figure: `${free} free` };
}

/** Something held by the byte: how much there is of it, and how much is free. */
function roomSaid(whole: number | undefined, free: number | undefined): Said {
  return {
    quiet: whole === undefined ? NOT_READ : `of ${size(whole)}`,
    figure: free === undefined ? "" : `${size(free)} free`,
  };
}

/** A machine's battery, or none where its node says it has none. */
function batterySaid(figures: Figures): Said | undefined {
  return figures.charge === undefined
    ? undefined
    : { quiet: powerSaid(figures), figure: `${Math.min(FULL, figures.charge)}%` };
}

/** `said`, with `note` after it when the tie was read from an owner's kept answer. */
function keptSaid(said: Said, note: string | undefined): Said {
  return note === undefined || note === ""
    ? said
    : { ...said, quiet: [said.quiet, note].filter(Boolean).join(" · ") };
}

/** Cells held, against the `most` that could be where that is told: "15 of 20". */
function heldSaid(held: number, most: number | undefined): string {
  const count = held.toLocaleString("en-CA");
  return most === undefined ? count : `${count} of ${most.toLocaleString("en-CA")}`;
}

/**
 * A machine's cells: how many are busy and how many have ended, and all of them as a figure,
 * against the most it declares it holds where it declares one.
 */
function cellsLine(ties: Ties): Said {
  const { cells } = ties;
  if (cells === undefined) {
    return keptSaid(
      { quiet: `${NOT_READ}: the mycelium's health couldn't be had`, figure: "" },
      ties.kept.cells,
    );
  }
  const ended = cells.ended === 0 ? "" : `${cells.ended.toLocaleString("en-CA")} ended`;
  const busy = cells.busy + cells.idle === 0 ? "none busy or idle" : `${cells.busy} busy`;
  return keptSaid(
    {
      quiet: [busy, ended].filter(Boolean).join(", "),
      figure: heldSaid(cells.busy + cells.idle, ties.figures.cellsAtMost),
    },
    ties.kept.cells,
  );
}

/** A radio's signal, said from its bars. */
function signal(bars: number): string {
  if (bars >= STRONG_BARS) {
    return "strong";
  }
  return bars >= FAIR_BARS ? "fair" : "weak";
}

/** Where one place meets the network: its wire or its band, its point and its signal. */
function meets(place: Place): string {
  const point = place.point === undefined ? "an unnamed point" : `the ${place.point} point`;
  if (place.by === "wired") {
    return `wired to ${point}`;
  }
  if (place.by === undefined) {
    return `on ${point}`;
  }
  const strength = place.bars === undefined ? [] : [signal(place.bars)];
  return [`Wi-Fi to ${point}`, place.by, ...strength].join(", ");
}

/** The room one place has, as a figure. */
function roomOf(place: Place): string {
  return place.room === undefined ? "" : `${Math.round(place.room)} Mb/s`;
}

/** Where a machine meets the network, as its line says and draws it. */
interface Met extends Said {
  /** The first place's device, to go to. */
  readonly device: string | undefined;
  /** How strong its one radio's signal is, as a share of the most bars; none on a wire. */
  readonly signal: number | undefined;
}

/**
 * Where a machine meets the network: each place the network names for it, in its order, and
 * the room of the one place as the figure; two places or more each say their own room, since
 * one figure would be said of both, and one signal drawn. Its device is the first place's.
 */
function networkLine(ties: Ties): Met {
  const places = ties.network;
  const none = { device: undefined, signal: undefined };
  if (places === undefined) {
    return {
      ...keptSaid(
        { quiet: `${NOT_READ}: the network's answer couldn't be had`, figure: "" },
        ties.kept.network,
      ),
      ...none,
    };
  }
  const [only] = places;
  if (only === undefined) {
    return { quiet: "not seen on the home network", figure: "", ...none };
  }
  const said =
    places.length === 1
      ? { quiet: meets(only), figure: roomOf(only) }
      : {
          quiet: places
            .map((place) => [meets(place), roomOf(place)].filter(Boolean).join(", "))
            .join("; "),
          figure: "",
        };
  const bars = places.length === 1 && only.by !== "wired" ? only.bars : undefined;
  return {
    ...keptSaid(said, ties.kept.network),
    device: only.device,
    signal: bars === undefined ? undefined : Math.min(1, bars / BARS_MOST),
  };
}

/** `count` of a thing as `many` says it, and no `one` for none. */
function noneOr(count: number, one: string, more = `${one}s`): string {
  return count === 0 ? `no ${one}` : many(count, one, more);
}

/**
 * A machine's code, counted where it was read, and said to be read on the machine itself from
 * another; on the machine it's read on, `here`, no code is a read that failed.
 */
function codeLine(ties: Ties, name: string, here: boolean): Said & { readonly read: boolean } {
  const { code } = ties;
  if (code === undefined) {
    const quiet = here ? `${NOT_READ}: repos couldn't be had` : `read on ${name} itself`;
    return { ...keptSaid({ quiet, figure: "" }, ties.kept.code), read: false };
  }
  const quiet = [
    `${noneOr(code.checkouts, "checkout")} of ${noneOr(code.repositories, "repository", "repositories")}`,
    code.behind === 0 ? "" : `${code.behind} behind`,
    code.changes === 0 ? "" : many(code.changes, "open change"),
  ]
    .filter(Boolean)
    .join(", ");
  return {
    ...keptSaid({ quiet, figure: many(code.trees, "tree") }, ties.kept.code),
    read: true,
  };
}

/**
 * A machine's last update, when its node says one, with why when it didn't all go ahead: beside
 * a refusal, a failure, or a done or unchanged update whose system isn't the one it boots, as
 * the system command says it, so a why beside a step a newer node knows is never said as this
 * one's.
 */
function updatedSaid(figures: Figures, now: number): string | undefined {
  if (figures.updatedAt === undefined) {
    return undefined;
  }
  const at = whenSaid(figures.updatedAt, now);
  const why = figures.updateWhy;
  switch (figures.updateStep) {
    case "done":
      return why === undefined ? at : `${at}, but ${why}`;
    case "unchanged":
      return why === undefined ? `${at}, unchanged` : `${at}, unchanged, but ${why}`;
    // A node too old to say its step, or one whose step couldn't be read, which the daemon
    // leaves out: either way, not known to have gone ahead.
    case undefined:
      return `${at}, its step not said`;
    case "refused":
    case "failed":
      return why === undefined
        ? `${at}, ${figures.updateStep}`
        : `${at}, ${figures.updateStep}: ${why}`;
    default:
      return `${at}, ${figures.updateStep}`;
  }
}

/** A label and its value, as an opened row's pairs hold them; a value in code is a name. */
interface Fact {
  readonly label: string;
  readonly value: string;
  readonly code?: true;
}

/**
 * The pairs of a machine opened: its whole name where its row is `tailed`, showing only the end
 * of it, its model, its system, when it was last heard where the node can't reach it, and its
 * last update.
 */
function factsOf(thing: Thing, now: number, tailed = false): readonly Fact[] {
  const { figures, heardAt } = thing.ties;
  const pairs: readonly (Fact | undefined)[] = [
    tailed && tailOf(thing.name).cut
      ? { label: "whole name", value: thing.name, code: true }
      : undefined,
    figures.model === undefined ? undefined : { label: "model", value: figures.model },
    pair("system", systemSaid(figures)),
    lost(thing.ties)
      ? pair("last heard", heardAt === undefined ? "not here yet" : whenSaid(heardAt, now))
      : undefined,
    pair("updated", updatedSaid(figures, now)),
  ];
  return pairs.filter((each) => each !== undefined);
}

/** A pair, where it has a value to say. */
function pair(label: string, value: string | undefined): Fact | undefined {
  return value === undefined ? undefined : { label, value };
}

export type { Fact, Phrase, Said };
export {
  asksSaid,
  batterySaid,
  cellsLine,
  cellsSaid,
  codeLine,
  daySaid,
  factsOf,
  few,
  fillingSaid,
  handPhrase,
  heldSaid,
  many,
  NOT_READ,
  networkLine,
  processorSaid,
  readingSaid,
  roomSaid,
  shortSaid,
  size,
  threeSaid,
  whenSaid,
};

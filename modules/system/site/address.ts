// The machines' page's own address for a machine, `#machine=<name>`, which the launcher, the
// map and every other site link to: the machine it names, the rows it opens for it and the
// row the cursor lands on, and the address that says what is open, so a reload opens it again.

import { keyOf, mapName, type System, type Thing } from "./model.ts";
import { AWAY, asking, IDLE, type Listed, MORE, STOPPED, STOPPED_NAMED, WORK } from "./outline.ts";
import { cellsOn } from "./readings.ts";
import { lost } from "./ties.ts";

/** The page's address for a machine, its name still encoded. */
const ASKED = /^#machine=(?<name>.+)$/u;

/**
 * What a machine's name may be to be said back: a host's name, as a node gives one. Anything
 * else a link put there is never said in the page's voice.
 */
const SAYABLE = /^[\w.-]{1,63}$/u;

/**
 * How the records that may name a machine stand: some still coming, some still coming past
 * the wait, or all in.
 */
type Records = "coming" | "overdue" | "in";

/** What the page has heard of its machine watch. */
interface Watch {
  readonly told: boolean;
  readonly state: string | undefined;
}

/**
 * What a note adds when the page waited its patience for the records, which may be behind, or
 * whose watch may not be live.
 */
const BEHIND = "the machines may not all be read.";

/**
 * How the records that may name a machine stand in `read`: coming while the machine `watch`
 * hasn't told them or isn't live, while the machines part is untold, or while it names a
 * machine whose record hasn't come (a builder's, on a watch of its own, keeps no machine
 * waiting), as a new machine's can be one push behind its part's; `overdue` once the page has
 * waited long enough for them.
 */
function recordsOf(read: System, watch: Watch, overdue: boolean): Records {
  const machines = read.parts.find((part) => part.part === "machines");
  const coming =
    !watch.told ||
    watch.state !== "live" ||
    read.untold.includes("machines") ||
    (machines?.machinesUntold ?? 0) > 0;
  if (!coming) {
    return "in";
  }
  return overdue ? "overdue" : "coming";
}

/**
 * Where a machine asked for lands: the rows to open for it, the outermost first, the row the
 * cursor goes to, a note when that isn't its own, or a wait while the records that may name it
 * are still coming.
 */
interface Landing {
  readonly path?: readonly string[];
  readonly row?: string;
  readonly note?: string;
  readonly waits?: true;
}

/** The machine `hash` asks for, when it is the page's address for one. */
function askedOf(hash: string): string | undefined {
  const name = ASKED.exec(hash)?.groups?.["name"];
  if (name === undefined) {
    return undefined;
  }
  try {
    return decodeURIComponent(name);
  } catch {
    // A name that can't be decoded names no machine the page could have.
    return undefined;
  }
}

/** `name` as a note says it, or what stands for one a link wrote that isn't a host's. */
function called(name: string, otherwise: string): string {
  return SAYABLE.test(name) ? name : otherwise;
}

/** Where the address of a machine that isn't here lands, as the `records` that may name it are. */
function unknown(name: string, records: Records): Landing {
  if (records === "coming") {
    return { waits: true };
  }
  if (records === "overdue") {
    return {
      note: SAYABLE.test(name)
        ? `No machine read here yet is called ${name}; ${BEHIND}`
        : `No machine read here yet has the name this address gives; ${BEHIND}`,
    };
  }
  return {
    note: SAYABLE.test(name)
      ? `No machine here is called ${name}.`
      : "No machine here has the name this address gives.",
  };
}

/**
 * Where a machine of a row that names only some of its machines lands: on its own row inside
 * `row` where it has one, in reach, asking or `held` by the reader, and otherwise on `row`
 * itself, opened, saying why it is only counted there, and of cells that weren't read only
 * that they weren't.
 */
function inRow(row: string, thing: Thing, name: string, held: boolean): Landing {
  if (!lost(thing.ties) || asking(thing) || held) {
    return { path: [row, thing.key], row: thing.key };
  }
  const holds = cellsOn(thing) === undefined ? ", its cells not read," : " and holds no cells,";
  return {
    path: [row],
    row,
    note: `${called(name, "That machine")} is out of reach${holds} so it is only counted here; the map has it.`,
  };
}

/**
 * Where the cursor lands for `name` among the machines `listed`, in the row that lists it,
 * as the `records` that may name it stand. The name is the node's own, as the map and
 * the launcher link by, so it finds the machine by its key: one shown alike, by the same plain
 * name or unnamed, is never taken for it. Failing that, the name is taken as a key past its
 * kind, as the home of the second given one name names it (`kite#2`, the daemon's keys.rs).
 *
 * A machine at hand opens as its own row, or inside the row folding those past the eight drawn
 * whole; a cloud machine with a row of its own opens inside its part of the cloud, which opens
 * for it. One that is only counted, out of reach and asking nothing, lands on the row that
 * counts it, opened, and one stopped on the line that names those stopped, each saying why.
 */
function landingOf(listed: Listed, name: string, records: Records): Landing {
  const all = [
    ...listed.hand,
    ...listed.more,
    ...listed.work,
    ...listed.idle,
    ...listed.away,
    ...listed.stopped,
  ];
  const keys = [keyOf("machine", name), `machine:${name}`];
  const thing = keys.map((named) => all.find((each) => each.key === named)).find(Boolean);
  if (thing === undefined) {
    return unknown(name, records);
  }
  const { key } = thing;
  const held = listed.held.has(key);
  if (listed.stopped.includes(thing)) {
    const how = listed.stopped.indexOf(thing) < STOPPED_NAMED ? "named" : "counted";
    const who = called(name, "That machine");
    return {
      row: STOPPED,
      note: `${who} is stopped on purpose, so it is only ${how} here; the map has it.`,
    };
  }
  if (listed.work.includes(thing)) {
    return { path: [WORK, key], row: key };
  }
  if (listed.idle.includes(thing)) {
    return { path: [IDLE, key], row: key };
  }
  if (listed.away.includes(thing)) {
    return inRow(AWAY, thing, name, held);
  }
  return listed.more.includes(thing) ? inRow(MORE, thing, name, held) : { path: [key], row: key };
}

/** This page's path from the sites' root, where a machine's home address starts. */
const HERE = "system/";

/**
 * A machine's own address on this page: the one its home gives it, where the sites say this
 * page is its home, and otherwise the node's name for it; none for one the node named none.
 */
function ownAddress(thing: Thing): string | undefined {
  if (thing.address?.startsWith(`${HERE}#`) === true) {
    return thing.address.slice(HERE.length);
  }
  const name = mapName(thing);
  return name === undefined ? undefined : `#machine=${encodeURIComponent(name)}`;
}

/**
 * The address that says what is open along `path`: the machine open deepest, by its own
 * address, so a reload or a link opens it again; bare where no machine is open, or the one
 * open has no address.
 */
function addressed(path: readonly string[], machines: readonly Thing[]): string {
  const open = path
    .toReversed()
    .map((id) => machines.find((each) => each.key === id))
    .find(Boolean);
  return (open === undefined ? undefined : ownAddress(open)) ?? "";
}

export {
  addressed,
  askedOf,
  HERE,
  type Landing,
  landingOf,
  ownAddress,
  type Records,
  recordsOf,
  type Watch,
};

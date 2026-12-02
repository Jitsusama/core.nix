// The system page's own address for a machine, `#machine=<name>`, which
// the launcher and the map link to: the machine it names, and the row the
// cursor lands on for it once the page is drawn.

import { AWAY_MORE_ROW, AWAY_NAMED, MACHINES_DRAWN, MORE_ROW, STOPPED_ROW } from "./draw.ts";
import { keyOf, type System, type Thing } from "./model.ts";

/** A machine as a landing finds it: by its key, which its row is drawn under. */
type Keyed = Pick<Thing, "key">;

/** The page's address for a machine, its name still encoded. */
const ASKED = /^#machine=(?<name>.+)$/u;

/**
 * What a machine's name may be to be said back: a host's name, as a
 * node gives one. Anything else a link put there is never said in the
 * page's voice, beside the commands it copies.
 */
const SAYABLE = /^[\w.-]{1,63}$/u;

/**
 * How the records that may name a machine stand: some still coming, some
 * still coming past the wait, or all in.
 */
type Records = "coming" | "overdue" | "in";

/** What the page has heard of its machine watch. */
interface Watch {
  readonly told: boolean;
  readonly state: string | undefined;
}

/**
 * What a note adds when the page waited its patience for the records, which
 * may be behind, or whose watch may not be live.
 */
const BEHIND = "the machines may not all be read.";

/**
 * How the records that may name a machine stand in `read`: coming while
 * the machine `watch` hasn't told them or isn't live, while the machines
 * part is untold, or while it names a machine whose record hasn't come
 * (a builder's, on a watch of its own, keeps no machine waiting),
 * as a new machine's can be one push behind its part's; `overdue` once
 * the page has waited long enough for them.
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
 * Where a machine asked for lands: the row, a note when it isn't its own,
 * or a wait while the records that may name it are still coming.
 */
interface Landing {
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

/** The machines drawn apart from those in reach: out of reach, each a row, and stopped, one row. */
interface Apart {
  readonly away?: readonly Keyed[];
  readonly stopped?: readonly Keyed[];
}

/**
 * Where an address naming `name`, a machine stopped on purpose, lands: the
 * line naming them, which only counts those past the first it names.
 */
function stoppedLanding(name: string, named: boolean): Landing {
  const how = named ? "named" : "counted";
  return {
    row: STOPPED_ROW,
    note: SAYABLE.test(name)
      ? `${name} is stopped on purpose, so it is only ${how} here; the map has it.`
      : `That machine is stopped on purpose, so it is only ${how} here; the map has it.`,
  };
}

/**
 * Where the cursor lands for `name`, among `machines` in reach in the order
 * they are drawn, or those drawn `apart`, as the `records` that may name
 * it stand. The name is the node's own, as the
 * map and the launcher link by, so it finds the machine by its key: one
 * shown alike, by the same plain name or unnamed, is never taken for it.
 * Failing that, the name is taken as a key past its kind, as the home of
 * the second given one name names it (`kite#2`, the daemon's keys.rs).
 */
function landingOf(
  machines: readonly Keyed[],
  name: string,
  records: Records,
  { away = [], stopped = [] }: Apart = {},
): Landing {
  const keys = [keyOf("machine", name), `machine:${name}`];
  const known = (each: string) =>
    [...away, ...stopped, ...machines].some((thing) => thing.key === each);
  const key = keys.find(known) ?? keyOf("machine", name);
  const halted = stopped.findIndex((thing) => thing.key === key);
  if (halted >= 0) {
    return stoppedLanding(name, halted < AWAY_NAMED);
  }
  const gone = away.findIndex((thing) => thing.key === key);
  if (gone >= AWAY_NAMED) {
    return {
      row: AWAY_MORE_ROW,
      note: `${name} is out of reach, past the first ${AWAY_NAMED} named here; the map has it.`,
    };
  }
  if (gone >= 0) {
    return { row: key };
  }
  const at = machines.findIndex((thing) => thing.key === key);
  if (at < 0 && records === "coming") {
    return { waits: true };
  }
  if (at < 0 && records === "overdue") {
    return {
      note: SAYABLE.test(name)
        ? `No machine read here yet is called ${name}; ${BEHIND}`
        : `No machine read here yet has the name this address gives; ${BEHIND}`,
    };
  }
  if (at < 0) {
    return {
      note: SAYABLE.test(name)
        ? `No machine here is called ${name}.`
        : "No machine here has the name this address gives.",
    };
  }
  if (at >= MACHINES_DRAWN) {
    return {
      row: MORE_ROW,
      note: `${name} isn't among the first ${MACHINES_DRAWN} machines drawn here; the map has it.`,
    };
  }
  return { row: key };
}

export { askedOf, type Landing, landingOf, type Records, recordsOf, type Watch };

// What ties a machine to the other three parts, as its record carries them
// (modules/system/src/parts/ties.rs): the mycelium's cells on it, where it
// meets the network, the code it holds, its own figures and where the
// launcher has it. Read leniently, each tie none that the record doesn't
// say, so a machine from a daemon before ties draws with each tie not
// read, and no way to the launcher. How each is said is machine.ts's; this
// only reads.

import { type Fields, isObject, number, object, text } from "../../local-sites/kit/records.ts";

const EMPTY: Fields = {};

/** The mycelium's cells on a machine. */
interface Cells {
  readonly busy: number;
  readonly idle: number;
  readonly ended: number;
}

/** Where a machine meets the network: one device the network names for it. */
interface Place {
  readonly device: string | undefined;
  /** Its band, or "wired". */
  readonly by: string | undefined;
  readonly point: string | undefined;
  readonly bars: number | undefined;
  readonly room: number | undefined;
}

/** The code a machine holds, counted. */
interface Code {
  readonly repositories: number;
  readonly checkouts: number;
  readonly trees: number;
  readonly behind: number;
  readonly changes: number;
}

/** A machine's own figures, as its node says them. */
interface Figures {
  readonly model: string | undefined;
  readonly system: string | undefined;
  /** Its system's own name and release, as "NixOS 26.11 (Zokor)". */
  readonly os: string | undefined;
  readonly cores: number | undefined;
  readonly disk: number | undefined;
  readonly diskFree: number | undefined;
  readonly cpuBusy: number | undefined;
  readonly memory: number | undefined;
  readonly memoryAvailable: number | undefined;
  readonly charge: number | undefined;
  readonly onBattery: boolean | undefined;
  readonly updatedAt: string | undefined;
  readonly updateStep: string | undefined;
  /** Why its last update didn't go ahead, as its node says, when it says. */
  readonly updateWhy: string | undefined;
  /**
   * Whether it is lent or paid for and none of Joel's own, as its node's entry says by any of
   * three signs (the daemon's ties.rs): the cloud's machines are. None where the daemon says
   * the entry can't tell, as of one out of reach since its node began, and from a daemon too
   * old to tell the word, unless the record says it costs money, the one of the three signs
   * such a daemon does pass. One not told is at hand, and said not told from the cloud's.
   */
  readonly lent: boolean | undefined;
  /** The most cells it declares it holds, or none where it declares none and takes any number. */
  readonly cellsAtMost: number | undefined;
}

/**
 * Of the ties read from an owner's last good answer, when the newest read
 * missed: when that was read and why the newest wasn't (system's kept.rs).
 */
interface Kept {
  readonly cells: string | undefined;
  readonly network: string | undefined;
  readonly code: string | undefined;
}

/** What ties a machine to the other parts; each tie none when it wasn't read. */
interface Ties {
  /**
   * Whether the node reaches it now: one from a daemon that doesn't say is,
   * unless it says the machine was stopped.
   */
  readonly reached: boolean;
  /** Whether the node says it was stopped on purpose, and doesn't reach it. */
  readonly stopped: boolean;
  /** When the node last heard from it, said only of one out of reach. */
  readonly heardAt: string | undefined;
  readonly cells: Cells | undefined;
  readonly network: readonly Place[] | undefined;
  readonly code: Code | undefined;
  readonly figures: Figures;
  /** Its row in the launcher, the one way a page hands a machine over. */
  readonly launcher: string | undefined;
  readonly kept: Kept;
}

/** A count the record says, or none when it says none or a negative. */
function counted(record: Fields, field: string): number | undefined {
  const value = number(record, field);
  return value === undefined || value < 0 ? undefined : value;
}

/** A yes or no the record says, or none. */
function flag(record: Fields, field: string): boolean | undefined {
  const value = record[field];
  return typeof value === "boolean" ? value : undefined;
}

function cellsOf(said: Fields | undefined): Cells | undefined {
  if (said === undefined) {
    return undefined;
  }
  return {
    busy: counted(said, "busy") ?? 0,
    idle: counted(said, "idle") ?? 0,
    ended: counted(said, "ended") ?? 0,
  };
}

function placesOf(said: unknown): readonly Place[] | undefined {
  if (!Array.isArray(said)) {
    return undefined;
  }
  return said.filter(isObject).map((place) => ({
    device: text(place, "device"),
    by: text(place, "by"),
    point: text(place, "point"),
    bars: counted(place, "bars"),
    room: counted(place, "room_mbps"),
  }));
}

function codeOf(said: Fields | undefined): Code | undefined {
  if (said === undefined) {
    return undefined;
  }
  const of = (field: string): number => counted(said, field) ?? 0;
  return {
    repositories: of("repositories"),
    checkouts: of("checkouts"),
    trees: of("trees"),
    behind: of("behind"),
    changes: of("changes"),
  };
}

function figuresOf(said: Fields): Figures {
  return {
    model: text(said, "model"),
    system: text(said, "system"),
    os: text(said, "os"),
    cores: counted(said, "cores"),
    disk: counted(said, "disk"),
    diskFree: counted(said, "disk_free"),
    cpuBusy: counted(said, "cpu_busy"),
    memory: counted(said, "memory"),
    memoryAvailable: counted(said, "memory_available"),
    charge: counted(said, "charge"),
    onBattery: flag(said, "on_battery"),
    updatedAt: text(said, "updated_at"),
    updateStep: text(said, "update_step"),
    // An empty why is none, as the daemon has it, so no sentence ends on a colon.
    updateWhy: text(said, "update_why") || undefined,
    lent: flag(said, "lent") ?? (flag(said, "costs_money") === true ? true : undefined),
    cellsAtMost: counted(said, "cells_at_most"),
  };
}

/**
 * A machine's ties as its record says them, each none that the record doesn't say; `name` is
 * the name its row is drawn with, which its way into the launcher must name.
 */
function tiesOf(value: unknown, name?: string): Ties {
  const said = isObject(value) ? value : EMPTY;
  const acts = object(said, "acts") ?? EMPTY;
  const kept = object(said, "kept") ?? EMPTY;
  // A machine is counted once: a stopped one isn't in reach, and a link up
  // is the last word on one said both.
  const saidStopped = flag(said, "stopped") ?? false;
  const reached = flag(said, "reached") ?? !saidStopped;
  return {
    reached,
    stopped: saidStopped && !reached,
    heardAt: text(said, "heard_at"),
    cells: cellsOf(object(said, "cells")),
    network: placesOf(said["network"]),
    code: codeOf(object(said, "code")),
    figures: figuresOf(object(said, "figures") ?? EMPTY),
    launcher: launcherLink(text(acts, "link"), name),
    kept: {
      cells: text(kept, "cells"),
      network: text(kept, "network"),
      code: text(kept, "code"),
    },
  };
}

/** A name mycelium-link takes for a machine, the only kind the daemon builds a link for. */
const LINKED = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/**
 * `link`, when it is the launcher's link to the row of the machine shown as `name`, as the
 * daemon builds one (its ties.rs), the only form a machine's act may take; none otherwise.
 * The daemon links only a name mycelium-link takes, which is shown as its node says it, so the
 * link is held to the name its row is drawn with and to that shape: no other word of the
 * record, the name its node is said to call it by among them, can point it elsewhere. The
 * scheme answers links that start or wake a session too, and another machine's row is where
 * Return acts on another machine, so a record can't send Joel to either.
 */
function launcherLink(link: string | undefined, name: string | undefined): string | undefined {
  return name !== undefined && LINKED.test(name) && link === `mycelium:machine/${name}?from=system`
    ? link
    : undefined;
}

/** Whether a machine is out of reach and not stopped on purpose. */
function lost(ties: Ties): boolean {
  return !(ties.reached || ties.stopped);
}

export type { Cells, Code, Figures, Place, Ties };
export { lost, tiesOf };

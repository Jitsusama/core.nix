// What a test of the outline gives the page around what it is about: a machine's record as the
// system daemon tells one, at hand or the cloud's, the summary and the parts over them, and the
// scale the page was drawn at, 107 machines. Kept here once, so each test names only what it
// is about, and a change to how a record is told is made in one place. No test of its own.

import assert from "node:assert/strict";
import { Held } from "../../../local-sites/kit/records.ts";
import { type System, systemOf, type Thing, thingsHeld } from "../model.ts";
import { listedOf } from "../outline.ts";

/** What a test says of one machine, past its name: each left out is as a fine machine has it. */
interface Told {
  readonly health?: string;
  readonly side?: readonly string[];
  readonly looks?: readonly object[];
  /** Its busy and idle cells, or null where the mycelium's health wasn't read. */
  readonly cells?: readonly [number, number] | null;
  readonly reached?: boolean;
  readonly stopped?: boolean;
  readonly heardAt?: string;
  readonly figures?: object;
  readonly ties?: object;
  readonly address?: string | null;
}

/** What every cloud machine's name opens with in these tests, a made-up word. */
const CLOUD = "nest-cloud-k4t9wq-1796";

/** A gigabyte, as a node counts bytes. */
const GB = 1e9;

/** A machine's record as a test holds one: its key, and its ties with its figures in them. */
interface Machine {
  readonly key: string;
  readonly ties: { readonly figures: object };
}

/**
 * A machine's record, as the daemon tells one named `name`: one of Joel's own, its node's
 * entry saying it isn't lent, unless the figures `told` gives say otherwise.
 */
function machineTold(name: string, told: Told = {}): Machine {
  const cells = told.cells === undefined ? [0, 0] : told.cells;
  return {
    key: `machine:${name}`,
    kind: "machine",
    part: "machines",
    name,
    health: told.health ?? "good",
    says: "is ready",
    side: told.side ?? [],
    ...(told.looks === undefined ? {} : { looks: told.looks }),
    address: told.address === undefined ? `system/#machine=${name}` : told.address,
    ties: {
      reached: told.reached ?? true,
      stopped: told.stopped ?? false,
      heard_at: told.heardAt ?? null,
      cells: cells === null ? null : { busy: cells[0], idle: cells[1], ended: 0 },
      network: [],
      code: null,
      figures: { lent: false, ...told.figures },
      acts: { link: `mycelium:machine/${name}?from=system`, commands: [] },
      ...told.ties,
    },
  };
}

/** The most cells each cloud machine of these tests declares it holds. */
const CELLS_AT_MOST = 20;

/**
 * A cloud machine's figures: 96 cores, `used` of its processor, memory and disk, and the most
 * cells it declares it holds.
 */
function cloudFigures(used: readonly [number, number, number] = [0, 0.1, 0.1]): object {
  return {
    system: "linux",
    os: "NixOS 26.11",
    cores: 96,
    cpu_busy: used[0],
    cells_at_most: CELLS_AT_MOST,
    memory: 378 * GB,
    memory_available: Math.round(378 * (1 - used[1])) * GB,
    disk: 492 * GB,
    disk_free: Math.round(492 * (1 - used[2])) * GB,
    costs_money: true,
    lent: true,
  };
}

/** A cloud machine's record, named by the shared lead and `digits`. */
function cloudTold(digits: string, told: Told = {}): Machine {
  return machineTold(`${CLOUD}${digits}`, { figures: cloudFigures(), ...told });
}

/** The records `these`, held as the page holds what a watch told it. */
function heldOf(these: readonly object[]): Held {
  const held = new Held();
  held.took({ records: these });
  return held;
}

/** A part's record, as the daemon tells one. */
function partTold(part: string, told: object = {}): object {
  return {
    key: `part:${part}`,
    kind: "part",
    part,
    health: "good",
    says: "",
    side: [],
    holds: null,
    things: [],
    deeper: { command: part, site: `${part}/`, launcher: part },
    ...told,
  };
}

/** What a test says of the system around its machines. */
interface Around {
  /** The machine the page is read on, kestrel where none is named. */
  readonly here?: string;
  /** The other parts' records, the mycelium's, the network's and the code's. */
  readonly parts?: readonly object[];
  /** What the machines' part says of itself, as when it holds none. */
  readonly says?: string;
  readonly builders?: readonly { readonly key: string }[];
}

/** The system the page makes of `machines`, told under a summary and the machines' part. */
function systemTold(machines: readonly { readonly key: string }[], around: Around = {}): System {
  const builders = around.builders ?? [];
  const others = around.parts ?? [];
  const summary = {
    key: "summary",
    kind: "summary",
    machine: around.here ?? "kestrel",
    read_at: "2026-12-12T02:47:00Z",
    health: "watch",
    parts: ["machines", "mycelium", "network", "code"],
  };
  const part = partTold("machines", {
    says: around.says ?? "",
    things: [...machines, ...builders].map((each) => each.key),
    deeper: { command: "mycelium machines", site: "mycelium/", launcher: "Agents" },
  });
  const system = systemOf(
    heldOf([summary]),
    heldOf([part, ...others]),
    thingsHeld(heldOf(machines), heldOf(builders)),
  );
  assert.ok(system, "the summary is told");
  return system;
}

/** The cloud's machines at work at the scale the page was drawn at: digits, cells, and use. */
const AT_WORK: readonly (readonly [string, number, number, number, number])[] = [
  ["417287", 6, 0.1, 0.1, 0.96],
  ["531904", 15, 0.4, 0.2, 0.71],
  ["602118", 12, 0.2, 0.14, 0.62],
  ["588340", 9, 0.1, 0.13, 0.55],
  ["611672", 7, 0.1, 0.11, 0.48],
  ["574026", 7, 0.1, 0.1, 0.8],
  ["620455", 6, 0.1, 0.08, 0.33],
  ["498213", 4, 0.1, 0.08, 0.44],
  ["633901", 3, 0.1, 0.07, 0.29],
  ["641187", 3, 0.1, 0.06, 0.31],
  ["655730", 2, 0.1, 0.06, 0.26],
  ["659264", 2, 0.1, 0.05, 0.23],
  ["668019", 1, 0, 0.05, 0.4],
  ["671552", 1, 0, 0.05, 0.18],
  ["674806", 1, 0, 0.05, 0.08],
];

/** The cells the six out of reach still hold, at that scale, and how many are out of reach. */
const STRANDED = [5, 2, 1, 1, 1, 1];
const AWAY = 59;
const IDLE = 32;

/** The look the daemon gives a machine whose disk is nearly full. */
const NEARLY_FULL = {
  side: "nearly full disk, 20 GB free",
  matters: "Builds and sessions there fail once it fills.",
  health: "bad",
};

/**
 * The scale the page was drawn at: kestrel at hand and 106 in the cloud, 15 at work holding 79
 * cells, one of them with a disk nearly full, 32 idle, and 59 out of reach, each last heard on
 * `heardAt`, six of them still holding 11 cells. One out of reach keeps the figures it last
 * said, as its node keeps its record, the most cells it declares among them.
 */
function fleetTold(heardAt = "2026-12-09T12:00:00Z"): readonly Machine[] {
  const work = AT_WORK.map(([digits, cells, ...used], at) =>
    cloudTold(digits, {
      cells: [Math.max(1, Math.floor(cells / 3)), cells - Math.max(1, Math.floor(cells / 3))],
      figures: cloudFigures(used),
      ...(at === 0 ? { health: "bad", side: [NEARLY_FULL.side], looks: [NEARLY_FULL] } : {}),
    }),
  );
  const idle = Array.from({ length: IDLE }, (_, at) =>
    cloudTold(`7${String(at).padStart(5, "0")}`),
  );
  const away = Array.from({ length: AWAY }, (_, at) =>
    cloudTold(`9${String(at).padStart(5, "0")}`, {
      health: "bad",
      side: ["out of reach"],
      reached: false,
      heardAt,
      cells: [0, STRANDED[at] ?? 0],
    }),
  );
  const kestrel = machineTold("kestrel", {
    cells: [6, 12],
    figures: { costs_money: false, lent: false },
  });
  return [kestrel, ...work, ...idle, ...away];
}

/**
 * `machine` as a daemon that hasn't restarted since the page learned the word would tell it:
 * the same record with no `lent` among its figures, and what it costs still said.
 */
function lentUntold(machine: Machine): Machine {
  const { lent: _, ...figures } = machine.ties.figures as { readonly lent?: boolean };
  return { ...machine, ties: { ...machine.ties, figures } };
}

/**
 * `machine` as its node's entry says one of Joel's own: not lent, and costing nothing. A fleet
 * of them is more than eight at hand, so it draws the fold.
 */
function own(machine: Machine): Machine {
  const figures = { ...machine.ties.figures, lent: false, costs_money: false };
  return { ...machine, ties: { ...machine.ties, figures } };
}

/** The one machine the page makes of a record told as `told`: the cloud's, or one at hand. */
function thingOf(told: Told, cloud = true): Thing {
  const record = cloud ? cloudTold("417287", told) : machineTold("osprey", told);
  const listed = listedOf(systemTold([record]));
  const [thing] = [
    listed.hand,
    listed.more,
    listed.work,
    listed.idle,
    listed.away,
    listed.stopped,
  ].flat();
  assert.ok(thing, "the record made no machine");
  return thing;
}

/**
 * Runs `run` with the clock in the zone `zone`, which Node reads again each time it is set, and
 * puts the zone back after: the one way a test tries days of 23 and 25 hours.
 */
function inZone(zone: string, run: () => void): void {
  const before = process.env["TZ"];
  process.env["TZ"] = zone;
  try {
    run();
  } finally {
    if (before === undefined) {
      delete process.env["TZ"];
    } else {
      process.env["TZ"] = before;
    }
  }
}

/** The pattern `source` says, for a test to hold markup to. */
function pattern(source: string): RegExp {
  return new RegExp(source, "u");
}

/** Each run of the pattern `source` says in `markup`, by its first group. */
function all(markup: string, source: string): string[] {
  return [...markup.matchAll(new RegExp(source, "gu"))].map((each) => each[1] ?? "");
}

const TAG = /<[^>]*>/gu;
const SPACES = /\s+/gu;

/** What `markup` reads as, its tags gone and its spaces run together. */
function read(markup: string): string {
  return markup.replace(TAG, " ").replace(SPACES, " ").trim();
}

export {
  all,
  AT_WORK,
  CELLS_AT_MOST,
  CLOUD,
  cloudFigures,
  cloudTold,
  fleetTold,
  GB,
  inZone,
  lentUntold,
  machineTold,
  NEARLY_FULL,
  own,
  partTold,
  pattern,
  read,
  systemTold,
  type Told,
  thingOf,
};

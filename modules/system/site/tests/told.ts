// What a test of the machines gives the page around what it is about: the
// summary of a system whose one part is its machines, and that part listing
// them, either as the system daemon tells them or as the page has already
// made them. Kept here once, so each test names only its own machines and
// builders, and a change to how a summary or a part is told or made is made
// in one place.

import assert from "node:assert/strict";
import { Held } from "../../../local-sites/kit/records.ts";
import { type System, systemOf, type Thing } from "../model.ts";

/** What a test says of the machines' part and the summary over it. */
export interface Machines {
  /** When the system was read, as the daemon says it. */
  readonly readAt: string;
  /** What the part says it holds, such as "3 machines". */
  readonly holds: string;
  /** The keys of the things the part lists, in its order. */
  readonly things: readonly string[];
  /** The machine the page is read on, kestrel where none is named. */
  readonly here?: string;
}

/** The records `these`, held as the page holds what a watch told it. */
function heldOf(these: readonly object[]): Held {
  const held = new Held();
  held.took({ records: these });
  return held;
}

/** The system the page makes of `records`, told under the summary and part `machines` says. */
export function systemTold(machines: Machines, records: readonly object[]): System {
  const summary = {
    key: "summary",
    kind: "summary",
    machine: machines.here ?? "kestrel",
    read_at: machines.readAt,
    health: "bad",
    parts: ["machines"],
  };
  const part = {
    key: "part:machines",
    kind: "part",
    part: "machines",
    health: "bad",
    says: "",
    side: [],
    holds: machines.holds,
    things: machines.things,
    deeper: { command: "mycelium machines", site: "mycelium/", launcher: "Agents" },
  };
  const system = systemOf(heldOf([summary]), heldOf([part]), heldOf(records));
  assert.ok(system, "the summary is told");
  return system;
}

/** What a test says of a system the page has made, read on `machine` at `readAt`. */
export interface Made {
  readonly machine: string;
  readonly readAt: string;
  /** How the system and its machines stand, as the page has them. */
  readonly health: System["health"];
  readonly things: readonly Thing[];
}

/** The system the page has made of `made`'s machines, every one told and read. */
export function systemMade(made: Made): System {
  const machines = {
    part: "machines",
    health: made.health,
    says: "",
    side: [],
    holds: undefined,
    things: made.things,
    named: made.things.map((thing) => thing.name),
    untold: 0,
    machinesUntold: 0,
    deeper: { command: "mycelium machines", site: "mycelium/", launcher: "Machines" },
  };
  return {
    machine: made.machine,
    readAt: made.readAt,
    health: made.health,
    parts: [machines],
    unread: [],
    untold: [],
  };
}

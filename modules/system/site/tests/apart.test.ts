// How the page keeps apart machines it shows alike: two whose names differ
// only by hidden characters are both shown by the plain name, and two the
// node gave no name are both shown unnamed, yet each is a record, a row and
// a landing of its own, and none but the one the node named as this machine
// is said to be it, since the daemon keys each by the node's own name or,
// for one with none, by its place among those (modules/system/src/keys.rs).

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { landingOf } from "../address.ts";
import { partsOf, reachedOf } from "../draw.ts";
import { looksOf } from "../looks.ts";
import { type System, systemOf } from "../model.ts";

const KEYS = ["machine:kite", "machine:kite%E2%80%8B", "machine:#1", "machine:#2"];

const summary = {
  key: "summary",
  kind: "summary",
  machine: "kestrel",
  read_at: "2026-11-28T12:00:00Z",
  health: "bad",
  parts: ["machines"],
};

const machines = {
  key: "part:machines",
  kind: "part",
  part: "machines",
  health: "bad",
  says: "",
  side: [],
  holds: "4 machines",
  things: KEYS,
  deeper: { command: "mycelium machines", site: "mycelium/", launcher: "Agents" },
};

/** A machine's record, as the daemon tells one, keyed `key` and shown as `name`. */
function machine(key: string, name: string, health: string, side: string[]) {
  return { key, kind: "machine", name, health, side, ties: { reached: true } };
}

const records = [
  machine("machine:kite", "kite", "watch", ["on battery at 12%"]),
  {
    ...machine("machine:kite%E2%80%8B", "kite", "bad", ["on battery at 12%"]),
    called: "kite\u200b",
  },
  machine("machine:#1", "unnamed", "watch", ["nearly full disk, 2 GB free"]),
  machine("machine:#2", "unnamed", "bad", ["nearly full disk, 2 GB free"]),
];

/** The system these records hold, read on the machine `here` names. */
function systemOfThese(here = "kestrel"): System {
  const told = (these: readonly object[]) => {
    const held = new Held();
    held.took({ records: these });
    return held;
  };
  const system = systemOf(told([{ ...summary, machine: here }]), told([machines]), told(records));
  assert.ok(system, "the summary is told");
  return system;
}

/** Every row `markup` holds, in the order it holds them. */
function rowsOf(markup: string): readonly string[] {
  return [...markup.matchAll(/data-row="(?<row>[^"]*)"/gu)].map(
    (each) => each.groups?.["row"] ?? "",
  );
}

it("draws each machine shown alike as a section and a row of its own", () => {
  const drawn = partsOf(systemOfThese(), (at) => `at ${at}`);
  const rows = rowsOf(drawn);
  assert.deepEqual(
    rows.filter((row) => row.startsWith("machine:")),
    // One the node gave no name has no place on the map, so its name is no row (nameless.test.ts).
    KEYS.filter((key) => !key.startsWith("machine:#")),
    "each named machine's name wasn't a row keyed as the daemon keys its record",
  );
  assert.equal(
    new Set(rows).size,
    rows.length,
    `two rows share a key, so the cursor can't tell them apart: ${rows.join(", ")}`,
  );
  const shown = [...drawn.matchAll(/<span translate="no">(?<name>[^<]*)<\/span>/gu)].map(
    (each) => each.groups?.["name"],
  );
  assert.deepEqual(
    shown,
    ["kite", "kite", "unnamed", "unnamed"],
    "a machine stopped being shown by its plain name",
  );
});

it("lists each machine's look shown alike as a row of its own", () => {
  const rows = looksOf(systemOfThese(), 4).looks.map((look) => look.row);
  assert.equal(rows.length, 4, `a machine's look went missing: ${rows.join(", ")}`);
  assert.equal(
    new Set(rows).size,
    rows.length,
    `two looks share a row, so the cursor can't tell them apart: ${rows.join(", ")}`,
  );
});

it("lands an address on the machine the node named so, not one shown alike", () => {
  const reached = reachedOf(systemOfThese());
  assert.deepEqual(
    landingOf(reached, "kite\u200b", "in"),
    { row: "machine:kite%E2%80%8B" },
    "an address naming the node's own name didn't land on that machine",
  );
  assert.deepEqual(
    landingOf(reached, "kite", "in"),
    { row: "machine:kite" },
    "an address naming the plain name didn't land on the machine the node named so",
  );
});

it("says only the machine the node named as this one is this machine", () => {
  // Read on kite, its peer shown kite and the nameless ones shown unnamed are other machines.
  const drawn = partsOf(systemOfThese("kite"), (at) => `at ${at}`);
  const sections = drawn.split('<section class="machine ').slice(1);
  const itself = sections.map((section) => section.includes("This machine"));
  assert.deepEqual(
    itself,
    [true, false, false, false],
    "a machine shown by this one's name was said to be this machine",
  );
  const elsewhere = sections.map((section) => section.includes("Not read from here"));
  assert.deepEqual(
    elsewhere,
    [false, true, true, true],
    "a peer shown by this machine's name had its code said a failed read, not read from here",
  );
  const onUnnamed = partsOf(systemOfThese("unnamed"), (at) => `at ${at}`);
  assert.ok(
    !onUnnamed.includes("This machine"),
    "a machine the node gave no name was said to be this one, named unnamed",
  );
});

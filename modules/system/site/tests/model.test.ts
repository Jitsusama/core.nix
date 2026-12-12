// What the machines' page makes of the system daemon's records, told as the daemon tells them:
// the summary, a part record each, a record per thing, with what it reads of a machine's ties,
// the word that says which machines are the cloud's among them, and when it may first draw.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { allTold, systemOf, thingsHeld } from "../model.ts";
import { tiesOf } from "../ties.ts";

/** The four watches told `these` whole, the machines' and builders' as one, as the page reads. */
function told(these: readonly { readonly key: string; readonly kind: string }[]) {
  const heldOf = (kind: string) => {
    const held = new Held();
    held.took({ records: these.filter((record) => record.kind === kind) });
    return held;
  };
  const machine = thingsHeld(heldOf("machine"), heldOf("builder"));
  return { summary: heldOf("summary"), part: heldOf("part"), machine };
}

const deeper = { command: "mycelium machines", site: "mycelium/", launcher: "Agents" };

const records = [
  {
    key: "summary",
    kind: "summary",
    machine: "kestrel",
    read_at: "2026-11-16T05:41:00Z",
    health: "watch",
    parts: ["machines", "code"],
  },
  {
    key: "part:machines",
    kind: "part",
    part: "machines",
    health: "watch",
    says: "osprey says its code wants a look",
    side: ["osprey says its code wants a look"],
    holds: "2 machines",
    things: ["machine:kestrel", "machine:osprey"],
    deeper,
  },
  {
    key: "part:code",
    kind: "part",
    part: "code",
    health: "good",
    says: "18 repositories",
    side: [],
    holds: "18 repositories",
    deeper,
  },
  { key: "machine:kestrel", kind: "machine", name: "kestrel", health: "good", says: "is fine" },
  {
    key: "machine:osprey",
    kind: "machine",
    name: "osprey",
    health: "watch",
    says: "says its code wants a look",
    address: "system/#machine=osprey",
  },
];

it("nothing is drawn until the summary is told", () => {
  const { summary, part, machine } = told(records.filter((record) => record.kind !== "summary"));
  assert.equal(systemOf(summary, part, machine), undefined);
});

it("the parts come in the summary's order, each with its things", () => {
  const { summary, part, machine } = told(records);
  const system = systemOf(summary, part, machine);
  assert.ok(system);
  assert.deepEqual(
    system.parts.map((each) => each.part),
    ["machines", "code"],
  );
  assert.deepEqual(system.untold, [], "every part told leaves none to come");
  assert.deepEqual(
    system.parts[0]?.things.map((thing) => [thing.name, thing.health, thing.address]),
    [
      ["kestrel", "good", undefined],
      ["osprey", "watch", "system/#machine=osprey"],
    ],
  );
  assert.deepEqual(system.unread, []);
});

it("a part not told yet is said, a thing not told yet left out, and the rest drawn", () => {
  const { summary, part, machine } = told(
    records.filter((record) => record.key !== "machine:osprey" && record.key !== "part:code"),
  );
  const system = systemOf(summary, part, machine);
  assert.ok(system);
  assert.deepEqual(
    system.parts.map((each) => [each.part, each.things.map((thing) => thing.name)]),
    [["machines", ["kestrel"]]],
  );
  assert.deepEqual(system.unread, ["part:code wasn't told"]);
  assert.deepEqual(system.untold, ["code"], "a part not told yet is named as still to come");
});

it("the daemon's not read is read as unread", () => {
  const { summary, part, machine } = told(
    records.map((record) =>
      record.key === "part:code" ? { ...record, health: "not read" } : record,
    ),
  );
  assert.equal(systemOf(summary, part, machine)?.parts[1]?.health, "unread");
});

it("a health the page doesn't know is read as not read", () => {
  const { summary, part, machine } = told(
    records.map((record) => (record.key === "part:code" ? { ...record, health: "odd" } : record)),
  );
  assert.equal(systemOf(summary, part, machine)?.parts[1]?.health, "unread");
});

it("a part's side and what it holds are read apart", () => {
  const { summary, part, machine } = told(records);
  const system = systemOf(summary, part, machine);
  assert.deepEqual(
    system?.parts.map((each) => [each.side, each.holds]),
    [
      [["osprey says its code wants a look"], "2 machines"],
      [[], "18 repositories"],
    ],
  );
});

it("reads the word that says a machine is lent, and none where the daemon tells none", () => {
  const lent = (figures: object) => tiesOf({ figures }).figures.lent;
  assert.equal(lent({ lent: true }), true, "a cloud machine wasn't read as one");
  assert.equal(lent({ lent: false }), false);
  for (const [said, what] of [
    [null, "a word that says neither"],
    ["yes", "a word that is no yes or no"],
    [1, "a word said as a number"],
  ] as const) {
    assert.equal(lent({ lent: said }), undefined, `${what} was read as lent or not`);
  }
  assert.equal(lent({ costs_money: true }), undefined, "its cost was read as whether it is lent");
  assert.equal(lent({}), undefined, "a daemon too old to pass the word says neither");
  assert.equal(tiesOf(undefined).figures.lent, undefined, "a machine with no ties");
  assert.ok(
    !("costsMoney" in tiesOf({ figures: { costs_money: true } }).figures),
    "the page still reads a cost that nothing on it says",
  );
});

it("reads a machine's cores and its system's own name, and its way into the launcher alone", () => {
  const ties = tiesOf({
    figures: { cores: 96, os: "NixOS 26.11 (Zokor)", system: "linux" },
    acts: { link: "mycelium:machine/kestrel?from=system", commands: ["mycelium update kestrel"] },
  });
  assert.deepEqual(
    [ties.figures.cores, ties.figures.os, ties.launcher],
    [96, "NixOS 26.11 (Zokor)", "mycelium:machine/kestrel?from=system"],
  );
  assert.equal(
    tiesOf({ acts: { link: "https://elsewhere.example/" } }).launcher,
    undefined,
    "a record sent the reader somewhere that isn't the launcher",
  );
  // The launcher answers more than a machine's row by its scheme: a link that starts or
  // wakes a session is none the way named "the launcher" may follow.
  for (const other of ["mycelium:cell/kestrel.1/go", "mycelium:sprout?words=x", "mycelium:"]) {
    assert.equal(
      tiesOf({ acts: { link: other } }).launcher,
      undefined,
      `${other} was taken for a machine's row in the launcher`,
    );
  }
  assert.ok(!("commands" in ties), "the commands a record carries are no longer the page's");
});

it("a machine is counted once: in reach unless its record says otherwise, stopped only out of it", () => {
  const stands = (ties: object) => [tiesOf(ties).reached, tiesOf(ties).stopped];
  assert.deepEqual(stands({}), [true, false], "a daemon that says neither left it out of reach");
  assert.deepEqual(tiesOf(undefined).reached, true, "a machine with no ties isn't drawn whole");
  assert.deepEqual(stands({ reached: false }), [false, false], "one lost was taken for stopped");
  assert.deepEqual(stands({ stopped: true }), [false, true], "one stopped is no more in reach");
  assert.deepEqual(
    stands({ reached: true, stopped: true }),
    [true, false],
    "a link up is the last word on one said both, so it is counted once",
  );
});

it("counts no builder among the machines, told or still to come", () => {
  const things = ["machine:kestrel", "machine:wren", "builder:heron", "builder:gull"];
  const heron = { key: "builder:heron", kind: "builder", name: "heron", health: "good" };
  const named = records.map((each) => (each.key === "part:machines" ? { ...each, things } : each));
  const { summary, part, machine } = told([...named, heron]);
  const [machines] = systemOf(summary, part, machine)?.parts ?? [];
  assert.deepEqual(
    [machines?.untold, machines?.machinesUntold],
    [2, 1],
    "a builder named before its record kept an address waiting, as a machine does",
  );
  assert.deepEqual(
    machines?.things.map((each) => [each.kind, each.name]),
    [
      ["machine", "kestrel"],
      ["builder", "heron"],
    ],
  );
});

it("draws once every watch has told its records, or can't", () => {
  const kinds = ["summary", "part", "machine"];
  const live = new Map([
    ["summary", { state: "live" }],
    ["part", { state: "live" }],
    ["machine", { state: "live" }],
  ]);
  assert.equal(allTold(kinds, new Set(), new Map()), false, "nothing told yet");
  assert.equal(allTold(kinds, new Set(["summary", "part"]), live), false, "live is not told");
  assert.equal(allTold(kinds, new Set(kinds), live), true, "every kind told");
  for (const state of ["broken", "stale"]) {
    const stuck = new Map([...live, ["machine", { state }]]);
    assert.equal(allTold(kinds, new Set(["summary", "part"]), stuck), true, `machine ${state}`);
  }
  const connecting = new Map([...live, ["machine", { state: "connecting" }]]);
  assert.equal(allTold(kinds, new Set(["summary", "part"]), connecting), false, "still connecting");
});

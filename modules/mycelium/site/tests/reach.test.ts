// Whether the map reaches every cell: each miss Joel found, named, and a
// map that misses nothing answering with nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { NamedFrom } from "../names.ts";
import { type Model, type Reading, asked, reachOf } from "../reach.ts";

const AT = "2026-11-16T22:00:00Z";

const kestrel = { name: "orchestration.kestrl", shape: "orchestration" };
const leaderless = { name: "orchestration.osprey", shape: "orchestration" };
const tern = { name: "orchestration.ternss", shape: "orchestration" };

/**
 * The map's hubs: kestrel's, led by KESTRL; osprey's, drawn by its
 * address in another case; tern's, under a parent the map doesn't draw;
 * and the sessions on skiff in no network.
 */
const hubs = new Map([
  [
    "orchestration.kestrl",
    { key: "orchestration.kestrl", name: "Kestrel", within: null, lead: { address: "KESTRL" } },
  ],
  [
    "orchestration.osprey",
    { key: "orchestration.osprey", name: "OSPREY", within: null, lead: null },
  ],
  [
    "orchestration.ternss",
    { key: "orchestration.ternss", name: "Tern", within: "orchestration.gone", lead: null },
  ],
  [
    "#machine.skiff",
    { key: "#machine.skiff", name: "Sessions on skiff", within: null, gathered: true },
  ],
  ["#repository.oars", { key: "#repository.oars", name: "oars", within: null, gathered: true }],
  ["#alone", { key: "#alone", name: "Alone", within: null, gathered: true }],
]);

/**
 * A map that drew each of `cells` in the hub of its key, each named by the
 * rung `named` gives it, else by a title of its own, and that holds who
 * started each cell as `startedBy` says, as the page feeds it from a forage.
 */
function drew(
  cells: Record<string, string>,
  named: Record<string, NamedFrom> = {},
  startedBy: Record<string, string> = {},
): Model {
  const byAddress = new Map(
    Object.entries(cells).map(([address, key]) => {
      const hub = hubs.get(key) ?? null;
      const from = named[address] ?? "purpose";
      return [
        address,
        hub?.gathered
          ? { address, hub: null, loose: hub, named: from }
          : { address, hub, named: from },
      ];
    }),
  );
  return { hubs, byAddress, startedBy: new Map(Object.entries(startedBy)) };
}

function reading(cells: Reading["cells"]): Reading {
  return { at: AT, networks: [kestrel, leaderless, tern], cells };
}

it("a map that draws every cell where it belongs misses nothing", () => {
  const now = reading([
    { name: "KESTRL", type: "session", networks: ["orchestration.kestrl"] },
    { name: "TERN01", type: "session", started_by: "KESTRL", networks: [] },
  ]);
  const reach = reachOf(
    now,
    drew({ KESTRL: "orchestration.kestrl", TERN01: "orchestration.kestrl" }),
  );
  assert.deepEqual(reach, {
    at: AT,
    by: "quests",
    cells: 2,
    count: 0,
    failures: [],
    talk: null,
  });
});

it("a cell of an orchestration drawn alone is named, with its lead to tell", () => {
  const now = reading([
    { name: "TERN02", type: "session", networks: ["orchestration.kestrl"] },
    { name: "TERN03", type: "session", networks: ["quest.kestrl.ternss"] },
  ]);
  const reach = reachOf(now, drew({ TERN02: "#machine.skiff", TERN03: "#machine.skiff" }));
  assert.deepEqual(reach.failures, [
    { cell: "TERN02", orchestration: "kestrl", owner: "KESTRL", why: "alone" },
    { cell: "TERN03", orchestration: "kestrl", owner: "KESTRL", why: "alone" },
  ]);
});

// Laid out by who made whom and who talks with whom, a cell that made no
// cell, was made by none still drawn and talked with none stands alone
// because it is, whatever orchestration counts it: the map drew what is
// true and missed nothing.
it("a cell standing alone on a map laid out by its cells is reached", () => {
  const now = reading([{ name: "TERN02", type: "session", networks: ["orchestration.kestrl"] }]);
  assert.deepEqual(reachOf(now, drew({ TERN02: "#alone" })).failures, []);
});

// What a map laid out by its cells can still get wrong is the laying
// out: the hour's measure reads this page, so a weave that hung nothing
// must not read as a map that missed nothing.
it("a cell the node says a drawn cell made, drawn apart from it, is named", () => {
  const now = {
    ...reading([
      { name: "KESTRL", type: "session", networks: [] },
      { name: "TERN01", type: "session", networks: [] },
      { name: "TERN02", type: "session", networks: [] },
      { name: "TERN03", type: "session", networks: [] },
    ]),
    made: [
      { cell: "TERN01", by: "KESTRL" },
      { cell: "TERN02", by: "KESTRL" },
      { cell: "TERN02", by: "TERN01" },
      { cell: "TERN03", by: "ENDED1" },
    ],
  };
  const model = drew({ KESTRL: "#alone", TERN01: "#alone", TERN02: "#alone", TERN03: "#alone" });
  const stood = (address: string, from: string): void => {
    const drawn = model.byAddress.get(address);
    assert.ok(drawn);
    (model.byAddress as Map<string, typeof drawn>).set(address, { ...drawn, stem: { from } });
  };
  stood("TERN02", "KESTRL");
  const byCells = (): Model => ({ ...model, aside: true });
  assert.deepEqual(reachOf(now, byCells()).failures, [
    { cell: "TERN01", orchestration: null, why: "apart from its maker" },
  ]);
  assert.deepEqual(reachOf(now, model).failures, [], "a map laid out otherwise hangs none");
  stood("TERN01", "KESTRL");
  assert.deepEqual(reachOf(now, byCells()).failures, [], "by the first maker said of each");
});

it("a cell standing by the cell said to have asked for it, not its starter, misses nothing", () => {
  const now = {
    ...reading([
      { name: "KESTRL", type: "session", networks: [] },
      { name: "TERN01", type: "session", networks: [] },
      { name: "TERN02", type: "session", networks: [] },
    ]),
    made: [
      { cell: "TERN01", by: "KESTRL" },
      { cell: "TERN01", by: "TERN02", asked: true as const },
    ],
  };
  const model = drew({ KESTRL: "#alone", TERN01: "#alone", TERN02: "#alone" });
  const byCells = (): Model => ({ ...model, aside: true });
  assert.deepEqual(reachOf(now, byCells()).failures, [
    { cell: "TERN01", orchestration: null, why: "apart from its maker" },
  ]);
  const made = model.byAddress.get("TERN01");
  assert.ok(made);
  (model.byAddress as Map<string, typeof made>).set("TERN01", {
    ...made,
    stem: { from: "TERN02" },
  });
  assert.deepEqual(reachOf(now, byCells()).failures, []);
});

it("an asker standing by the cell excuses none the book names a maker for", () => {
  const now = {
    ...reading([
      { name: "KESTRL", type: "session", networks: [] },
      { name: "TERN01", type: "session", networks: [] },
      { name: "TERN02", type: "session", networks: [] },
    ]),
    made: [
      { cell: "TERN01", by: "KESTRL" },
      { cell: "TERN01", by: "TERN02", asked: true as const },
      { cell: "TERN02", by: "TERN01" },
    ],
  };
  const model = drew({ KESTRL: "#alone", TERN01: "#alone", TERN02: "#alone" });
  const asker = model.byAddress.get("TERN02");
  assert.ok(asker);
  (model.byAddress as Map<string, typeof asker>).set("TERN02", {
    ...asker,
    stem: { from: "TERN01" },
  });
  assert.deepEqual(reachOf(now, { ...model, aside: true }).failures, [
    { cell: "TERN01", orchestration: null, why: "apart from its maker" },
  ]);
});

it("two cells each said to have made the other miss nothing where one stands by the other", () => {
  const now = {
    ...reading([
      { name: "KESTRL", type: "session", networks: [] },
      { name: "TERN01", type: "session", networks: [] },
    ]),
    made: [
      { cell: "TERN01", by: "KESTRL" },
      { cell: "KESTRL", by: "TERN01" },
    ],
  };
  const model = drew({ KESTRL: "#alone", TERN01: "#alone" });
  const made = model.byAddress.get("TERN01");
  assert.ok(made);
  (model.byAddress as Map<string, typeof made>).set("TERN01", {
    ...made,
    stem: { from: "KESTRL" },
  });
  assert.deepEqual(reachOf(now, { ...model, aside: true }).failures, []);
});

it("a cell drawn alone though it talks with a cell drawn is named", () => {
  const now = {
    ...reading([
      { name: "KESTRL", type: "session", networks: [] },
      { name: "TERN01", type: "session", networks: [] },
      { name: "TERN02", type: "session", networks: [] },
    ]),
    ties: [
      { ends: ["TERN01", "KESTRL"] as const, strength: 0.1 },
      { ends: ["TERN02", "ENDED1"] as const, strength: 9 },
      { ends: ["TERN02", "KESTRL"] as const, strength: 0 },
      { ends: ["TERN02", "mail@skiff"] as const, strength: 5 },
    ],
  };
  const drawn = drew({
    KESTRL: "orchestration.kestrl",
    TERN01: "#alone",
    TERN02: "#alone",
    "mail@skiff": "#alone",
  });
  // The weave lays out sessions alone, so talk with a receptor joins none.
  const heard = drawn.byAddress.get("mail@skiff");
  assert.ok(heard);
  (drawn.byAddress as Map<string, typeof heard>).set("mail@skiff", { ...heard, kind: "receptor" });
  // Nobody is named to tell: the node said where the cell belongs and
  // the page put it elsewhere, which no cell can mend.
  const reach = reachOf(now, { ...drawn, aside: true });
  assert.deepEqual(reach.failures, [
    { cell: "TERN01", orchestration: null, why: "alone though it talks" },
  ]);
  assert.equal(reach.talk, 4, "the answer says how many ties it judged by");
  const untold = reachOf({ ...now, ties: null }, { ...drawn, aside: true });
  assert.deepEqual([untold.failures, untold.talk], [[], null], "and that it was told of none");
});

// Laid out by its cells the map draws no hub for an orchestration, so
// the lead to tell is read off the cell whose record says it leads it.
it("a lead is read off the reading where the map draws no hub for its orchestration", () => {
  const now = reading([
    { name: "KESTRL", type: "session", networks: [], leads: ["orchestration.kestrl"] },
    { name: "TERN02", type: "session", networks: ["orchestration.kestrl"] },
  ]);
  const alone = hubs.get("#alone");
  assert.ok(alone);
  const model: Model = {
    hubs: new Map([["#alone", alone]]),
    byAddress: new Map([["KESTRL", { address: "KESTRL", hub: null, loose: alone }]]),
    aside: true,
  };
  const byCells = reachOf(now, model);
  assert.deepEqual(byCells.failures, [
    { cell: "TERN02", orchestration: "kestrl", owner: "KESTRL", why: "unreachable" },
  ]);
  assert.equal(byCells.by, "cells", "and the answer says which layout it judged");
  // Laid out by quests the lead is the hub's alone, as the hour's measure
  // has always read it: with none drawn, the cell itself is told.
  assert.deepEqual(reachOf(now, { ...model, aside: false }).failures, [
    { cell: "TERN02", orchestration: "kestrl", owner: "TERN02", why: "unreachable" },
  ]);
});

it("a receptor drawn alone is named, since it sits at the realm's edge", () => {
  const now = reading([{ name: "mail@skiff", type: "receptor", networks: ["outside.mail"] }]);
  assert.deepEqual(reachOf(now, drew({ "mail@skiff": "#machine.skiff" })).failures, [
    { cell: "mail@skiff", orchestration: null, owner: "mail@skiff", why: "alone" },
  ]);
});

it("a session gathered with its repository's cells is grouped by its work", () => {
  const now = reading([{ name: "TERN11", machine: "skiff", type: "session", networks: [] }]);
  assert.deepEqual(reachOf(now, drew({ TERN11: "#repository.oars" })).failures, []);
});

it("a session in no network is named, with its starter or else nobody to tell", () => {
  const now = reading([
    { name: "TERN07", machine: "skiff", type: "session", started_by: "KESTRL", networks: [] },
    { name: "TERN08", machine: "skiff", type: "session", networks: [] },
  ]);
  const reach = reachOf(now, drew({ TERN07: "#machine.skiff", TERN08: "#machine.skiff" }));
  assert.deepEqual(reach.failures, [
    { cell: "TERN07", orchestration: null, owner: "KESTRL", why: "ungrouped" },
    { cell: "TERN08", orchestration: null, why: "ungrouped" },
  ]);
});

it("a session in no network is told of by the starter the page holds, as it feeds it", () => {
  // The record names no starter: only the page's own map of who started
  // whom, read from a forage, does.
  const now = reading([{ name: "TERN12", machine: "skiff", type: "session", networks: [] }]);
  const model = drew({ TERN12: "#machine.skiff" }, {}, { TERN12: "KESTRL" });
  assert.deepEqual(reachOf(now, model).failures, [
    { cell: "TERN12", orchestration: null, owner: "KESTRL", why: "ungrouped" },
  ]);
});

it("a session said to have started itself has no starter to tell", () => {
  const now = reading([
    { name: "TERN13", machine: "skiff", type: "session", started_by: "TERN13", networks: [] },
    { name: "TERN14", machine: "skiff", type: "session", networks: [] },
  ]);
  const model = drew(
    { TERN13: "#machine.skiff", TERN14: "#machine.skiff" },
    {},
    { TERN14: "TERN14" },
  );
  assert.deepEqual(reachOf(now, model).failures, [
    { cell: "TERN13", orchestration: null, why: "ungrouped" },
    { cell: "TERN14", orchestration: null, why: "ungrouped" },
  ]);
});

it("a placeless session of a led orchestration is told to its starter, else its lead", () => {
  const now = reading([
    { name: "KESTRL", type: "session", networks: ["orchestration.kestrl"] },
    { name: "TERN15", type: "session", networks: ["orchestration.kestrl"] },
    { name: "TERN16", type: "session", started_by: "TERN15", networks: ["orchestration.kestrl"] },
  ]);
  const named = { TERN15: "place", TERN16: "place" };
  const model = drew(
    {
      KESTRL: "orchestration.kestrl",
      TERN15: "orchestration.kestrl",
      TERN16: "orchestration.kestrl",
    },
    named,
  );
  assert.deepEqual(reachOf(now, model).failures, [
    { cell: "TERN15", orchestration: "kestrl", owner: "KESTRL", why: "unnamed" },
    { cell: "TERN16", orchestration: "kestrl", owner: "TERN15", why: "unnamed" },
  ]);
});

it("a lead named by its place, with no starter, has nobody to tell but itself, so nobody", () => {
  const now = reading([{ name: "KESTRL", type: "session", networks: ["orchestration.kestrl"] }]);
  const model = drew({ KESTRL: "orchestration.kestrl" }, { KESTRL: "place" });
  assert.deepEqual(reachOf(now, model).failures, [
    { cell: "KESTRL", orchestration: "kestrl", why: "unnamed" },
  ]);
});

it("a session named by nothing but where it runs is named, with nobody to tell", () => {
  const now = reading([{ name: "TERN09", machine: "skiff", type: "session", networks: [] }]);
  const named = { TERN09: "place" };
  assert.deepEqual(reachOf(now, drew({ TERN09: "#machine.skiff" }, named)).failures, [
    { cell: "TERN09", orchestration: null, why: "unnamed" },
  ]);
});

it("a session drawn in its starter's network, named by its plan, misses nothing", () => {
  // TERN10 hears no network, and only the starter the page holds puts it
  // in KESTRL's: the same session the map left with its machine's cells
  // would be ungrouped, with that starter to tell.
  const now = reading([
    { name: "KESTRL", type: "session", networks: ["orchestration.kestrl"] },
    { name: "TERN10", machine: "skiff", type: "session", networks: [] },
  ]);
  const named = { TERN10: "plan" };
  const startedBy = { TERN10: "KESTRL" };
  const homed = drew(
    { KESTRL: "orchestration.kestrl", TERN10: "orchestration.kestrl" },
    named,
    startedBy,
  );
  assert.deepEqual(reachOf(now, homed).failures, []);
  const left = drew({ KESTRL: "orchestration.kestrl", TERN10: "#machine.skiff" }, named, startedBy);
  assert.deepEqual(reachOf(now, left).failures, [
    { cell: "TERN10", orchestration: null, owner: "KESTRL", why: "ungrouped" },
  ]);
});

it("a cell of an orchestration the map fails to place is alone, whoever started it", () => {
  // The map draws a cell with its starter only when it is in no network
  // (view.js), and keeps such a cell out of what grows one network from
  // another; a starter never excuses a cell of an orchestration left with
  // its machine's cells.
  const now = reading([
    { name: "KESTRL", type: "session", networks: ["orchestration.kestrl"] },
    { name: "TERN17", type: "session", started_by: "KESTRL", networks: ["quest.kestrl.tern17"] },
  ]);
  const model = drew(
    { KESTRL: "orchestration.kestrl", TERN17: "#machine.skiff" },
    {},
    { TERN17: "KESTRL" },
  );
  assert.deepEqual(reachOf(now, model).failures, [
    { cell: "TERN17", orchestration: "kestrl", owner: "KESTRL", why: "alone" },
  ]);
});

it("a cell in a network with nothing but its address to go by is named", () => {
  const now = reading([{ name: "OSPREY", type: "session", networks: ["orchestration.osprey"] }]);
  assert.deepEqual(reachOf(now, drew({ OSPREY: "orchestration.osprey" })).failures, [
    { cell: "OSPREY", orchestration: "osprey", owner: "OSPREY", why: "unnamed network" },
  ]);
});

it("a cell under a network whose parent the map doesn't draw is unreachable", () => {
  const now = reading([{ name: "TERN04", type: "session", networks: ["orchestration.ternss"] }]);
  assert.deepEqual(reachOf(now, drew({ TERN04: "orchestration.ternss" })).failures, [
    { cell: "TERN04", orchestration: "ternss", owner: "TERN04", why: "unreachable" },
  ]);
});

it("a cell failing is told of the network the map drew it in", () => {
  const now = reading([
    { name: "OSPRY2", type: "session", networks: ["orchestration.kestrl", "orchestration.osprey"] },
  ]);
  assert.deepEqual(reachOf(now, drew({ OSPRY2: "orchestration.osprey" })).failures, [
    { cell: "OSPRY2", orchestration: "osprey", owner: "OSPRY2", why: "unnamed network" },
  ]);
});

it("a cell two machines both list is judged once", () => {
  const twice = { name: "TERN05", type: "session", networks: ["orchestration.kestrl"] };
  const reach = reachOf(reading([twice, twice]), drew({ TERN05: "#machine.skiff" }));
  assert.equal(reach.cells, 1);
  assert.equal(reach.count, 1);
});

it("a cell two machines list is judged as the map keeps it, by either copy's networks", () => {
  // One copy names the orchestration, the other doesn't, so only a rule
  // judging the cell by both copies' networks finds it for either copy in
  // either order. Which copy stands reach can't see, since the copies
  // differ in nothing else it reads; lineage's tests pin that.
  const later = { name: "TERN05", type: "session", since: "2026-11-19T00:30:00Z" };
  const earlier = { ...later, since: "2026-11-19T00:00:00Z" };
  const heard = ["orchestration.kestrl"];
  const left = ["repo.skiff"];
  for (const [moved, stale] of [
    [
      { ...later, networks: heard },
      { ...earlier, networks: left },
    ],
    [
      { ...later, networks: left },
      { ...earlier, networks: heard },
    ],
  ]) {
    for (const told of [
      [moved, stale],
      [stale, moved],
    ]) {
      const reach = reachOf(reading(told), drew({ TERN05: "#machine.skiff" }));
      assert.deepEqual(reach.failures, [
        { cell: "TERN05", orchestration: "kestrl", owner: "KESTRL", why: "alone" },
      ]);
    }
  }
});

it("a cell with no name, which the map can't draw, is unreachable and said as words", () => {
  const now = reading([
    { name: "", machine: "kestrel", type: "session", networks: ["orchestration.kestrl"] },
    { type: "session", networks: ["repo.skiff"] },
    { name: 42, machine: "osprey", type: "receptor", networks: [] },
    { name: "TERN06", type: "session", networks: ["orchestration.kestrl"] },
  ]);
  const reach = reachOf(now, drew({ TERN06: "orchestration.kestrl" }));
  assert.equal(reach.cells, 4);
  // As the page says it, so as the map's check and the hourly measure read
  // it: every cell named as words, and no owner where nobody can be told.
  assert.deepEqual(JSON.parse(JSON.stringify(reach.failures)), [
    {
      cell: "a cell with no name on kestrel",
      orchestration: "kestrl",
      owner: "KESTRL",
      why: "unreachable",
    },
    { cell: "a cell with no name", orchestration: null, why: "unreachable" },
    { cell: "a cell with no name on osprey", orchestration: null, why: "unreachable" },
  ]);
});

it("a cell the map holds nowhere is unreachable", () => {
  const now = reading([{ name: "SKIFFS", type: "session", networks: ["orchestration.kestrl"] }]);
  const reach = reachOf(now, drew({}));
  assert.equal(reach.count, 1);
  assert.deepEqual(reach.failures[0], {
    cell: "SKIFFS",
    orchestration: "kestrl",
    owner: "KESTRL",
    why: "unreachable",
  });
});

it("only a page opened with reach says it", () => {
  assert.equal(asked("?reach"), true);
  assert.equal(asked("?look=dark&reach="), true);
  assert.equal(asked(""), false);
});

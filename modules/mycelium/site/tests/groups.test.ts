// Where a cell in no network is drawn. Joel, 15 Nov: "things listed as
// 'working alone on x'? it seems like our ability to organize and group is
// falling apart." A cell in no network is drawn in its starter's network
// where its starter is in one, else with its repository's cells, else with
// its machine's, each group named as what it is.

import assert from "node:assert/strict";
import { test as it } from "node:test";
// Read off the module, so a part it lacks fails its own case alone.
const { gatheredOn, gatheringOf, homeOf, wholesOf } = await import("../names.ts");

/** What a group may never say of its cells. */
const ALONE = /alone/iu;

it("gathers a cell in no network with its repository's cells, named by the repository", () => {
  assert.deepEqual(gatheringOf({ repo: "harbour", machine: "kestrel" }, "shut"), {
    key: "#repository.harbour",
    name: "harbour",
    carries: "cells working in the harbour repository, in no network",
  });
  const tree = [{ key: "oars", repo: "github:jitsusama/oars", branch: "jsama/tides" }];
  assert.equal(
    gatheringOf({ trees: tree, machine: "kestrel" }, "lent").key,
    "#repository.github:jitsusama/oars",
    "a cell naming no repository should gather by its tree's, whole",
  );
});

it("keeps two repositories of one name apart, each named by its last part", () => {
  const ours = { key: "o", repo: "github:harbour/oars", branch: null };
  const theirs = { key: "t", repo: "github:shore/oars", branch: null };
  const [harbour, shore] = [ours, theirs].map((tree) => gatheringOf({ trees: [tree] }, "shut"));
  assert.notEqual(harbour?.key, shore?.key, "two repositories named oars share a group");
  assert.deepEqual(
    [harbour?.name, shore?.name],
    ["oars", "oars"],
    "a repository's group is named by its last part",
  );
  assert.notEqual(harbour?.carries, shore?.carries, "the two groups say the same of their cells");
  // A cell naming its repository by its last part alone is gathered with
  // the tree it holds of that name, its whole repository.
  assert.equal(
    gatheringOf({ repo: "oars", trees: [theirs] }, "shut").key,
    shore?.key,
    "a cell naming oars left the shore's oars it holds a tree of",
  );
});

it("gathers a cell with no repository on its machine, named as what the machine is", () => {
  const named = (machine: string | null, form: "basin" | "lent" | "shut" | null) => {
    const { key, name } = gatheringOf({ machine }, form);
    return [key, name];
  };
  assert.deepEqual(named("node 2", "lent"), ["#machine.node 2", "Lanes on node 2"]);
  assert.deepEqual(named("shoal basin", "basin"), ["#machine.shoal basin", "Lanes on shoal basin"]);
  assert.deepEqual(named("osprey", "shut"), ["#machine.osprey", "Sessions on osprey"]);
  assert.deepEqual(named("kestrel", null), ["#machine.kestrel", "Sessions on kestrel"]);
  assert.deepEqual(named(null, null), ["#machine", "Sessions on no machine"]);
});

it("never says a group works alone, and keeps each group's key apart", () => {
  // A repository named as a machine is, and a machine of no name, are the
  // likeliest to share a key with another group, so each is here.
  const cells = [
    { repo: "harbour", machine: "kestrel" },
    { repo: "kestrel", machine: "kestrel" },
    { machine: "kestrel" },
    { machine: "osprey" },
    { machine: null },
  ];
  const groups = cells.map((cell) => gatheringOf(cell, "shut"));
  for (const { name, carries } of groups) {
    assert.doesNotMatch(`${name} ${carries}`, ALONE);
  }
  assert.equal(
    new Set(groups.map((group) => group.key)).size,
    cells.length,
    "two groups share a key",
  );
});

it("keeps a group's key from one reading to the next, as what it reads of the cell changes", () => {
  // A machine lent out, or taken back, is drawn as another kind, and its
  // group named again; its cells stay in the one group, under one key.
  const forms = ["lent", "basin", "shut", null, undefined] as const;
  const keys = forms.map((form) => gatheringOf({ machine: "kestrel" }, form).key);
  assert.deepEqual(new Set(keys), new Set(["#machine.kestrel"]), "a machine's group moved");
  // A cell's trees come in the node's order, which a new tree can change;
  // while it names its repository, that is the group it keeps.
  const tides = { key: "t", repo: "github:jitsusama/oars", branch: "jsama/tides" };
  const keel = { key: "k", repo: "local:keel", branch: null };
  for (const trees of [
    [tides, keel],
    [keel, tides],
  ]) {
    assert.equal(
      gatheringOf({ repo: "github:jitsusama/oars", trees }, "shut").key,
      "#repository.github:jitsusama/oars",
      "a cell's group moved with the order of its trees",
    );
  }
  // A cell naming its repository by its last part alone, with trees of two
  // whole repositories of that name, keeps one group in either order.
  const ours = { key: "o", repo: "github:harbour/oars", branch: null };
  const theirs = { key: "s", repo: "github:shore/oars", branch: null };
  // Neither is more its own than the other, so it keeps the word it said.
  for (const trees of [
    [ours, theirs],
    [theirs, ours],
  ]) {
    assert.equal(
      gatheringOf({ repo: "oars", trees }, "shut").key,
      "#repository.oars",
      "a bare-named cell's group moved with the order of its trees",
    );
  }
});

it("draws a cell in no network in the network of the cell that started it", () => {
  const networks = new Map([["SKIFF1", "orchestration.skiff1"]]);
  const networkOf = (address: string) => networks.get(address) ?? null;
  const startedBy = new Map([
    ["LANE01", "SKIFF1"],
    ["LANE02", "LANE01"],
    ["LANE03", "GONE01"],
    ["LOOP01", "LOOP02"],
    ["LOOP02", "LOOP01"],
    ["SELF01", "SELF01"],
  ]);
  const homes = ["LANE01", "LANE02", "LANE03", "LOOP01", "SELF01", "NOBODY"].map((cell) =>
    homeOf(cell, startedBy, networkOf),
  );
  assert.deepEqual(homes, ["orchestration.skiff1", "orchestration.skiff1", null, null, null, null]);
});

it("counts a group's cells on one machine as its own, in its glance and rows", () => {
  // A repository's group gathers cells from every machine they run on, and
  // a machine's drawer says how many of its own are in no network: the
  // rows under it count the same cells, or the two disagree.
  const oars = {
    key: "#repository.oars",
    gathered: true,
    cells: [{ machine: "kestrel" }, { machine: "osprey" }, { machine: "kestrel" }],
  };
  const far = { key: "#repository.keel", gathered: true, cells: [{ machine: "osprey" }] };
  const fed = { key: "orchestration.kestrl", cells: [{ machine: "kestrel" }] };
  const here = gatheredOn([oars, far, fed], "kestrel");
  assert.deepEqual(
    here.map((h) => [h.key, h.cells.length]),
    [["#repository.oars", 2]],
    "a machine's drawer counts another's cells, or a network's, as its own in no network",
  );
  assert.equal(here[0]?.gathered, true, "a group keeps what else it is when counted on a machine");
});

it("gathers a cell naming its repository by its last part with the one whole of that name", () => {
  const ours = { key: "o", repo: "github:harbour/oars", branch: null };
  const theirs = { key: "t", repo: "github:shore/oars", branch: null };
  const bare = { repo: "oars", machine: "kestrel" };
  const held = gatheringOf({ trees: [ours] }, "shut");
  assert.equal(
    gatheringOf(bare, "shut", wholesOf([{ trees: [ours] }, bare])).key,
    held.key,
    "one repository was drawn as two groups, by its whole name and by its last part",
  );
  assert.equal(
    gatheringOf(bare, "shut", wholesOf([{ trees: [ours] }, { trees: [theirs] }])).key,
    "#repository.oars",
    "a last part two repositories share joined one of them",
  );
});

it("gathers a bare-named cell with a whole repository a cell names by its own word alone", () => {
  const whole = { repo: "github:harbour/oars", machine: "osprey" };
  const bare = { repo: "oars", machine: "kestrel" };
  assert.equal(
    gatheringOf(bare, "shut", wholesOf([whole, bare])).key,
    gatheringOf(whole, "shut").key,
    "a cell holding no tree, its own word whole, left a bare-named one in a group apart",
  );
});

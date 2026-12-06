// Sowing afresh: a reading that says more of what places a cell, late, sows
// the map's seeds as a load that heard it all at once would, and no other
// reading moves a seated cell.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { type Hub, type Realm, type Seeded, type Sown, sowSaid } from "../layout.ts";
import { saidOf, type Talk, type Woven, weaveAfter } from "../weave.ts";

/** A cell on `hub`, come at `since`. */
const cellOn = (id: string, hub: string, since = ""): Seeded => ({ id, since, hub: { key: hub } });

/** A cell in no family, loose on `hub`, come at `since`. */
const looseOn = (id: string, hub: string, since = ""): Seeded => ({
  id,
  since,
  loose: { key: hub },
});

/** A realm of the hubs given and their cells, laid out by its cells. */
const realmOf = (hubs: readonly Hub[]): Realm => {
  const cells = hubs.flatMap((h) => h.cells);
  return {
    hubs: new Map(hubs.map((h) => [h.key, h])),
    cells,
    byId: new Map(cells.map((s) => [s.id, s])),
    machines: [],
    builders: [],
    aside: true,
  };
};

/** A map laid out by its cells: a ground of the cells given, and the cells alone. */
const groundsOf = (ground: readonly Seeded[], alone: readonly Seeded[]): Realm =>
  realmOf([
    { key: "cell.SKIFF1", name: "cell.SKIFF1", children: [], cells: ground },
    { key: "#alone", name: "#alone", children: [], cells: alone, gathered: true },
  ]);

/** A tie between two cells, as strong as `strength`. */
const tie = (one: string, other: string, strength: number): Talk => ({
  ends: [one, other],
  strength,
});

/** Seeds sown with nothing yet, and with nothing said. */
const unsown = (): Sown => ({ seeds: new Map(), said: 0, stood: new Map() });

it("seats a cell a late word moved where it would have sat had all been said at once", () => {
  // Who talks with whom (1) and who split from whom (2) are each heard a
  // reading late on some loads: either moves cells to the ground of the
  // cell they stand by, where they are older than the cell seated first.
  for (const [before, after] of [
    [0, 1],
    [1, 3],
  ]) {
    const tern = cellOn("tern", "cell.SKIFF1", "2026-11-16T09:20");
    const late = groundsOf(
      [tern],
      [
        looseOn("heron2", "#alone", "2026-11-15"),
        looseOn("heron1", "#alone", "2026-11-16T08:00"),
        looseOn("gull", "#alone", "2026-11-17"),
      ],
    );
    const whole = groundsOf(
      [
        cellOn("heron2", "cell.SKIFF1", "2026-11-15"),
        cellOn("heron1", "cell.SKIFF1", "2026-11-16T08:00"),
        tern,
      ],
      [looseOn("gull", "#alone", "2026-11-17")],
    );
    const heardLate = unsown();
    heardLate.said = before;
    assert.equal(sowSaid(heardLate, late, before), false, "nothing more is said yet");
    assert.equal(sowSaid(heardLate, whole, after), true, `said ${before} then ${after}`);
    const heardAtOnce = unsown();
    sowSaid(heardAtOnce, whole, after);
    assert.deepEqual(
      Object.fromEntries(heardLate.seeds),
      { "cell.SKIFF1": ["heron2", "heron1", "tern"], "#alone": ["gull"] },
      `said ${before} then ${after}: by age, with no seat left empty`,
    );
    assert.deepEqual(heardLate.seeds, heardAtOnce.seeds, "as a load that heard it all at once");
  }
});

it("moves no cell when a late word moves none, whatever seats stand empty", () => {
  const alone = (ids: readonly string[]): Seeded[] => ids.map((id) => looseOn(id, "#alone", id));
  const sown = unsown();
  sowSaid(sown, groundsOf([cellOn("tern", "cell.SKIFF1")], alone(["a", "b", "c"])), 1);
  // A cell ends, and one comes, on the very reading the forages answer.
  const ended = groundsOf([cellOn("tern", "cell.SKIFF1")], alone(["a", "c", "d"]));
  assert.equal(sowSaid(sown, ended, 3), false, "the forages answer and say no split");
  assert.deepEqual(sown.seeds.get("#alone"), ["a", "d", "c"], "so every cell stays");
  assert.equal(sown.said, 3, "and what was said is kept, so it is asked once");
});

// A head holds no seat, so the seats alone can't say it moved: `x` heads a
// ground of its own until its forage says it split from `y`.
it("sows afresh when a late word seats a cell that headed a ground of its own", () => {
  const headed = (head: string, cells: readonly Seeded[]): Hub => {
    const key = `cell.${head}`;
    return { key, name: key, children: [], head, cells: [cellOn(head, key, "0"), ...cells] };
  };
  const [a, b] = [cellOn("a", "cell.y", "2"), cellOn("b", "cell.y", "3")];
  const late = realmOf([headed("y", [a, b]), headed("x", [])]);
  const whole = realmOf([headed("y", [cellOn("x", "cell.y", "1"), a, b])]);
  const heardLate = unsown();
  sowSaid(heardLate, late, 1);
  assert.equal(sowSaid(heardLate, whole, 3), true, "the split seats a cell that held no seat");
  const heardAtOnce = unsown();
  sowSaid(heardAtOnce, whole, 3);
  assert.deepEqual(heardLate.seeds.get("cell.y"), ["x", "a", "b"], "by age, not after the last");
  assert.deepEqual(heardLate.seeds, heardAtOnce.seeds, "as a load that heard it all at once");
});

// Here the hub's key stays and only who heads it changes, so the key alone
// can't say the cell moved, and the seat it held would be left empty.
it("sows afresh when a late word makes a seated cell the head of the hub it sat in", () => {
  const cells = [cellOn("x", "g", "1"), cellOn("a", "g", "2")];
  const seated: Hub = { key: "g", name: "g", children: [], cells };
  const headed: Hub = { ...seated, head: "x" };
  const heardLate = unsown();
  sowSaid(heardLate, realmOf([seated]), 1);
  assert.deepEqual(heardLate.seeds.get("g"), ["x", "a"], "seated by age while none heads it");
  assert.equal(sowSaid(heardLate, realmOf([headed]), 3), true, "the cell left its seat to head");
  const heardAtOnce = unsown();
  sowSaid(heardAtOnce, realmOf([headed]), 3);
  assert.deepEqual(heardLate.seeds.get("g"), ["a"], "and its seat is not left empty");
  assert.deepEqual(heardLate.seeds, heardAtOnce.seeds, "as a load that heard it all at once");
});

it("sows afresh only on the reading that says more, and only a map laid out by its cells", () => {
  const first = groundsOf([cellOn("tern", "cell.SKIFF1", "2")], [looseOn("heron", "#alone", "1")]);
  const moved = groundsOf(
    [cellOn("heron", "cell.SKIFF1", "1"), cellOn("tern", "cell.SKIFF1", "2")],
    [],
  );
  const sown = unsown();
  sowSaid(sown, first, 3);
  assert.equal(sowSaid(sown, moved, 3), false, "a cell moved by a tie of this hour");
  assert.deepEqual(
    sown.seeds.get("cell.SKIFF1"),
    ["tern", "heron"],
    "takes the seat after the last",
  );

  const byQuests = { ...first, aside: false };
  const other = unsown();
  sowSaid(other, byQuests, 0);
  assert.equal(sowSaid(other, { ...moved, aside: false }, 1), false, "laid out by quests");
  assert.deepEqual(other.seeds.get("cell.SKIFF1"), ["tern", "heron"]);
});

it("a reading says more once its ties are heard, and once its forages are", () => {
  assert.equal(saidOf({}), 0);
  assert.equal(saidOf({ ties: null, foraged: null }), 0);
  assert.equal(saidOf({ ties: [] }), 1);
  assert.equal(saidOf({ foraged: [] }), 2);
  assert.equal(saidOf({ ties: [], foraged: ["TERN01"] }), 3);
});

it("the forest is woven from no memory on the reading that says more, and kept after", () => {
  const cells = ["OSPREY", "TERN01", "GULL01"];
  const first = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", 3),
  ];
  // A line more to GULL01 moves the middle, where nothing is remembered.
  const moved = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", 5),
  ];
  const woven: Woven = { before: { stems: new Map(), roots: [] }, said: 0 };
  assert.deepEqual(weaveAfter(woven, cells, {}).roots, [], "no ties heard, none hang");
  assert.deepEqual(weaveAfter(woven, cells, { ties: first }).roots, ["OSPREY"]);
  assert.deepEqual(
    weaveAfter(woven, cells, { ties: moved }).roots,
    ["OSPREY"],
    "kept while it holds",
  );
  // The forages answer: a load that heard them with the ties remembers
  // nothing here, so neither does this one.
  const all = { foraged: [] };
  assert.deepEqual(
    weaveAfter(woven, cells, { ...all, ties: moved }).roots,
    ["GULL01"],
    "said more",
  );
  assert.deepEqual(
    weaveAfter(woven, cells, { ...all, ties: first }).roots,
    ["GULL01"],
    "kept again",
  );
});

// Who made each cell, as far as the node knows it: its book's starter, read
// off the cell's record or its forage (the node's `forage` kind), the cell
// its record says asked for it, and the cell its forage says it split from.
// These prove which of them the map keeps as a making, that a cell two
// machines list is one cell, and that a node saying none names nobody.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { isLaterCopy, oneCopyEach } from "../lineage.ts";
import { nowOf } from "../model.ts";

const AT = Date.parse("2026-11-19T01:00:00Z");

/** A forage as the node serves it, for `cell`, its lineage as given. */
function forage(
  cell: string,
  lineage: Record<string, unknown>,
  more: Record<string, unknown> = {},
) {
  return {
    key: `forage:${cell}`,
    kind: "forage",
    heard: AT,
    cell,
    quest: `QEST-20261119-${cell}`,
    lineage,
    ...more,
  };
}

/** A cell's record as the node serves it, on `machine`, its fields as given. */
function record(name: string, machine: string, more: Record<string, unknown> = {}) {
  return { key: `cell:${name}`, kind: "cell", heard: AT, name, type: "session", machine, ...more };
}

/** The watches the map waits on, the cells told `cells`, and the forages told `these`. */
function told(these: readonly object[] | undefined, cells: readonly object[] = []) {
  const heard = { cell: new Held(), machine: new Held() };
  heard.cell.took({ records: cells });
  if (these === undefined) {
    return heard;
  }
  const forages = new Held();
  forages.took({ records: these });
  return { ...heard, forage: forages };
}

it("a copy stands over another only when started strictly later, a start as no words none", () => {
  const early = { since: "2026-11-19T00:00:00Z" };
  const late = { since: "2026-11-19T00:30:00Z" };
  assert.equal(isLaterCopy(late, early), true);
  assert.equal(isLaterCopy(early, late), false);
  assert.equal(isLaterCopy(early, { ...early }), false, "a tie should keep the copy held");
  assert.equal(isLaterCopy(early, {}), true);
  assert.equal(isLaterCopy({}, early), false);
  assert.equal(isLaterCopy({ since: 1e15 }, early), false, "a start as a number reads as none");
});

it("each cell is kept once, as its copy that stands, where its name was first told", () => {
  const stale = { name: "HERON1", machine: "osprey", since: "2026-11-19T00:00:00Z" };
  const moved = { name: "HERON1", machine: "kestrel", since: "2026-11-19T00:30:00Z" };
  const alone = { name: "SKIFF1" };
  assert.deepEqual(oneCopyEach([stale, alone, moved, { machine: "kestrel" }]), [moved, alone]);
  const [tied] = oneCopyEach([stale, { ...stale, machine: "kestrel" }]);
  assert.equal(tied?.machine, "osprey", "of two copies started alike, the first told stands");
});

// The map lays its cells out by who made whom (weave.ts), so a maker has
// to be one: the cell the node's book says asked for the start. A starter
// read from a presence is the orchestrator a cell's quest hangs under,
// which is where the quest sits and made nothing.
it("a cell's maker is the starter its node's book names, never one read from its presence", () => {
  const cells = [
    record("TERN01", "kestrel", { started_by: "OSPREY", started_by_from: "book" }),
    record("GULL01", "kestrel", { started_by: "OSPREY", started_by_from: "presence" }),
    record("SKIFF1", "skiff", { started_by: "OSPREY" }),
    record("OSPREY", "kestrel", { started_by: "OSPREY", started_by_from: "book" }),
  ];
  const now = nowOf(told(undefined, cells), AT);
  assert.deepEqual(now.made, [{ cell: "TERN01", by: "OSPREY" }]);
});

// Joel, 5 December 2026: the map shows which cells create which. The
// node's book named a starter for 5 of 467 cells on 8 December, and no
// room's cell among them, while a cell's record also says who asked for
// it (`made_by`), which the map never read: a session a hub asked for hung
// by talk alone.
it("a cell's record names the cell that asked for it, said after its starter as that cell's word", () => {
  const cells = [
    record("TERN01", "kestrel", { made_by: { cell: "OSPREY" } }),
    record("GULL01", "kestrel", {
      made_by: { cell: "OSPREY" },
      started_by: "SKIFF1",
      started_by_from: "book",
    }),
    record("KITE01", "kestrel", { started_by: "SKIFF1", started_by_from: "book" }),
    record("OSPREY", "osprey"),
    record("SKIFF1", "skiff"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).made, [
    { cell: "GULL01", by: "SKIFF1" },
    { cell: "KITE01", by: "SKIFF1" },
    { cell: "TERN01", by: "OSPREY", asked: true },
    { cell: "GULL01", by: "OSPREY", asked: true },
  ]);
});

it("a cell its starter also asked for is said once, as the book's", () => {
  const cells = [
    record("TERN01", "kestrel", {
      made_by: { cell: "OSPREY" },
      started_by: "OSPREY",
      started_by_from: "book",
    }),
    record("OSPREY", "osprey"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).made, [{ cell: "TERN01", by: "OSPREY" }]);
});

it("of two copies of a cell, who asked is read off the copy started latest", () => {
  const stale = record("HERON1", "osprey", {
    key: "cell:HERON1@osprey",
    since: "2026-11-19T00:00:00Z",
    made_by: { cell: "OSPREY" },
  });
  const moved = record("HERON1", "kestrel", { since: "2026-11-19T00:30:00Z", made_by: "person" });
  const asker = record("OSPREY", "osprey");
  assert.deepEqual(nowOf(told(undefined, [stale, moved, asker]), AT).made, []);
  assert.deepEqual(
    nowOf(told(undefined, [moved, stale, asker]), AT).made,
    [],
    "the copy told last should not win over the one started latest",
  );
});

it("who asked is read without regard to case, and named as that cell is drawn", () => {
  const cells = [
    record("TERN01", "kestrel", { made_by: { cell: "OSPREY" } }),
    record("osprey", "osprey"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).made, [
    { cell: "TERN01", by: "osprey", asked: true },
  ]);
});

it("a cell of exactly the asker's name is the asker, whatever else differs only by case", () => {
  const cells = [
    record("osprey", "skiff"),
    record("OSPREY", "osprey"),
    record("TERN01", "kestrel", { made_by: { cell: "OSPREY" } }),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).made, [
    { cell: "TERN01", by: "OSPREY", asked: true },
  ]);
});

it("a cell asked for by a person, by itself, by none drawn or in no shape hangs as its book says", () => {
  const book = { started_by: "SKIFF1", started_by_from: "book" };
  const cells = [
    record("TERN01", "kestrel", { made_by: "person", ...book }),
    record("GULL01", "kestrel", { made_by: { cell: "gull01" }, ...book }),
    record("KITE01", "kestrel", { made_by: { cell: "FARAWAY" }, ...book }),
    record("HERON1", "kestrel", { made_by: "SKIFF1" }),
    record("HERON2", "kestrel", { made_by: { cell: 7 } }),
    record("HERON3", "kestrel", { made_by: "person" }),
    record("SKIFF1", "skiff"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).made, [
    { cell: "TERN01", by: "SKIFF1" },
    { cell: "GULL01", by: "SKIFF1" },
    { cell: "KITE01", by: "SKIFF1" },
  ]);
});

it("a split from the cell that asked for it is said once, as the asking", () => {
  const forages = [
    forage("TERN01", { split_from: "OSPREY" }),
    forage("GULL01", { split_from: "SKIFF1" }),
  ];
  const cells = [
    record("TERN01", "kestrel", { made_by: { cell: "OSPREY" } }),
    record("GULL01", "kestrel", { made_by: { cell: "OSPREY" } }),
    record("OSPREY", "osprey"),
    record("SKIFF1", "skiff"),
  ];
  assert.deepEqual(nowOf(told(forages, cells), AT).made, [
    { cell: "TERN01", by: "OSPREY", asked: true },
    { cell: "GULL01", by: "OSPREY", asked: true },
    { cell: "GULL01", by: "SKIFF1", split: true },
  ]);
});

it("a forage's lineage names a maker where the record is silent, by its book alone", () => {
  const forages = [
    forage("TERN01", { started_by: "OSPREY", started_by_from: "book" }),
    forage("GULL01", { started_by: "OSPREY", started_by_from: "presence" }),
    forage("KITE01", { started_by: "HERON1", started_by_from: "book" }),
  ];
  const cells = [
    record("TERN01", "kestrel"),
    record("GULL01", "kestrel"),
    record("KITE01", "kestrel", { started_by: "OSPREY", started_by_from: "book" }),
  ];
  assert.deepEqual(nowOf(told(forages, cells), AT).made, [
    { cell: "KITE01", by: "OSPREY" },
    { cell: "TERN01", by: "OSPREY" },
  ]);
});

it("what a cell split from made it too, said once where its start names the same cell", () => {
  const forages = [
    forage("TERN01", { started_by: "OSPREY", started_by_from: "book", split_from: "OSPREY" }),
    forage("GULL01", { started_by: "OSPREY", started_by_from: "presence", split_from: "TERN01" }),
    forage("SKIFF1", { started_by: "OSPREY", started_by_from: "book", split_from: "TERN01" }),
  ];
  const cells = [
    record("TERN01", "kestrel"),
    record("GULL01", "kestrel"),
    record("SKIFF1", "skiff"),
  ];
  assert.deepEqual(nowOf(told(forages, cells), AT).made, [
    { cell: "TERN01", by: "OSPREY" },
    { cell: "SKIFF1", by: "OSPREY" },
    { cell: "GULL01", by: "TERN01", split: true },
    { cell: "SKIFF1", by: "TERN01", split: true },
  ]);
});

// What a cell says of itself moves only itself. A cell listing others as
// split into it would else draw to its side every cell the book names no
// maker for.
it("a cell another lists as split into it is not made by it", () => {
  const forages = [
    forage("KESTRL", { split_into: ["TERN01", "GULL01"] }),
    forage("TERN01", { split_from: "KESTRL" }),
    forage("GULL01", {}),
  ];
  const cells = [
    record("KESTRL", "kestrel"),
    record("TERN01", "kestrel"),
    record("GULL01", "kestrel"),
  ];
  const now = nowOf(told(forages, cells), AT);
  assert.deepEqual(now.made, [{ cell: "TERN01", by: "KESTRL", split: true }]);
});

// A forage can outlast its cell, and a making of a cell the map doesn't
// draw is one it can't show. The maker needn't be drawn: one that has ended
// is drawn as a husk.
it("a making is said only of a cell the map draws", () => {
  const forages = [
    forage("TERN01", { started_by: "OSPREY", started_by_from: "book" }),
    forage("ENDED1", { started_by: "OSPREY", started_by_from: "book", split_from: "TERN01" }),
  ];
  assert.deepEqual(nowOf(told(forages, [record("TERN01", "kestrel")]), AT).made, [
    { cell: "TERN01", by: "OSPREY" },
  ]);
});

// Each cell's record says who started it, on every machine, and each cell
// of this machine that works on a quest has a forage (the node's `forage`
// kind), whose lineage says so too: these prove what the map keeps of
// that, that the record's word comes first, that a node saying neither
// names nobody, and what each cell's forage says it split from and its
// drawer says of it; branches.test.ts proves which network grows out of
// which from them.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { isLaterCopy, oneCopyEach, originsOf, splitSaid } from "../lineage.ts";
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

/** The four watches the map waits on, the cells told `cells`, and the forages told `these`. */
function told(these: readonly object[] | undefined, cells: readonly object[] = []) {
  const heard = { network: new Held(), cell: new Held(), machine: new Held(), message: new Held() };
  heard.cell.took({ records: cells });
  if (these === undefined) {
    return heard;
  }
  const forages = new Held();
  forages.took({ records: these });
  return { ...heard, forage: forages };
}

it("a node whose records name no starter and that serves no forage names nobody", () => {
  assert.deepEqual(nowOf(told(undefined), AT).started, []);
  assert.deepEqual(nowOf(told([]), AT).started, []);
});

it("a cell's own record names its starter on any machine, where no forage is served", () => {
  const cells = [
    record("HERON1", "osprey", { started_by: "SKIFF1", started_by_from: "book" }),
    record("SKIFF1", "kestrel"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).started, [{ cell: "HERON1", by: "SKIFF1" }]);
});

it("a cell's own record is believed before its forage, which fills in where it is silent", () => {
  const cells = [record("HERON1", "osprey", { started_by: "SKIFF1" }), record("TERN03", "kestrel")];
  const these = [
    forage("HERON1", { started_by: "GULL01" }),
    forage("TERN03", { started_by: "TERN01" }),
  ];
  const byCell = new Map(nowOf(told(these, cells), AT).started.map((s) => [s.cell, s.by]));
  assert.deepEqual(
    Object.fromEntries(byCell),
    { HERON1: "SKIFF1", TERN03: "TERN01" },
    "the record should name HERON1's starter over its forage, and TERN03's forage fill in",
  );
});

it("a cell two machines list while it moves names the starter of the copy started latest", () => {
  const stale = record("HERON1", "osprey", {
    key: "cell:HERON1@osprey",
    since: "2026-11-19T00:00:00Z",
    started_by: "GULL01",
  });
  const moved = record("HERON1", "kestrel", {
    since: "2026-11-19T00:30:00Z",
    started_by: "SKIFF1",
  });
  assert.deepEqual(nowOf(told(undefined, [stale, moved]), AT).started, [
    { cell: "HERON1", by: "SKIFF1" },
  ]);
  assert.deepEqual(
    nowOf(told(undefined, [moved, stale]), AT).started,
    [{ cell: "HERON1", by: "SKIFF1" }],
    "the copy told first should not win over the one started latest",
  );
});

it("of two copies of a cell started alike, or both silent on it, the first told stands", () => {
  const at = { since: "2026-11-19T00:00:00Z" };
  const first = record("HERON1", "osprey", {
    ...at,
    key: "cell:HERON1@osprey",
    started_by: "GULL01",
  });
  const second = record("HERON1", "kestrel", { ...at, started_by: "SKIFF1" });
  assert.deepEqual(nowOf(told(undefined, [first, second]), AT).started, [
    { cell: "HERON1", by: "GULL01" },
  ]);
  const { since: _first, ...unsaidFirst } = first;
  const { since: _second, ...unsaidSecond } = second;
  assert.deepEqual(nowOf(told(undefined, [unsaidFirst, unsaidSecond]), AT).started, [
    { cell: "HERON1", by: "GULL01" },
  ]);
});

it("a copy said to have started stands over one that doesn't say, whichever is told first", () => {
  const unsaid = record("HERON1", "osprey", { key: "cell:HERON1@osprey", started_by: "GULL01" });
  const said = record("HERON1", "kestrel", {
    since: "2026-11-19T00:00:00Z",
    started_by: "SKIFF1",
  });
  for (const order of [
    [unsaid, said],
    [said, unsaid],
  ]) {
    assert.deepEqual(nowOf(told(undefined, order), AT).started, [{ cell: "HERON1", by: "SKIFF1" }]);
  }
});

it("a record the map doesn't draw as a cell names no starter for one it does", () => {
  const drawn = record("HERON1", "osprey", {
    since: "2026-11-19T00:00:00Z",
    started_by: "SKIFF1",
  });
  const undrawn = record("HERON1", "kestrel", {
    key: "cell:HERON1@kestrel",
    type: "machine",
    since: "2099-01-01T00:00:00Z",
    started_by: "GULL01",
  });
  assert.deepEqual(nowOf(told(undefined, [drawn, undrawn]), AT).started, [
    { cell: "HERON1", by: "SKIFF1" },
  ]);
});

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

it("each cell is kept once, as its copy that stands, with the networks either copy names", () => {
  const stale = { name: "HERON1", machine: "osprey", since: "2026-11-19T00:00:00Z" };
  const moved = { name: "HERON1", machine: "kestrel", since: "2026-11-19T00:30:00Z" };
  const alone = { name: "SKIFF1", networks: ["repo.harbour"] };
  const kept = oneCopyEach([
    { ...stale, networks: ["orchestration.heron1", "repo.harbour"] },
    alone,
    { ...moved, networks: ["orchestration.heron1", "repo.skiff"] },
    { machine: "kestrel" },
  ]);
  assert.deepEqual(kept, [
    { ...moved, networks: ["orchestration.heron1", "repo.skiff", "repo.harbour"] },
    alone,
  ]);
  const [tied] = oneCopyEach([
    { ...stale, networks: [] },
    { ...stale, machine: "kestrel", networks: [] },
  ]);
  assert.equal(tied?.machine, "osprey", "of two copies started alike, the first told stands");
});

it("a record naming itself, a blank or nobody, with no forage served, names nobody", () => {
  const cells = [
    record("SELF01", "kestrel", { started_by: "SELF01" }),
    record("BLANK1", "kestrel", { started_by: "" }),
    record("ALONE1", "osprey"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).started, []);
});

it("a cell's starter is kept as the two addresses, never the rest of its forage", () => {
  const one = forage(
    "KESTRL",
    { started_by: "OSPREY", split_from: "TERNSS", parent: "QEST-20261101-OSPREY" },
    { purpose: "words" },
  );
  assert.deepEqual(nowOf(told([one]), AT).started, [{ cell: "KESTRL", by: "OSPREY" }]);
});

it("every cell with a forage is known, so its drawer can open it there, and none without", () => {
  const these = [
    forage("KESTRL", { started_by: "OSPREY" }),
    forage("ALONE1", {}),
    { key: "forage:NOCELL", kind: "forage", heard: AT },
  ];
  assert.deepEqual(
    [nowOf(told(these), AT).foraged, nowOf(told(undefined), AT).foraged],
    [["KESTRL", "ALONE1"], null],
    "each forage naming a cell should be known, and a node serving none should know none",
  );
});

it("a cell nobody started, or one said to have started itself, names no starter", () => {
  const these = [
    forage("ALONE1", { started_by: null, split_from: null, parent: null }),
    forage("SELF01", { started_by: "SELF01" }),
    forage("BLANK1", { started_by: "" }),
    forage("NOLINE", {}),
    { key: "forage:NOLIN2", kind: "forage", heard: AT, cell: "NOLIN2" },
  ];
  assert.deepEqual(nowOf(told(these), AT).started, []);
});

it("a cell's forage says what it split from, else the first forage listing it split into", () => {
  const these = [
    forage("KESTRL", { split_into: ["TERNAA", "SKIFFS", "GULL01", "AWAY01"] }),
    forage("OSPREY", { split_into: ["SKIFFS"] }),
    forage("TERNAA", { split_from: "KESTRL" }),
    forage("GULL01", { split_from: "OSPREY" }),
    forage("SKIFFS", {}),
  ];
  const split = nowOf(told(these), AT).split;
  assert.deepEqual(
    Object.fromEntries(split.map((each) => [each.cell, each.from])),
    { TERNAA: "KESTRL", GULL01: "OSPREY", SKIFFS: "KESTRL" },
    "a cell's own split_from should stand, a cell naming none take its first lister, and a cell" +
      " with no forage here, as one on another machine, take none",
  );
});

it("a cell whose own split names itself or a blank takes its lister's word", () => {
  const these = [
    forage("KESTRL", { split_into: ["SELF01", "BLANK1"] }),
    forage("SELF01", { split_from: "SELF01" }),
    forage("BLANK1", { split_from: "" }),
  ];
  const split = nowOf(told(these), AT).split;
  assert.deepEqual(Object.fromEntries(split.map((each) => [each.cell, each.from])), {
    SELF01: "KESTRL",
    BLANK1: "KESTRL",
  });
});

it("a split naming the cell itself, a blank or anything but words names nothing", () => {
  const these = [
    forage("SELF01", { split_from: "SELF01", split_into: ["SELF01", "", 7] }),
    forage("BLANK1", { split_from: "", split_into: "T" }),
    forage("NUMBER", { split_from: 7, split_into: null }),
    forage("ALONE1", { split_from: null }),
    { key: "forage:NOCELL", kind: "forage", heard: AT, lineage: { split_into: ["GULL01"] } },
    // The cells listed have forages here, so only how they were listed keeps them out:
    // a string read as a list would name T. A blank or a number can't have a forage, so
    // those two in SELF01's list only show that they come to nothing.
    forage("T", {}),
    forage("GULL01", {}),
  ];
  assert.deepEqual(nowOf(told(these), AT).split, []);
  assert.deepEqual(nowOf(told(undefined), AT).split, [], "a node serving no forage says no split");
});

it("a cell's origins are its start, then its split, said once where both name one cell", () => {
  const started = [
    { cell: "HERON1", by: "SKIFF1" },
    { cell: "TERN01", by: "SKIFF1" },
  ];
  const splits = [
    { cell: "HERON1", from: "GULL01" },
    { cell: "TERNAA", from: "KESTRL" },
    { cell: "TERN01", from: "SKIFF1" },
  ];
  assert.deepEqual(originsOf(started, splits), [
    { cell: "HERON1", by: "SKIFF1" },
    { cell: "TERN01", by: "SKIFF1" },
    { cell: "HERON1", by: "GULL01", split: true },
    { cell: "TERNAA", by: "KESTRL", split: true },
  ]);
});

it("a cell says what it split from only where its start doesn't name it", () => {
  assert.equal(splitSaid("SKIFF1", undefined), "SKIFF1", "a split with no start should be said");
  assert.equal(splitSaid("GULL01", "SKIFF1"), "GULL01", "a split from another cell is said");
  assert.equal(splitSaid("SKIFF1", "SKIFF1"), undefined, "a split from its starter is said once");
  assert.equal(splitSaid(undefined, "SKIFF1"), undefined, "no split, nothing said");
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
  assert.equal(now.started.length, 3, "each still names its starter, for its drawer");
});

// Joel, 5 December 2026: the map shows which cells create which. The
// node's book named a starter for 5 of 467 cells on 8 December, and no
// room's cell among them, while a cell's record also says who asked for
// it (`made_by`), which the map never read: a seat a hub asked for hung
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

// Joel, 5 December 2026: the map shows which cell asked for which. Who
// a start said asked for it (`made_by`) is the asker's own word. From
// mycelium's 802nd main a cell's record also says who its node found
// asking, read off that node's own book (`asked_by`), which the map
// never read: it is said beside the start's word, never in its place,
// and hangs no cell.
it("a cell's record names who its node found asking, apart from who its start said", () => {
  const cells = [
    record("TERN01", "kestrel", { asked_by: { cell: "OSPREY" }, made_by: { cell: "SKIFF1" } }),
    record("GULL01", "kestrel", { asked_by: "person" }),
    record("KITE01", "kestrel", { asked_by: { cell: "FARAWAY" } }),
    record("HERON1", "kestrel"),
    record("osprey", "osprey"),
    record("SKIFF1", "skiff"),
  ];
  const now = nowOf(told(undefined, cells), AT);
  assert.deepEqual(now.found, [
    { cell: "TERN01", by: "osprey" },
    { cell: "GULL01", person: true },
    { cell: "KITE01", by: "FARAWAY" },
  ]);
  assert.deepEqual(
    now.made,
    [{ cell: "TERN01", by: "SKIFF1", asked: true }],
    "who a node found asking hangs no cell",
  );
});

it("a node found nobody asking where it names the cell itself or says no shape it says", () => {
  const cells = [
    record("GULL01", "kestrel", { asked_by: { cell: "gull01" } }),
    record("HERON1", "kestrel", { asked_by: "SKIFF1" }),
    record("HERON2", "kestrel", { asked_by: { cell: 7 } }),
    record("HERON3", "kestrel", { asked_by: null }),
    record("HERON4", "kestrel", { asked_by: { cell: "" } }),
    record("SKIFF1", "skiff"),
  ];
  assert.deepEqual(nowOf(told(undefined, cells), AT).found, []);
});

it("of two copies of a cell, who its node found asking is read off the copy started latest", () => {
  const stale = record("HERON1", "osprey", {
    key: "cell:HERON1@osprey",
    since: "2026-11-19T00:00:00Z",
    asked_by: { cell: "OSPREY" },
  });
  const moved = record("HERON1", "kestrel", { since: "2026-11-19T00:30:00Z" });
  const asker = record("OSPREY", "osprey");
  assert.deepEqual(nowOf(told(undefined, [stale, moved, asker]), AT).found, []);
  assert.deepEqual(nowOf(told(undefined, [moved, stale, asker]), AT).found, []);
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
  assert.equal(now.split.length, 2, "its drawer still says what lists it, as the forage page does");
});

// A forage can outlast its cell. Now counts the makings the node names, so
// one of a cell the map doesn't draw would be counted and never shown.
it("a making is said only of a cell the map draws", () => {
  const forages = [
    forage("TERN01", { started_by: "OSPREY", started_by_from: "book" }),
    forage("ENDED1", { started_by: "OSPREY", started_by_from: "book", split_from: "TERN01" }),
  ];
  assert.deepEqual(nowOf(told(forages, [record("TERN01", "kestrel")]), AT).made, [
    { cell: "TERN01", by: "OSPREY" },
  ]);
});

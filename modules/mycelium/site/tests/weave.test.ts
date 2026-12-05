// The map lays its cells out by who made whom and who talks with whom,
// and by nothing else (Joel, 5 December: "the map should show which cells
// create which cells, and which cells have formed communication
// pathways"). These prove what each cell hangs from: its maker where one
// is known and drawn, else the cell it talks with most that carries more
// talk than it; that a quest places nothing; that the forest holds still
// while talk moves a little; and which ties are left as lines across.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { acrossOf, familiesOf, KEEP_SHARE, type Stem, type Talk, weaveOf } from "../weave.ts";

/** A tie between two cells, as strong as `strength`. */
function tie(one: string, other: string, strength: number): Talk {
  return { ends: [one, other], strength };
}

/** The stems of a forest, as plain pairs, by cell. */
function stemsOf(stems: ReadonlyMap<string, Stem>): Record<string, Stem> {
  return Object.fromEntries([...stems].sort(([one], [other]) => one.localeCompare(other)));
}

it("a cell hangs from the cell that made it, a start said ahead of a split", () => {
  const cells = ["OSPREY", "TERN01", "GULL01", "SKIFF1"];
  const made = [
    { cell: "GULL01", by: "TERN01", split: true as const },
    { cell: "TERN01", by: "OSPREY" },
    { cell: "GULL01", by: "OSPREY" },
    { cell: "SKIFF1", by: "TERN01", split: true as const },
  ];
  const weave = weaveOf(cells, made, []);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "OSPREY", by: "made" },
    SKIFF1: { from: "TERN01", by: "split" },
    TERN01: { from: "OSPREY", by: "made" },
  });
  assert.deepEqual(weave.roots, ["OSPREY"]);
  assert.deepEqual(weave.kids.get("OSPREY"), ["GULL01", "TERN01"]);
  assert.deepEqual(weave.alone, []);
});

it("a maker that isn't drawn, a cell said to have made itself and a loop hang nothing", () => {
  const made = [
    { cell: "TERN01", by: "ENDED1" },
    { cell: "GULL01", by: "GULL01" },
    { cell: "OSPREY", by: "SKIFF1" },
    { cell: "SKIFF1", by: "OSPREY" },
  ];
  const weave = weaveOf(["OSPREY", "TERN01", "GULL01", "SKIFF1"], made, []);
  assert.deepEqual(stemsOf(weave.stems), { OSPREY: { from: "SKIFF1", by: "made" } });
  assert.deepEqual(weave.roots, ["SKIFF1"]);
  assert.deepEqual(weave.alone, ["GULL01", "TERN01"], "each of them made by nobody drawn");
});

it("a cell nobody made hangs from the one it talks with most that carries more talk", () => {
  // OSPREY talks with all three, so it carries the most and hangs from
  // nobody; TERN01's strongest tie is with GULL01, which carries more
  // than it does.
  const ties = [
    tie("OSPREY", "GULL01", 5),
    tie("GULL01", "TERN01", 4),
    tie("OSPREY", "TERN01", 1),
    tie("OSPREY", "SKIFF1", 4),
  ];
  const weave = weaveOf(["TERN01", "SKIFF1", "GULL01", "OSPREY"], [], ties);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "OSPREY", by: "talks", strength: 5 },
    SKIFF1: { from: "OSPREY", by: "talks", strength: 4 },
    TERN01: { from: "GULL01", by: "talks", strength: 4 },
  });
  assert.deepEqual(weave.roots, ["OSPREY"]);
  assert.deepEqual(weave.kids.get("OSPREY"), ["GULL01", "SKIFF1"], "the strongest first");
  assert.deepEqual(
    acrossOf(weave, ties).map((each) => each.ends),
    [["OSPREY", "TERN01"]],
    "and the tie that is nobody's stem is a line across",
  );
});

it("the cell most of the realm talks with stands at the middle of its star", () => {
  const spokes = ["GULL01", "SKIFF1", "TERN01", "KITE01", "HERON1"];
  const ties = [
    ...spokes.map((spoke, at) => tie(spoke, "OSPREY", 1 + at)),
    tie("GULL01", "SKIFF1", 9),
  ];
  const weave = weaveOf([...spokes, "OSPREY"], [], ties);
  assert.deepEqual(weave.roots, ["OSPREY"]);
  // GULL01 and SKIFF1 talk with each other more than with OSPREY: SKIFF1
  // carries more of the two, so GULL01 hangs from it and it from OSPREY.
  assert.equal(weave.stems.get("GULL01")?.from, "SKIFF1");
  assert.equal(weave.stems.get("SKIFF1")?.from, "OSPREY");
  assert.deepEqual(
    familiesOf(weave).map(({ head, within, by, cells }) => [head, within, by, cells]),
    [
      ["OSPREY", null, null, ["OSPREY", "HERON1", "KITE01", "TERN01"]],
      ["SKIFF1", "OSPREY", "talks", ["SKIFF1", "GULL01"]],
    ],
  );
});

it("a maker is a cell's stem whoever it talks with, and its talk is a line across", () => {
  const ties = [tie("TERN01", "GULL01", 8), tie("TERN01", "OSPREY", 1)];
  const weave = weaveOf(["OSPREY", "TERN01", "GULL01"], [{ cell: "TERN01", by: "OSPREY" }], ties);
  assert.deepEqual(weave.stems.get("TERN01"), { from: "OSPREY", by: "made" });
  // GULL01 carries less than TERN01, so it hangs from it.
  assert.deepEqual(weave.stems.get("GULL01"), { from: "TERN01", by: "talks", strength: 8 });
  assert.deepEqual(acrossOf(weave, ties), [], "a tie along a stem of either kind is drawn once");
});

it("a cell hangs by talk only from one carrying more, so the heavier end stays a root", () => {
  // TERN01 was made by OSPREY; KITE01 talks most with TERN01 but carries
  // more talk than it, so it doesn't hang from it.
  const ties = [tie("KITE01", "TERN01", 6), tie("KITE01", "HERON1", 5)];
  const made = [{ cell: "TERN01", by: "OSPREY" }];
  const weave = weaveOf(["OSPREY", "TERN01", "KITE01", "HERON1"], made, ties);
  assert.equal(weave.stems.has("KITE01"), false);
  assert.deepEqual(weave.roots, ["KITE01", "OSPREY"], "the one carrying most talk first");
  assert.deepEqual(
    acrossOf(weave, ties).map((each) => each.ends),
    [["KITE01", "TERN01"]],
  );
});

it("a cell that talks but has nothing hanging from it is a root, and one that doesn't is alone", () => {
  // SKIFF1 carries the most talk, but each cell it talks with was made by
  // another, so nothing hangs from it; GULL01 talks with nobody.
  const ties = [tie("SKIFF1", "TERN01", 2), tie("SKIFF1", "KITE01", 2)];
  const made = [
    { cell: "TERN01", by: "OSPREY" },
    { cell: "KITE01", by: "OSPREY" },
  ];
  const weave = weaveOf(["OSPREY", "TERN01", "KITE01", "SKIFF1", "GULL01"], made, ties);
  assert.deepEqual(weave.roots, ["SKIFF1", "OSPREY"]);
  assert.deepEqual(weave.alone, ["GULL01"]);
  assert.deepEqual(
    familiesOf(weave).map(({ head, cells }) => [head, cells]),
    [
      ["SKIFF1", ["SKIFF1"]],
      ["OSPREY", ["OSPREY", "KITE01", "TERN01"]],
    ],
  );
});

it("only cells drawn, and ties with any strength between two of them, count", () => {
  const ties = [
    tie("OSPREY", "ENDED1", 9),
    tie("OSPREY", "OSPREY", 9),
    tie("OSPREY", "TERN01", 0),
    tie("GULL01", "TERN01", 1),
    tie("TERN01", "GULL01", 7),
  ];
  const weave = weaveOf(["OSPREY", "TERN01", "GULL01"], [], ties);
  assert.deepEqual(stemsOf(weave.stems), { TERN01: { from: "GULL01", by: "talks", strength: 1 } });
  assert.deepEqual(weave.alone, ["OSPREY"]);
});

it("the forest is the same however the cells, starts and ties are told", () => {
  const cells = ["OSPREY", "TERN01", "GULL01", "SKIFF1", "KITE01", "HERON1"];
  const made = [
    { cell: "TERN01", by: "OSPREY" },
    { cell: "HERON1", by: "KITE01", split: true as const },
  ];
  const ties = [
    tie("OSPREY", "GULL01", 3),
    tie("SKIFF1", "GULL01", 3),
    tie("KITE01", "OSPREY", 2),
    tie("SKIFF1", "KITE01", 2),
    tie("HERON1", "TERN01", 1),
  ];
  const told = weaveOf(cells, made, ties);
  const again = weaveOf([...cells].reverse(), [...made].reverse(), [...ties].reverse());
  assert.deepEqual(stemsOf(again.stems), stemsOf(told.stems));
  assert.deepEqual(again.roots, told.roots);
  assert.deepEqual([...again.kids], [...told.kids]);
});

it("a cell keeps the stem it had while that tie carries a fair share of its strongest", () => {
  const cells = ["OSPREY", "TERN01", "GULL01"];
  const first = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", 3),
  ];
  const before = weaveOf(cells, [], first).stems;
  assert.equal(before.get("TERN01")?.from, "OSPREY");

  // A line more to GULL01 makes that tie TERN01's strongest, by a little.
  const moved = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", 5),
  ];
  assert.equal(weaveOf(cells, [], moved).stems.get("TERN01")?.from, "GULL01", "fresh, it moves");
  assert.deepEqual(
    weaveOf(cells, [], moved, before).stems.get("TERN01"),
    { from: "OSPREY", by: "talks", strength: 4 },
    "kept, it stays, said as strong as it is now",
  );

  // A day of talk with GULL01 takes the old tie under its share.
  const far = 4 / KEEP_SHARE + 1;
  const gone = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", far),
  ];
  assert.equal(weaveOf(cells, [], gone, before).stems.get("TERN01")?.from, "GULL01");
});

it("a kept stem gives way to a maker, to a tie that ended and to one that would loop", () => {
  const cells = ["OSPREY", "TERN01", "GULL01"];
  const before = new Map<string, Stem>([
    ["TERN01", { from: "OSPREY", by: "talks", strength: 4 }],
    ["GULL01", { from: "TERN01", by: "made" }],
  ]);
  const ties = [tie("TERN01", "OSPREY", 4)];
  const made = [{ cell: "TERN01", by: "GULL01" }];
  assert.deepEqual(weaveOf(cells, made, ties, before).stems.get("TERN01"), {
    from: "GULL01",
    by: "made",
  });
  assert.equal(
    weaveOf(cells, [], [], before).stems.size,
    0,
    "a stem last drawn is no edge: only what is made and what talks now",
  );
  // OSPREY was made by TERN01 since, so TERN01 hanging from it would loop.
  const looped = weaveOf(cells, [{ cell: "OSPREY", by: "TERN01" }], ties, before);
  assert.deepEqual(stemsOf(looped.stems), { OSPREY: { from: "TERN01", by: "made" } });
});

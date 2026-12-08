// The map lays its cells out by who made whom and who talks with whom,
// and by nothing else (Joel, 5 December: "the map should show which cells
// create which cells, and which cells have formed communication
// pathways"). These prove what each cell hangs from: its maker where one
// is known and drawn, else the cell it talks with most that carries more
// talk than it; that a quest places nothing; that the forest holds still
// while talk moves a little; and which ties the map draws.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { drawnOf, familiesOf, KEEP_SHARE, type Stem, type Talk, weaveOf } from "../weave.ts";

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

// A split is the word of the cell that says it, so it moves that cell
// and no other: GULL01 stands by TERN01 through their talk, and TERN01
// saying it split from GULL01 doesn't put GULL01 out from under it.
it("a cell saying it split from one that stands by it unseats nothing", () => {
  const cells = ["TERN01", "GULL01", "SKIFF1"];
  const ties = [tie("TERN01", "GULL01", 3), tie("TERN01", "SKIFF1", 2)];
  const weave = weaveOf(cells, [{ cell: "TERN01", by: "GULL01", split: true as const }], ties);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "TERN01", by: "talks", strength: 3, most: true },
    SKIFF1: { from: "TERN01", by: "talks", strength: 2, most: true },
  });
  assert.deepEqual(weave.roots, ["TERN01"]);
});

it("a cell that split from another hangs from it in place of the cell it talks with most", () => {
  const cells = ["OSPREY", "TERN01", "GULL01"];
  const ties = [tie("OSPREY", "TERN01", 3), tie("OSPREY", "GULL01", 2)];
  const weave = weaveOf(cells, [{ cell: "TERN01", by: "GULL01", split: true as const }], ties);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "OSPREY", by: "talks", strength: 2, most: true },
    TERN01: { from: "GULL01", by: "split" },
  });
});

it("of two cells that each say they split from the other, the same one hangs however told", () => {
  const split = [
    { cell: "TERN01", by: "GULL01", split: true as const },
    { cell: "GULL01", by: "TERN01", split: true as const },
  ];
  for (const made of [split, [...split].reverse()]) {
    const weave = weaveOf(["TERN01", "GULL01"], made, []);
    assert.deepEqual(stemsOf(weave.stems), { GULL01: { from: "TERN01", by: "split" } });
  }
});

// The cell a split names may hang from the splitter through others, and
// a split that put it under would close a ring no root grows a family from.
it("a split hangs no cell from one hanging from it, however many stems between", () => {
  const cells = ["GULL01", "SKIFF1", "TERN01"];
  const chain = [
    { cell: "GULL01", by: "TERN01" },
    { cell: "SKIFF1", by: "GULL01" },
    { cell: "TERN01", by: "SKIFF1", split: true as const },
  ];
  const hung = weaveOf(cells, chain, []);
  assert.equal(hung.stems.has("TERN01"), false, "TERN01 heads the cells it made");
  assert.deepEqual(hung.roots, ["TERN01"]);
  const ring = [
    { cell: "GULL01", by: "TERN01", split: true as const },
    { cell: "SKIFF1", by: "GULL01", split: true as const },
    { cell: "TERN01", by: "SKIFF1", split: true as const },
  ];
  for (const made of [ring, [...ring].reverse()]) {
    const weave = weaveOf(cells, made, []);
    assert.deepEqual(stemsOf(weave.stems), {
      GULL01: { from: "TERN01", by: "split" },
      SKIFF1: { from: "GULL01", by: "split" },
    });
    assert.deepEqual(weave.roots, ["TERN01"], "the last by name closes no ring");
  }
});

// The cells hanging from a cell that splits go where it goes.
it("a cell that splits takes the cells hanging from it along", () => {
  const cells = ["HERON1", "TERN01", "GULL01", "SKIFF1"];
  const ties = [tie("TERN01", "SKIFF1", 3), tie("TERN01", "HERON1", 2)];
  const weave = weaveOf(cells, [{ cell: "TERN01", by: "GULL01", split: true as const }], ties);
  assert.deepEqual(stemsOf(weave.stems), {
    HERON1: { from: "TERN01", by: "talks", strength: 2, most: true },
    SKIFF1: { from: "TERN01", by: "talks", strength: 3, most: true },
    TERN01: { from: "GULL01", by: "split" },
  });
  assert.deepEqual(weave.roots, ["GULL01"]);
});

// A cell another asked for hangs from it as from a maker, ahead of its
// own starter, and its stem says it is by the asker's word, which the
// drawer says apart. The cells hanging from it go where it goes.
it("a cell hangs from the cell that asked for it, ahead of its starter, its stem said as asked", () => {
  const made = [
    { cell: "TERN01", by: "SKIFF1" },
    { cell: "GULL01", by: "TERN01" },
    { cell: "TERN01", by: "OSPREY", asked: true as const },
  ];
  const weave = weaveOf(["OSPREY", "TERN01", "GULL01", "SKIFF1"], made, []);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "TERN01", by: "made" },
    TERN01: { from: "OSPREY", by: "made", asked: true },
  });
});

// An asking is a word the node proves nothing of, so it moves the cell
// it is said of alone: one said by a cell the node's book hangs from
// that cell would unseat the book's stem, and is refused.
it("an asking unseats no stem the book gave another cell, however the two were told", () => {
  const book = { cell: "GULL01", by: "TERN01" };
  const asking = { cell: "TERN01", by: "GULL01", asked: true as const };
  for (const made of [
    [book, asking],
    [asking, book],
  ]) {
    const weave = weaveOf(["TERN01", "GULL01"], made, []);
    assert.deepEqual(stemsOf(weave.stems), { GULL01: { from: "TERN01", by: "made" } });
  }
});

it("an asking the map can't hang leaves the cell by its starter", () => {
  const made = [
    { cell: "TERN01", by: "SKIFF1" },
    { cell: "GULL01", by: "TERN01" },
    { cell: "TERN01", by: "GULL01", asked: true as const },
    { cell: "SKIFF1", by: "FARAWAY", asked: true as const },
  ];
  const weave = weaveOf(["TERN01", "GULL01", "SKIFF1"], made, []);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "TERN01", by: "made" },
    TERN01: { from: "SKIFF1", by: "made" },
  });
});

// Hanging a cell by its asker can free a stem refused before it: the
// forest drawn is the same whichever of two names sorts first, and a
// making the book's own ring refused hangs once the ring is broken.
it("a stem refused before a cell moved to its asker is hung once it closes no loop", () => {
  for (const [one, other] of [
    ["GULL01", "TERN01"],
    ["TERN01", "GULL01"],
  ] as const) {
    const made = [
      { cell: other, by: one },
      { cell: one, by: other, asked: true as const },
      { cell: other, by: "OSPREY", asked: true as const },
    ];
    const weave = weaveOf([one, other, "OSPREY"], made, []);
    assert.deepEqual(stemsOf(weave.stems), {
      [one]: { from: other, by: "made", asked: true },
      [other]: { from: "OSPREY", by: "made", asked: true },
    });
  }
  const ring = [
    { cell: "KITE01", by: "TERN01" },
    { cell: "TERN01", by: "KITE01" },
    { cell: "KITE01", by: "OSPREY", asked: true as const },
  ];
  const weave = weaveOf(["KITE01", "TERN01", "OSPREY"], ring, []);
  assert.deepEqual(stemsOf(weave.stems), {
    KITE01: { from: "OSPREY", by: "made", asked: true },
    TERN01: { from: "KITE01", by: "made" },
  });
});

it("of a ring of askers the same one is refused, however they were told", () => {
  const ring = [
    { cell: "TERN01", by: "GULL01", asked: true as const },
    { cell: "GULL01", by: "OSPREY", asked: true as const },
    { cell: "OSPREY", by: "TERN01", asked: true as const },
  ];
  for (const made of [ring, ring.toReversed()]) {
    const weave = weaveOf(["TERN01", "GULL01", "OSPREY"], made, []);
    assert.deepEqual(stemsOf(weave.stems), {
      GULL01: { from: "OSPREY", by: "made", asked: true },
      OSPREY: { from: "TERN01", by: "made", asked: true },
    });
  }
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
    GULL01: { from: "OSPREY", by: "talks", strength: 5, most: true },
    SKIFF1: { from: "OSPREY", by: "talks", strength: 4, most: true },
    TERN01: { from: "GULL01", by: "talks", strength: 4, most: true },
  });
  assert.deepEqual(weave.roots, ["OSPREY"]);
  assert.deepEqual(weave.kids.get("OSPREY"), ["GULL01", "SKIFF1"], "the strongest first");
});

it("the cell most of the realm talks with stands at the middle of its star", () => {
  const spokes = ["GULL01", "SKIFF1", "TERN01", "KITE01", "HERON1"];
  const ties = spokes.map((spoke, at) => tie(spoke, "OSPREY", 1 + at));
  const weave = weaveOf([...spokes, "OSPREY"], [], ties);
  assert.deepEqual(weave.roots, ["OSPREY"]);
  assert.deepEqual(
    familiesOf(weave).map(({ head, within, by, cells }) => [head, within, by, cells]),
    [["OSPREY", null, null, ["OSPREY", "HERON1", "KITE01", "TERN01", "SKIFF1", "GULL01"]]],
    "the one it talks with most first",
  );
});

it("a cell stands by the one it talks with most or by none, never by a lesser tie", () => {
  // GULL01 and SKIFF1 talk with each other more than with OSPREY. SKIFF1
  // carries more of the two, so GULL01 stands by it; the cell SKIFF1
  // talks with most is GULL01, which carries less, so SKIFF1 stands by
  // none, though OSPREY carries more than it and they talk.
  const spokes = ["GULL01", "SKIFF1", "TERN01", "KITE01", "HERON1"];
  const ties = [
    ...spokes.map((spoke, at) => tie(spoke, "OSPREY", 1 + at)),
    tie("GULL01", "SKIFF1", 9),
  ];
  const weave = weaveOf([...spokes, "OSPREY"], [], ties);
  assert.deepEqual(weave.stems.get("GULL01"), {
    from: "SKIFF1",
    by: "talks",
    strength: 9,
    most: true,
  });
  assert.equal(weave.stems.has("SKIFF1"), false);
  assert.deepEqual(weave.roots, ["OSPREY", "SKIFF1"], "the one carrying most talk first");
  assert.deepEqual(
    familiesOf(weave).map(({ head, within, by, cells }) => [head, within, by, cells]),
    [
      ["OSPREY", null, null, ["OSPREY", "HERON1", "KITE01", "TERN01"]],
      ["SKIFF1", null, null, ["SKIFF1", "GULL01"]],
    ],
  );
});

it("a maker is a cell's stem whoever it talks with, and its talk is a line across", () => {
  const ties = [tie("TERN01", "GULL01", 8), tie("TERN01", "OSPREY", 1)];
  const weave = weaveOf(["OSPREY", "TERN01", "GULL01"], [{ cell: "TERN01", by: "OSPREY" }], ties);
  assert.deepEqual(weave.stems.get("TERN01"), { from: "OSPREY", by: "made" });
  // GULL01 carries less than TERN01, so it hangs from it.
  assert.deepEqual(weave.stems.get("GULL01"), {
    from: "TERN01",
    by: "talks",
    strength: 8,
    most: true,
  });
});

it("a cell hangs by talk only from one carrying more, so the heavier end stays a root", () => {
  // TERN01 was made by OSPREY; KITE01 talks most with TERN01 but carries
  // more talk than it, so it doesn't hang from it.
  const ties = [tie("KITE01", "TERN01", 6), tie("KITE01", "HERON1", 5)];
  const made = [{ cell: "TERN01", by: "OSPREY" }];
  const weave = weaveOf(["OSPREY", "TERN01", "KITE01", "HERON1"], made, ties);
  assert.equal(weave.stems.has("KITE01"), false);
  assert.deepEqual(weave.roots, ["KITE01", "OSPREY"], "the one carrying most talk first");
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
  assert.deepEqual(stemsOf(weave.stems), {
    TERN01: { from: "GULL01", by: "talks", strength: 1, most: true },
  });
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

it("the forest is the same whichever end of a tie the node wrote first", () => {
  // GULL01 talks as much with KITE01 as with TERN01, which carries more
  // than it for its talk with SKIFF1. Of two ties as strong the one with
  // the cell first by name is GULL01's strongest, and KITE01 carries
  // less than GULL01, so GULL01 stands by none however its ties are said.
  const cells = ["GULL01", "KITE01", "TERN01", "SKIFF1"];
  const said = (flipped: boolean): Talk[] => [
    flipped ? tie("KITE01", "GULL01", 5) : tie("GULL01", "KITE01", 5),
    tie("GULL01", "TERN01", 5),
    tie("TERN01", "SKIFF1", 20),
  ];
  const [one, other] = [weaveOf(cells, [], said(false)), weaveOf(cells, [], said(true))];
  assert.equal(one.stems.get("GULL01"), undefined, "its strongest tie is with a lighter cell");
  assert.deepEqual(stemsOf(other.stems), stemsOf(one.stems));
  assert.deepEqual(other.roots, one.roots);
  // A pair said twice counts as it was first said, whichever way round.
  const twice = weaveOf(cells, [], [...said(false), tie("KITE01", "GULL01", 9)]);
  assert.equal(twice.talks.get("GULL01")?.get("KITE01"), 5);
  assert.equal(twice.talks.get("KITE01")?.get("GULL01"), 5);
});

it("a cell keeps the stem it had while that tie carries a fair share of its strongest", () => {
  const cells = ["OSPREY", "TERN01", "GULL01"];
  const first = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", 3),
  ];
  const before = weaveOf(cells, [], first);
  assert.equal(before.stems.get("TERN01")?.from, "OSPREY");
  assert.deepEqual(before.roots, ["OSPREY"]);

  // A line more to GULL01 makes that tie TERN01's strongest, by a little,
  // and makes GULL01 the cell carrying most talk, by a little.
  const moved = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", 5),
  ];
  const fresh = weaveOf(cells, [], moved);
  assert.equal(fresh.stems.get("TERN01")?.from, "GULL01", "fresh, it moves");
  assert.deepEqual(fresh.roots, ["GULL01"], "and so does the middle");
  const kept = weaveOf(cells, [], moved, before);
  assert.deepEqual(
    stemsOf(kept.stems),
    {
      GULL01: { from: "OSPREY", by: "talks", strength: 6, most: true },
      TERN01: { from: "OSPREY", by: "talks", strength: 4, most: false },
    },
    "kept, the whole forest stays, each stem said as strong as it is now and the one " +
      "that is its cell's strongest no longer said to be",
  );
  assert.deepEqual(kept.roots, ["OSPREY"], "the middle too");

  // A day of talk with GULL01 takes the old tie under its share.
  const far = 4 / KEEP_SHARE + 1;
  const gone = [
    tie("TERN01", "OSPREY", 4),
    tie("OSPREY", "GULL01", 6),
    tie("TERN01", "GULL01", far),
  ];
  assert.equal(weaveOf(cells, [], gone, before).stems.get("TERN01")?.from, "GULL01");
});

it("which of two cells is the middle holds while their talk crosses by a little", () => {
  // KITE01 stands by OSPREY, which carries a little more. A line to a
  // third cell tips KITE01 over it: kept, OSPREY is still the middle, and
  // only once KITE01 carries past twice OSPREY's talk do the two trade.
  const cells = ["OSPREY", "KITE01", "HERON1", "TERN01"];
  const told = (kites: number): Talk[] => [
    tie("OSPREY", "KITE01", 6),
    tie("OSPREY", "TERN01", 2),
    tie("KITE01", "HERON1", kites),
  ];
  const before = weaveOf(cells, [], told(1));
  assert.deepEqual(before.roots, ["OSPREY"]);
  assert.equal(before.stems.get("KITE01")?.from, "OSPREY");

  assert.deepEqual(weaveOf(cells, [], told(3)).roots, ["KITE01"], "fresh, the middle moves");
  const crossed = weaveOf(cells, [], told(3), before);
  assert.deepEqual(crossed.roots, ["OSPREY"], "kept, it holds");
  assert.deepEqual(stemsOf(crossed.stems), {
    HERON1: { from: "KITE01", by: "talks", strength: 3, most: true },
    KITE01: { from: "OSPREY", by: "talks", strength: 6, most: true },
    TERN01: { from: "OSPREY", by: "talks", strength: 2, most: true },
  });

  const far = 8 / KEEP_SHARE - 6 + 1;
  const traded = weaveOf(cells, [], told(far), before);
  assert.deepEqual(traded.roots, ["KITE01"], "past twice its talk, they trade");
  assert.equal(traded.stems.get("OSPREY")?.from, "KITE01");
});

it("a cell standing by none stays so while the one it talks with most carries a little more", () => {
  // OSPREY talks most with TERN01, which SKIFF1 made, and carries a
  // little more than it. A line more to TERN01 from elsewhere tips that:
  // fresh, OSPREY would stand by TERN01 and its ground leave the ring;
  // kept, it stays until TERN01 carries twice its talk.
  const cells = ["OSPREY", "TERN01", "SKIFF1", "GULL01", "KITE01"];
  const made = [{ cell: "TERN01", by: "SKIFF1" }];
  const told = (terns: number): Talk[] => [
    tie("OSPREY", "TERN01", 5),
    tie("OSPREY", "GULL01", 0.2),
    tie("TERN01", "KITE01", terns),
  ];
  const before = weaveOf(cells, made, told(0.1));
  assert.deepEqual(before.roots, ["OSPREY", "SKIFF1"]);

  const fresh = weaveOf(cells, made, told(0.3));
  assert.equal(fresh.stems.get("OSPREY")?.from, "TERN01", "fresh, it stands by TERN01");
  const kept = weaveOf(cells, made, told(0.3), before);
  assert.equal(kept.stems.get("OSPREY"), undefined, "kept, it stands by none still");
  assert.deepEqual(kept.roots, before.roots, "and the ring is as it was");

  const far = 5.2 / KEEP_SHARE - 5 + 1;
  const moved = weaveOf(cells, made, told(far), before);
  assert.equal(moved.stems.get("OSPREY")?.from, "TERN01", "past twice its talk, it moves");
});

it("a kept stem gives way to a maker, to a tie that ended and to one that would loop", () => {
  const cells = ["OSPREY", "TERN01", "GULL01"];
  const stems = new Map<string, Stem>([
    ["TERN01", { from: "OSPREY", by: "talks", strength: 4, most: true }],
    ["GULL01", { from: "TERN01", by: "made" }],
  ]);
  const before = { stems, roots: ["OSPREY"] };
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

it("a ring of makers, however long, hangs all but the cell that would close it", () => {
  // Each said to have made the next and the last the first: the walk to
  // the root goes the whole way round, so the third making hangs nothing.
  const made = [
    { cell: "TERN01", by: "OSPREY" },
    { cell: "GULL01", by: "TERN01" },
    { cell: "OSPREY", by: "GULL01" },
  ];
  const weave = weaveOf(["OSPREY", "TERN01", "GULL01"], made, []);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "TERN01", by: "made" },
    TERN01: { from: "OSPREY", by: "made" },
  });
  assert.deepEqual(weave.roots, ["OSPREY"]);
  assert.deepEqual(weave.alone, []);
});

it("a ring closed by talk through a making and another tie hangs none round it", () => {
  // TERN01 was made by OSPREY. GULL01 talks most with TERN01, which
  // carries more, so it stands by it. OSPREY talks most with GULL01,
  // which carries more than it: standing by it would close the ring
  // OSPREY, GULL01, TERN01, two stems off, so OSPREY stands by none.
  const cells = ["OSPREY", "TERN01", "GULL01", "KITE01"];
  const ties = [tie("TERN01", "KITE01", 9), tie("GULL01", "TERN01", 6), tie("OSPREY", "GULL01", 5)];
  const weave = weaveOf(cells, [{ cell: "TERN01", by: "OSPREY" }], ties);
  assert.deepEqual(stemsOf(weave.stems), {
    GULL01: { from: "TERN01", by: "talks", strength: 6, most: true },
    KITE01: { from: "TERN01", by: "talks", strength: 9, most: true },
    TERN01: { from: "OSPREY", by: "made" },
  });
  assert.deepEqual(weave.roots, ["OSPREY"]);
});

it("the map draws each tie a cell stands by, and of the rest the strongest that are warm", () => {
  const ties = [
    tie("OSPREY", "GULL01", 5),
    tie("GULL01", "TERN01", 4),
    tie("OSPREY", "SKIFF1", 0.1),
    tie("OSPREY", "TERN01", 1),
    tie("SKIFF1", "TERN01", 0.05),
  ];
  const weave = weaveOf(["TERN01", "SKIFF1", "GULL01", "OSPREY"], [], ties);
  assert.equal(weave.stems.get("SKIFF1")?.from, "OSPREY");
  const ends = (drawn: readonly Talk[]) => drawn.map((each) => each.ends.join(" "));
  assert.deepEqual(
    ends(drawnOf(weave, ties, 400, 0.25)),
    ["OSPREY GULL01", "GULL01 TERN01", "OSPREY TERN01", "OSPREY SKIFF1"],
    "the strongest first: a faint tie a cell stands by is drawn, and one nobody stands by isn't",
  );
  assert.deepEqual(
    ends(drawnOf(weave, ties, 0, 0.25)),
    ["OSPREY GULL01", "GULL01 TERN01", "OSPREY SKIFF1"],
    "the most drawn counts only ties nobody stands by",
  );
});

it("a cell that talks and stands by none, with none by it, has its strongest tie drawn", () => {
  // SKIFF1 talks only with cells another made, faintly: it is no cell
  // alone, so one line says why it stands where it does.
  const ties = [tie("SKIFF1", "TERN01", 0.2), tie("SKIFF1", "KITE01", 0.1)];
  const made = [
    { cell: "TERN01", by: "OSPREY" },
    { cell: "KITE01", by: "OSPREY" },
  ];
  const weave = weaveOf(["OSPREY", "TERN01", "KITE01", "SKIFF1"], made, ties);
  assert.deepEqual(weave.roots, ["SKIFF1", "OSPREY"]);
  assert.deepEqual(
    drawnOf(weave, ties, 400, 0.25).map((each) => each.ends),
    [["SKIFF1", "TERN01"]],
  );
});

it("with no forest the map draws the strongest warm ties and nothing else", () => {
  const ties = [
    tie("OSPREY", "GULL01", 0.1),
    tie("GULL01", "TERN01", 4),
    tie("OSPREY", "TERN01", 1),
  ];
  assert.deepEqual(
    drawnOf(null, ties, 1, 0.25).map((each) => each.ends),
    [["GULL01", "TERN01"]],
  );
});

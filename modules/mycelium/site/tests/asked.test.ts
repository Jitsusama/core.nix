// A start may say which cell asked for the cell it starts, which the
// node proves nothing of and only passes on. These prove what the map
// makes of it: the cell hangs from its asker ahead of its own starter,
// its stem said as asked; an asking changes its own cell's stem alone
// and closes no loop; and the same forest is drawn however the cells
// were told.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { type Stem, weaveOf } from "../weave.ts";

/** The stems of a forest, as plain pairs, by cell. */
function stemsOf(stems: ReadonlyMap<string, Stem>): Record<string, Stem> {
  return Object.fromEntries([...stems].sort(([one], [other]) => one.localeCompare(other)));
}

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

// Which talk the map gathers into a strand between two grounds, and how
// wide a strand is drawn.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  type Gathering,
  gathered,
  gatherKey,
  groundFor,
  leaves,
  type Placing,
  STRAND_GROWS,
  STRAND_LEAST,
  STRAND_MOST,
  STRAND_REACH,
  strandWidth,
} from "../strands.ts";

/** The ground each cell stands in: two families and a cell in none. */
const GROUND: Readonly<Record<string, string>> = {
  "c:KITE01": "g:kites",
  "c:KITE02": "g:kites",
  "c:KITE03": "g:kites",
  "c:GULL01": "g:gulls",
  "c:GULL02": "g:gulls",
};

/** A placing where every named cell is drawn, none alone, and nothing touched. */
const plain: Placing = {
  placed: (end) => (end === "c:GONE01" ? null : end),
  groundOf: (end) => GROUND[end] ?? end,
  alone: () => false,
  touched: () => false,
};

/** As `plain` places each end, with no pair the tie a head stands by. */
const opening: Gathering = { ...plain, stem: () => false };

/** The order two keys are told in, as their letters stand. */
const collate = new Intl.Collator("en-CA").compare;

/** The lines of `talk` under `how`, by their two ends. */
const linesOf = (talk: [string, number][], how: Placing = plain) =>
  new Map(gathered(new Map(talk), how).map((line) => [line.ends.join("|"), line]));

it("gathers the talk between two grounds into one strand as heavy as all of it", () => {
  const lines = linesOf([
    ["c:GULL01|c:KITE01", 2],
    ["c:GULL02|c:KITE02", 5],
    ["c:GULL01|c:KITE03", 0.5],
  ]);
  assert.deepEqual([...lines.keys()], ["g:gulls|g:kites"]);
  const strand = lines.get("g:gulls|g:kites");
  assert.equal(strand?.carried, 7.5, "a strand carries the sum of its pairs");
  assert.equal(strand?.pairs, 3);
  assert.equal(strand?.strand, true);
  assert.equal(strand?.strongest, 5);
  assert.equal(strand?.pair, "c:GULL02|c:KITE02", "and opens its strongest pair");
});

it("gathers two grounds' talk whichever way round each pair names them", () => {
  const lines = linesOf([
    ["c:GULL01|c:KITE01", 2],
    ["c:KITE02|c:GULL02", 5],
  ]);
  assert.deepEqual([...lines.keys()], ["g:gulls|g:kites"], "one strand, not one each way");
  assert.equal(lines.get("g:gulls|g:kites")?.carried, 7);
});

it("draws talk within one ground from cell to cell", () => {
  const lines = linesOf([
    ["c:KITE01|c:KITE02", 3],
    ["c:KITE02|c:KITE03", 1],
  ]);
  assert.deepEqual([...lines.keys()].sort(collate), ["c:KITE01|c:KITE02", "c:KITE02|c:KITE03"]);
  assert.equal(lines.get("c:KITE01|c:KITE02")?.pairs, 1);
  assert.equal(lines.get("c:KITE01|c:KITE02")?.strand, false);
});

it("opens a pair within one ground by itself, and a pair between two with the rest of their talk", () => {
  assert.equal(gatherKey("c:KITE01|c:KITE02", opening), "c:KITE01|c:KITE02");
  assert.notEqual(
    gatherKey("c:KITE01|c:KITE02", opening),
    gatherKey("c:KITE02|c:KITE03", opening),
    "two arcs inside one ring are never opened as one",
  );
  assert.equal(gatherKey("c:KITE01|c:GULL01", opening), "g:gulls|g:kites");
  assert.equal(gatherKey("c:GULL02|c:KITE03", opening), "g:gulls|g:kites");
  assert.equal(
    gatherKey("c:GONE01|c:KITE01", opening),
    null,
    "a pair with an end on no map opens nothing",
  );
});

it("opens the tie a head stands by without the strand beside it, and the strand without the tie", () => {
  const stood = { ...plain, stem: (pair: string) => pair === "c:GULL01|c:KITE01" };
  assert.equal(gatherKey("c:GULL01|c:KITE01", stood), "c:GULL01|c:KITE01");
  assert.equal(gatherKey("c:GULL02|c:KITE03", stood), "g:gulls|g:kites");
});

it("draws the only pair between two grounds from cell to cell", () => {
  const lines = linesOf([["c:GULL01|c:KITE01", 2]]);
  assert.deepEqual([...lines.keys()], ["c:GULL01|c:KITE01"], "one pair is no strand");
});

it("gathers the talk between a ring and a cell that stands in none at the cell itself", () => {
  const lines = linesOf([
    ["c:KITE01|c:TERN01", 1],
    ["c:KITE02|c:TERN01", 1],
  ]);
  assert.deepEqual([...lines.keys()], ["g:kites|c:TERN01"], "its ground is the cell itself");
  assert.equal(lines.get("g:kites|c:TERN01")?.pairs, 2);
});

it("leaves a pair drawn alone out of its strand", () => {
  const lifted = { ...plain, alone: (pair: string) => pair === "c:GULL01|c:KITE01" };
  const lines = linesOf(
    [
      ["c:GULL01|c:KITE01", 2],
      ["c:GULL02|c:KITE02", 5],
      ["c:GULL01|c:KITE03", 1],
    ],
    lifted,
  );
  assert.deepEqual([...lines.keys()].sort(collate), ["c:GULL01|c:KITE01", "g:gulls|g:kites"]);
  assert.equal(lines.get("g:gulls|g:kites")?.carried, 6, "the strand carries the rest");
});

it("counts a strand touched where the choice touches any pair of it", () => {
  const touched = { ...plain, touched: (pair: string) => pair === "c:GULL01|c:KITE03" };
  const talk: [string, number][] = [
    ["c:GULL01|c:KITE01", 2],
    ["c:GULL01|c:KITE03", 1],
  ];
  assert.equal(linesOf(talk, touched).get("g:gulls|g:kites")?.hot, true);
  assert.equal(linesOf(talk).get("g:gulls|g:kites")?.hot, false);
});

it("draws no line to a cell on no map, nor between two ends drawn as one", () => {
  const folded = {
    ...plain,
    placed: (end: string) => (end.startsWith("c:KITE") ? "h:kites" : end),
  };
  assert.equal(linesOf([["c:GONE01|c:KITE01", 4]]).size, 0);
  assert.equal(linesOf([["c:KITE01|c:KITE02", 4]], folded).size, 0);
});

it("draws a cell's talk into a folded ground as one line and no strand", () => {
  const folded = {
    ...plain,
    placed: (end: string) => (end.startsWith("c:KITE") ? "h:kites" : end),
    alone: (pair: string) => pair.includes("c:GULL01"),
  };
  const lines = linesOf(
    [
      ["c:GULL01|c:KITE01", 2],
      ["c:GULL01|c:KITE02", 5],
      ["c:GULL01|c:KITE03", 1],
    ],
    folded,
  );
  assert.deepEqual([...lines.keys()], ["c:GULL01|h:kites"], "three lines over the same two ends");
  const line = lines.get("c:GULL01|h:kites");
  assert.equal(line?.strand, false, "a fold's line is no strand");
  assert.equal(line?.pairs, 3);
  assert.equal(line?.strongest, 5, "as warm as its warmest pair");
  assert.equal(line?.pair, "c:GULL01|c:KITE02");
});

it("ends a line between two grounds on each one's edge, toward the other", () => {
  assert.deepEqual(leaves([0, 0], 30, [100, 0], 20), [30, 0]);
  assert.deepEqual(leaves([100, 0], 20, [0, 0], 30), [80, 0]);
  // A ring far larger than its neighbour keeps its edge while the two
  // stand clear of each other, however near the neighbour is.
  assert.deepEqual(leaves([0, 0], 100, [130, 0], 20), [100, 0]);
  assert.deepEqual(leaves([130, 0], 20, [0, 0], 100), [110, 0]);
  assert.deepEqual(leaves([0, 0], 30, [100, 0]), [30, 0], "toward a cell, which has no edge");
  // Two grounds that overlap share the way between their middles as
  // their sizes share it: the line still leaves each toward the other,
  // and the two ends never cross.
  const [from, to] = [leaves([0, 0], 400, [100, 0], 400), leaves([100, 0], 400, [0, 0], 400)];
  assert.ok(from[0] < to[0], `the ends crossed: ${from} and ${to}`);
  assert.ok(Math.abs(to[0] - from[0] - 100 * (1 - STRAND_REACH)) < 1e-9, "never past the reach");
  const [wide, small] = [leaves([0, 0], 90, [100, 0], 30), leaves([100, 0], 30, [0, 0], 90)];
  assert.ok(wide[0] < small[0], `the ends crossed: ${wide} and ${small}`);
  assert.ok(wide[0] > 100 - small[0], "the wider ground takes more of the way");
  assert.deepEqual(leaves([5, 5], 30, [5, 5]), [5, 5], "two marks at one spot have no way between");
});

it("ends a strand at a folded ring as at an open one, and a cell in no ring at itself", () => {
  const homes = new Map([
    ["KITE01", "kites"],
    ["KITE02", "kites"],
    ["GULL01", "gulls"],
    ["GULL02", "gulls"],
    ["TERN01", "terns"],
  ]);
  const rings = new Set(["kites", "gulls"]);
  const groundOf = (end: string) =>
    groundFor(
      end,
      (cell) => homes.get(cell),
      (home) => rings.has(home),
    );
  assert.equal(groundOf("c:GULL01"), "g:gulls");
  assert.equal(groundOf("h:kites"), "g:kites", "a folded ring is its cells' ground all the same");
  assert.equal(groundOf("c:TERN01"), "c:TERN01", "a cell whose ring is no ground is its own end");
  assert.equal(groundOf("c:GONE01"), "c:GONE01");
  assert.equal(groundOf("h:terns"), "h:terns");
  const folded = {
    ...plain,
    placed: (end: string) => (end.startsWith("c:KITE") ? "h:kites" : end),
    groundOf,
  };
  const lines = linesOf(
    [
      ["c:GULL01|c:KITE01", 2],
      ["c:GULL02|c:KITE02", 5],
    ],
    folded,
  );
  assert.deepEqual([...lines.keys()], ["g:gulls|g:kites"], "from edge to edge, not to the head");
  assert.equal(lines.get("g:gulls|g:kites")?.strand, true);
});

it("draws one line over two ends, however each pair a fold places there came to be alone", () => {
  const folded = {
    ...plain,
    placed: (end: string) => (end.startsWith("c:KITE") ? "h:kites" : end),
    groundOf: (end: string) => (end === "h:kites" ? "g:kites" : (GROUND[end] ?? end)),
    alone: (pair: string) => pair === "c:GULL01|c:KITE01",
  };
  const lines = linesOf(
    [
      ["c:GULL01|c:KITE01", 2],
      ["c:GULL01|c:KITE02", 5],
    ],
    folded,
  );
  assert.deepEqual(
    [...lines.keys()],
    ["c:GULL01|h:kites"],
    "the tie stood by and the one beside it",
  );
  const line = lines.get("c:GULL01|h:kites");
  assert.equal(line?.pairs, 2);
  assert.equal(line?.strand, false);
  assert.equal(line?.pair, "c:GULL01|c:KITE02", "it opens its strongest pair");
});

it("draws a strand wider each time its talk doubles, and none past the widest", () => {
  assert.equal(strandWidth(0), STRAND_LEAST);
  assert.equal(strandWidth(1), STRAND_LEAST + STRAND_GROWS);
  assert.equal(strandWidth(3), STRAND_LEAST + 2 * STRAND_GROWS);
  assert.equal(strandWidth(7) - strandWidth(3), STRAND_GROWS);
  assert.equal(strandWidth(1e9), STRAND_MOST);
  assert.equal(strandWidth(-1), STRAND_LEAST, "a strength under none is taken as none");
});

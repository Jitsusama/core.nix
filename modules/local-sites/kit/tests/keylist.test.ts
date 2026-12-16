// How many columns a list of keys' groups stand in for the room its card
// has, and which groups each column holds, as keylist.ts reckons them.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { columns } from "../keylist.ts";

/** The room between two columns and between two groups in one, as the card keeps them. */
const GAPS = { across: 32, down: 12 };

/** The map's three groups as they measure: six keys, then four and four, each under a label. */
const MAP = [
  { wide: 297, tall: 157 },
  { wide: 255, tall: 112 },
  { wide: 249, tall: 112 },
];

it("every group has a column of its own where the room holds them side by side", () => {
  assert.deepEqual(columns(MAP, 297 + 32 + 255 + 32 + 249, GAPS), [1, 1, 1]);
});

it("a room a pixel short of that holds them in two columns, the longest beside the rest", () => {
  assert.deepEqual(columns(MAP, 297 + 32 + 255 + 32 + 249 - 1, GAPS), [1, 2]);
});

it("half a window holds the map's groups in two columns", () => {
  assert.deepEqual(columns(MAP, 634, GAPS), [1, 2]);
});

it("the groups are split where the card is shortest", () => {
  const longLast = [
    { wide: 100, tall: 50 },
    { wide: 100, tall: 50 },
    { wide: 100, tall: 200 },
  ];
  assert.deepEqual(columns(longLast, 240, GAPS), [2, 1]);
});

it("a split wider than the room is passed over for a taller one that fits", () => {
  const wideMiddle = [
    { wide: 300, tall: 100 },
    { wide: 200, tall: 50 },
    { wide: 100, tall: 50 },
  ];
  assert.deepEqual(columns(wideMiddle, 532, GAPS), [1, 2], "the shorter split fits");
  assert.deepEqual(columns(wideMiddle, 531, GAPS), [2, 1], "only the taller split fits");
});

it("a split a hair shorter is passed over for the one the page's order gives first", () => {
  const nearlyEven = [
    { wide: 100, tall: 156.75 },
    { wide: 100, tall: 112 },
    { wide: 100, tall: 157.25 },
  ];
  assert.deepEqual(columns(nearlyEven, 240, GAPS), [1, 2], "half a pixel chose the split");
  const shorter = nearlyEven.map((group, at) => (at === 2 ? { ...group, tall: 159 } : group));
  assert.deepEqual(columns(shorter, 240, GAPS), [2, 1], "a split over a pixel shorter lost");
});

it("four groups stand in as many columns as fit, never out of the page's order", () => {
  const four = [
    { wide: 100, tall: 100 },
    { wide: 100, tall: 40 },
    { wide: 100, tall: 40 },
    { wide: 100, tall: 100 },
  ];
  assert.deepEqual(columns(four, 364, GAPS), [1, 2, 1]);
  assert.deepEqual(columns(four, 232, GAPS), [2, 2]);
});

it("the groups share one column once no two stand side by side", () => {
  assert.deepEqual(columns(MAP, 297 + 32 + 249 - 1, GAPS), [3]);
  assert.deepEqual(columns(MAP, 297, GAPS), [3]);
});

it("no column is said where a group is wider than the room", () => {
  assert.deepEqual(columns(MAP, 296, GAPS), []);
  assert.deepEqual(columns([{ wide: 400, tall: 100 }], 324, GAPS), []);
});

it("one group has the one column, and no groups have none", () => {
  assert.deepEqual(columns([{ wide: 264, tall: 90 }], 324, GAPS), [1]);
  assert.deepEqual(columns([], 324, GAPS), []);
});

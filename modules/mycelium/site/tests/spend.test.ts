// What the cells spent today, as the outline's Spent Today row says it. The
// words are written out whole, so an edit to any of them shows here.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { bySpend, cellSpendWords, restWords, shownAndRest } from "../spend.ts";
import type { Cell, Usage } from "../words.ts";
import { cell as waiting } from "./cell.ts";

/** A waiting cell that used what `usage` says today. */
const cell = (address: string, usage: Usage | null): Cell => waiting(address, { usage });

/** A cell that spent `usd` today, its turns unsaid. */
const spending = (address: string, usd: number | null): Cell => cell(address, { cost_today: usd });

const addresses = (cells: readonly Cell[]): readonly string[] => cells.map((s) => s.address);

it("orders the cells that spent anything, the most first", () => {
  const cells = [
    spending("A", 1.5),
    spending("B", 0),
    spending("C", null),
    spending("D", 7.25),
    spending("E", 3),
    cell("F", null),
  ];
  assert.deepEqual(
    addresses(bySpend(cells)),
    ["D", "E", "A"],
    "a cell that spent nothing, or said nothing, should be left out, and the rest most first",
  );
  assert.deepEqual(
    addresses(bySpend([spending("A", 2), spending("B", 5), spending("C", 2)])),
    ["B", "A", "C"],
    "cells that spent the same should keep the order they came in",
  );
});

it("says what one cell spent, and its turns where its session says them", () => {
  const said = [1, 3, 0].map((turns) =>
    cellSpendWords(cell("A", { cost_today: 2, turns_today: turns })),
  );
  assert.deepEqual(
    said,
    ["$2.00, 1 turn", "$2.00, 3 turns", "$2.00, 0 turns"],
    "a cell's turns should be counted in their number, none as none",
  );
  assert.deepEqual(
    [
      cellSpendWords(cell("A", { cost_today: 2, turns_today: null })),
      cellSpendWords(cell("A", { cost_today: 2 })),
    ],
    ["$2.00", "$2.00"],
    "a cell whose session says no turns, or leaves them out, should say only its spend",
  );
});

it("shows ten of a list and counts the rest", () => {
  const rows = Array.from({ length: 11 }, (_, i) => i);
  assert.deepEqual(
    shownAndRest(rows),
    [rows.slice(0, 10), [10]],
    "a list of eleven should show its first ten and count the last",
  );
  assert.deepEqual(
    shownAndRest(rows.slice(0, 10)),
    [rows.slice(0, 10), []],
    "a list of ten should show them all and count none",
  );
});

it("says what the cells past the list's end spent between them", () => {
  assert.deepEqual(
    [
      restWords([spending("A", 2)]),
      restWords([spending("A", 0.25), spending("B", 0.5)]),
      restWords([]),
    ],
    [
      "1 more cell spent $2.00 at list prices between them.",
      "2 more cells spent $0.75 at list prices between them.",
      "",
    ],
    "the rest is counted and summed, says what the sum is, and none says nothing",
  );
});

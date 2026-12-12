// The outline's drawings: a heap of squares for a part of the cloud, a machine at hand as its
// screen, a reading as a meter, cells as dots and days as bars, each drawn by class and a
// reading that wasn't read drawn hollow, never empty.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { across, bars, dots, dottedOf, HEAP_MOST, heap, heapOf, laptop, meter } from "../marks.ts";
import type { Square } from "../outline.ts";
import { all, pattern } from "./told.ts";

/** `count` squares, all of one `kind`. */
function squares(count: number, kind: Square = "lit"): Square[] {
  return Array.from({ length: count }, () => kind);
}

it("heaps a square for each machine on a flat ground, inside the drawing's room", () => {
  for (const count of [1, 15, 32, 59, 106, HEAP_MOST]) {
    const placed = heapOf(squares(count));
    assert.equal(placed.length, count, `${count} machines drew ${placed.length} squares`);
    const outside = placed.filter(
      ({ x, y, side }) => x < 0 || y < 0 || x + side > 80 || y + side > 44 || side <= 0,
    );
    assert.deepEqual(outside, [], `${count} squares ran out of the drawing's room`);
    const ground = Math.max(...placed.map(({ y }) => y));
    const onIt = placed.filter(({ y }) => y === ground).length;
    const rows = new Set(placed.map(({ y }) => Math.round(y * 100))).size;
    assert.ok(onIt >= count / rows, `${count} squares stand ${onIt} wide on the ground`);
  }
});

it("draws fifteen squares as the drawing does: six, six and three, the ground first", () => {
  const placed = heapOf(squares(15));
  const rows = new Map<number, number>();
  for (const { y } of placed) {
    rows.set(y, (rows.get(y) ?? 0) + 1);
  }
  const counted = [...rows].sort((one, other) => other[0] - one[0]).map(([, count]) => count);
  assert.deepEqual(counted, [6, 6, 3]);
  assert.equal(placed[0]?.side, 8.5, "a square of a small heap is the drawing's size");
});

it("keeps each square's kind in its place, the first on the ground", () => {
  const kinds: Square[] = ["trouble", "look", "busy", "lit", "dim", "hollow"];
  assert.deepEqual(
    heapOf(kinds).map(({ kind }) => kind),
    kinds,
  );
  const drawn = all(heap(kinds), String.raw`<rect class="(\w+)"`);
  assert.deepEqual(drawn, kinds, "a heap's markup classes each square by its kind");
});

it("lets a square stand for several machines past what a heap holds, drawn as the worst", () => {
  const many = [...squares(999, "dim"), "look" as const];
  const placed = heapOf(many);
  assert.ok(placed.length <= HEAP_MOST, `a thousand machines drew ${placed.length} squares`);
  assert.equal(placed.filter(({ kind }) => kind === "look").length, 1, "the one look was lost");
  assert.ok(
    placed.every(({ side }) => side > 1),
    "a square is too small to see",
  );
});

it("draws a machine at hand as a bar for each reading, as tall as it is in use", () => {
  const drawn = laptop({ processor: 0.25, memory: 0.5, disk: 1 }, new Map([["disk", "look"]]));
  assert.deepEqual(
    all(drawn, String.raw`class="(?:lit|look)" x="[\d.]+" y="[\d.]+" width="6" height="([\d.]+)"`),
    ["5", "10", "20"],
  );
  assert.deepEqual(all(drawn, String.raw`<rect class="(lit|look|trouble)"`), [
    "lit",
    "lit",
    "look",
  ]);
});

it("draws a reading that wasn't read hollow, never as none in use", () => {
  const unread = laptop({ processor: undefined, memory: 0.5, disk: undefined }, new Map());
  assert.equal(all(unread, String.raw`class="(unread)"`).length, 2, "a bar not read wasn't hollow");
  assert.equal(all(unread, String.raw`class="(lit)"`).length, 1);
  assert.match(meter(undefined), pattern(String.raw`class="unread"`));
  assert.doesNotMatch(
    meter(undefined),
    pattern(String.raw`class="rail"`),
    "an unread meter drew an empty rail",
  );
});

it("fills a meter as far as the share in use, in a look's tone where one names it", () => {
  assert.match(meter(0.5), pattern(String.raw`class="lit" x="0" y="1" width="30"`));
  assert.match(meter(1, "trouble"), pattern(String.raw`class="trouble" x="0" y="1" width="60"`));
  assert.match(meter(0.96, "look"), pattern(String.raw`class="look"`));
  assert.match(
    meter(0),
    pattern(String.raw`class="lit" x="0" y="1" width="1.5"`),
    "none in use still shows it was read",
  );
  assert.match(
    meter(0.2, "well"),
    pattern(String.raw`class="lit"`),
    "a reading no look names is lit",
  );
});

it("draws cells as dots, filled busy and hollow idle, sixty at most", () => {
  assert.deepEqual(dottedOf(6, 12), { busy: 6, idle: 12, each: 1 });
  const drawn = dots(2, 4);
  assert.equal(all(drawn, String.raw`<i class="(on)">`).length, 2);
  assert.equal(all(drawn, String.raw`(<i>)`).length, 4);
  const many = dottedOf(45, 100);
  assert.ok(many.busy + many.idle <= 60, `145 cells drew ${many.busy + many.idle} dots`);
  assert.equal(many.each, 3, "a dot stands for as few cells as fit");
  assert.equal(dottedOf(1, 600).busy, 1, "one busy cell among many lost its dot");
  assert.deepEqual(dottedOf(0, 0), { busy: 0, idle: 0, each: 1 });
});

it("draws a bar a day on one scale, a day with none a hollow stub", () => {
  const drawn = bars([4, 23, 0, 1]);
  assert.deepEqual(all(drawn, String.raw`<rect class="(\w+)"`), ["lit", "lit", "unread", "lit"]);
  assert.deepEqual(all(drawn, String.raw`height="([\d.]+)"`), ["3.13", "18", "1.2", "1.2"]);
  assert.match(
    drawn,
    pattern(String.raw`--days: 4`),
    "the bars' room doesn't follow how many days they draw",
  );
});

it("draws the parts across the machines as a mark each: a diamond asks, a dot is well", () => {
  const drawn = across(["look", "trouble", "well", "unread"]);
  assert.deepEqual(all(drawn, String.raw`<(?:path|circle) class="(\w+)"`), [
    "look",
    "trouble",
    "dim",
    "unread",
  ]);
  assert.equal(all(drawn, String.raw`(<path)`).length, 2);
});

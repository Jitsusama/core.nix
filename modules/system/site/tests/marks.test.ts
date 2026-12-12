// The outline's drawings: a heap of squares for a part of the cloud, a machine at hand as its
// screen, a reading as a meter, cells as dots and days as bars, each drawn by class and a
// reading that wasn't read drawn hollow, never empty; the ground just under its heap; and the
// words a drawing says made safe for markup.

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

/** A reading's words as a test gives them: its name alone. */
const named = (reading: string): string => reading;

it("draws a machine at hand as a bar for each reading, as tall as it is in use", () => {
  const shares = { processor: 0.25, memory: 0.5, disk: 1, battery: undefined };
  const drawn = laptop(shares, new Map([["disk", "look"]]), named);
  assert.deepEqual(
    all(
      drawn,
      String.raw`class="(?:lit|look)(?: near)?" x="[\d.]+" y="[\d.]+" width="6" height="([\d.]+)"`,
    ),
    ["5", "10", "20"],
  );
  assert.deepEqual(all(drawn, String.raw`<rect class="(lit|look|trouble)`), ["lit", "lit", "look"]);
});

it("draws the one of a machine's three nearest full the brightest, and says each in words", () => {
  const shares = { processor: 0.25, memory: 0.7, disk: 0.5, battery: undefined };
  const drawn = laptop(shares, new Map(), (reading) => `${reading} said`);
  assert.deepEqual(
    all(drawn, String.raw`<rect class="(lit(?: near)?)"`),
    ["lit", "lit near", "lit"],
    "the bar nearest full wasn't the one drawn brightest, so the three read alike",
  );
  assert.deepEqual(
    all(drawn, String.raw`<title>([^<]*)</title>`),
    ["processor said", "memory said", "disk said"],
    "a bar didn't say which reading it is where the pointer rests on it",
  );
  assert.match(
    meter(0.5, { near: true, said: "disk 50% full" }),
    pattern(String.raw`<title>disk 50% full</title>.*class="lit near" x="0" y="1" width="30"`),
  );
  assert.doesNotMatch(meter(0.5), pattern(String.raw`<title>|near`), "a lone meter was marked");
});

it("draws a reading that wasn't read hollow, never as none in use", () => {
  const shares = { processor: undefined, memory: 0.5, disk: undefined, battery: undefined };
  const unread = laptop(shares, new Map(), named);
  assert.equal(all(unread, String.raw`class="(unread)"`).length, 2, "a bar not read wasn't hollow");
  assert.equal(all(unread, String.raw`class="(lit near)"`).length, 1);
  assert.match(meter(undefined), pattern(String.raw`class="unread"`));
  assert.doesNotMatch(
    meter(undefined),
    pattern(String.raw`class="rail"`),
    "an unread meter drew an empty rail",
  );
});

it("fills a meter as far as the share in use, in a look's tone where one names it", () => {
  assert.match(meter(0.5), pattern(String.raw`class="lit" x="0" y="1" width="30"`));
  assert.match(
    meter(1, { tone: "trouble" }),
    pattern(String.raw`class="trouble" x="0" y="1" width="60"`),
  );
  assert.match(meter(0.96, { tone: "look" }), pattern(String.raw`class="look"`));
  assert.match(
    meter(0),
    pattern(String.raw`class="lit" x="0" y="1" width="1.5"`),
    "none in use still shows it was read",
  );
  assert.match(
    meter(0.2, { tone: "well" }),
    pattern(String.raw`class="lit"`),
    "a reading no look names is lit",
  );
});

it("stands a heap on a ground filled as far as its machines hold the cells they could", () => {
  const kinds: Square[] = ["lit", "lit", "dim"];
  assert.doesNotMatch(
    heap(kinds),
    pattern(String.raw`ground|held`),
    "a heap whose machines declare no most drew a ground",
  );
  const half = heap(kinds, 0.5, "one of the two they hold at most");
  assert.match(half, pattern(String.raw`<path class="ground" d="M1 [\d.]+H79"/>`));
  assert.match(
    half,
    pattern(String.raw`<title>one of the two they hold at most</title>`),
    "the ground doesn't say what it shows where the pointer rests on it",
  );
  assert.match(
    half,
    pattern(String.raw`<path class="held" d="M1 [\d.]+h39"/>`),
    "the ground wasn't filled as far as the cells held of those it could hold",
  );
  assert.equal(all(half, String.raw`(<rect )`).length, 3, "the ground was drawn as a square");
  assert.doesNotMatch(heap(kinds, 0), pattern(String.raw`held`), "none held drew a mark");
  assert.match(heap(kinds, 3), pattern(String.raw`class="held" d="M1 [\d.]+h78"`), "past its most");
});

it("lays the ground just under its heap, however short the heap stands", () => {
  for (const count of [1, 3, 15, 59, HEAP_MOST]) {
    const kinds = squares(count);
    const foot = Math.max(...heapOf(kinds).map(({ y, side }) => y + side));
    const drawn = heap(kinds, 0.5, "half");
    const [ground] = all(drawn, String.raw`class="ground" d="M1 ([\d.]+)H`).map(Number);
    const [held] = all(drawn, String.raw`class="held" d="M1 ([\d.]+)h`).map(Number);
    assert.ok(ground !== undefined, `a heap of ${count} drew no ground`);
    const clear = ground - foot;
    assert.ok(
      clear >= 2 && clear <= 3,
      `the ground lies ${clear.toFixed(2)} under a heap of ${count}, not just under it`,
    );
    assert.equal(held, ground, "the ground's fill is drawn off its rail");
  }
});

it("makes the words a drawing says safe, though only figures are handed it today", () => {
  const words = `<b title="x">&'`;
  const safe = "&#60;b title=&#34;x&#34;&#62;&#38;&#39;";
  for (const [drawn, what] of [
    [heap(squares(3), 0.5, words), "a heap's ground"],
    [meter(0.5, { said: words }), "a meter"],
    [
      laptop(
        { processor: 0.5, memory: 0.5, disk: 0.5, battery: undefined },
        new Map(),
        () => words,
      ),
      "a bar",
    ],
  ] as const) {
    assert.ok(drawn.includes(`<title>${safe}</title>`), `${what} wrote its words as markup`);
    assert.doesNotMatch(drawn, pattern(String.raw`<b `), `${what} let a tag through`);
  }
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

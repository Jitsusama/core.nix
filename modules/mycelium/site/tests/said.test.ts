// Which names the map says, and where each stands: beside the cell the keys
// are on, each cell that needs him or is stuck and the eight busiest others,
// a phone's three, and closer a share of the marks in view that grows with
// the view, one in four two steps in and every one only at the closest, with
// each that came closer with him; each at the nearest clear of 24 spots, a
// line's room from every other name and its start by no mark but its own;
// a quiet one with no clear spot unsaid until
// the keys are on its cell, and one that needs him stood a short way off its
// mark on a hair of a leader, or left to its ring where no such place is
// clear. What a hair may cross is hairs.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Run } from "../lines.ts";
import {
  busiest,
  chosen,
  cursorClear,
  givingWay,
  least,
  neighbours,
  place,
  placedCuts,
  tried,
} from "../said.ts";
import type { Naming } from "../spots.ts";
import { nearOf, webOf } from "../web.ts";
import { among, clearOf, DESK, HAIR_MOST, longOf, middle, naming, PHONE } from "./ground.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** `ids` in the order of their text, which is the order the realm tells its cells in. */
const inOrder = (ids: readonly string[]): string[] =>
  [...ids].sort((one, other) => (one < other ? -1 : Number(one > other)));

/** Each of `namings` placed in open ground at a desk or in `frame`, as names of one cut each. */
const placedAll = (namings: readonly Naming[], frame = DESK) =>
  placedCuts(
    namings.map((each) => [each]),
    among({ frame }),
  );

/** Heavy lines down the window, 40 px apart from 620 to 780 across: a knot of a web's middle. */
const knot: Run[] = Array.from(
  { length: 5 },
  (_, at): Run => [620 + at * 40, 200, 620 + at * 40, 800],
);

/** Heavy lines down the whole window, 40 px apart: no clear place near or far. */
const everywhere: Run[] = Array.from({ length: 36 }, (_, at): Run => [at * 40, 0, at * 40, 900]);

it("names each cell that needs him, each stuck, and the eight busiest others", () => {
  const { urgent, minor } = chosen(web, false);
  // In the order the node told them, those that need him before those stuck.
  assert.deepEqual(urgent, [...inOrder(drawn.asks), ...inOrder(drawn.stuck)]);
  assert.equal(minor.length, 8);
  assert.ok(!minor.some((id) => urgent.includes(id)), "none is named twice");
  const degrees = minor.map((id) => web.marks.get(id)?.degree ?? 0);
  assert.deepEqual(
    degrees,
    [...degrees].sort((one, other) => other - one),
    "the busiest first",
  );
  const rest = [...web.marks.values()].filter((mark) => !urgent.includes(mark.id));
  const most = Math.max(...rest.map((mark) => mark.degree));
  assert.equal(degrees[0], most, "the busiest of all the others leads them");
});

it("names two on a phone beside the cursor's own, so three in all", () => {
  const asks = inOrder(drawn.asks);
  assert.deepEqual(chosen(web, true), { urgent: asks.slice(0, 2), minor: [] });
  assert.deepEqual(
    chosen(web, true, drawn.cursor).urgent,
    asks.filter((id) => id !== drawn.cursor),
    "the cursor's own is never one of the two",
  );
});

it("names an opened cell's busiest neighbours, twelve at a desk and three on a phone", () => {
  const near = nearOf(web, drawn.cursor);
  const desk = neighbours(web, near, drawn.cursor, false);
  assert.equal(desk.length, 12);
  assert.ok(!desk.includes(drawn.cursor), "the opened cell is named by its outline");
  assert.deepEqual(neighbours(web, near, drawn.cursor, true), desk.slice(0, 3));
  assert.deepEqual(busiest(web, ["ENDED0", "nobody"]), [], "a husk has no name to say");
});

it("sets a name just right of its mark where nothing lies", () => {
  const named = place(naming("A", [700, 500]), among(), []);
  assert.deepEqual(
    [named?.x, named?.y, named?.spot],
    [710, 505, 0],
    "the first spot: the mark's radius, its clear room and four px out",
  );
  assert.deepEqual(named?.box, { x0: 710, y0: 490, x1: 810, y1: 509 });
});

it("moves a name to the spot where the least lies: off a mark, off a heavy line", () => {
  const marks = [{ at: [760, 505] as const, r: 6 }];
  const off = place(naming("A", [700, 500]), among({ marks }), []);
  assert.equal(off?.spot, 1, "a mark to its right sends it left");
  const lines: Run[] = [
    [760, 480, 760, 520],
    [640, 480, 640, 520],
  ];
  const clear = place(naming("A", [700, 500]), among({ lines }), []);
  assert.ok(clear && clear.spot >= 2, "a line either side sends it over or under");
});

it("keeps the spot a name took while it still stands clear there, and moves once it doesn't", () => {
  const marks = [{ at: [760, 505] as const, r: 6 }];
  assert.equal(place(naming("A", [700, 500]), among(), [], 5)?.spot, 5);
  assert.equal(
    place(naming("A", [700, 500]), among({ marks }), [], 0)?.spot,
    1,
    "a mark come to lie under it sends it on",
  );
  const taken = place(naming("B", [705, 505]), among(), []);
  assert.ok(taken);
  assert.notEqual(
    place(naming("A", [700, 500]), among(), [taken], 0)?.spot,
    0,
    "over another name is not: it moves",
  );
});

it("doesn't say a name with no clear spot, but always the cursor's own", () => {
  // Names stand in rows all round it, so each of its 24 spots lies over one.
  const standing = [-60, -40, -20, 0, 20, 40, 60].flatMap((dy) =>
    [-330, -220, -110, 0, 110, 220].map((dx, at) => ({
      id: `W${dy}/${at}`,
      x: 700 + dx,
      y: 500 + dy,
      box: { x0: 700 + dx, y0: 485 + dy, x1: 800 + dx, y1: 504 + dy },
      spot: 0,
    })),
  );
  assert.equal(place(naming("A", [700, 500]), among(), standing), undefined);
  const mine = place(naming("A", [700, 500], { here: true }), among(), standing);
  assert.ok(mine, "the cursor's own name is said wherever it fits the ground");
});

it("says no name under the head's words, outside the ground, or under an opened outline", () => {
  assert.equal(place(naming("A", [300, 100], { here: true }), among(), []), undefined);
  const edge = place(naming("A", [1400, 500]), among(), []);
  assert.ok(edge && edge.box.x1 <= 1414, "a name at the window's edge turns inward");
  const room = { x0: 600, y0: 300, x1: 1300, y1: 700 };
  assert.equal(place(naming("A", [900, 500], { here: true }), among({ room }), []), undefined);
});

it("gives the cursor's name room for the sprig before it and the line under it", () => {
  const plain = place(naming("A", [700, 500], { here: true }), among(), []);
  const named = place(naming("A", [700, 500], { here: true, sub: 260 }), among(), []);
  assert.ok(plain && named);
  assert.equal(plain.box.x0, plain.x - 26, "the sprig stands before its words");
  assert.equal(named.box.x1 - named.x, 260, "the line under it is wider than its name");
  assert.equal(named.box.y1 - plain.box.y1, 17, "and a line lower");
});

it("places each name clear of those before it, and leaves out what won't fit", () => {
  const namings = [naming("A", [700, 500]), naming("B", [702, 503]), naming("C", [900, 500])];
  const placed = placedAll(namings);
  assert.deepEqual(
    placed.map((each) => each.id),
    ["A", "B", "C"],
  );
  const [a, b] = placed;
  assert.ok(a && b);
  const apart =
    a.box.x1 < b.box.x0 || b.box.x1 < a.box.x0 || a.box.y1 < b.box.y0 || b.box.y1 < a.box.y0;
  assert.ok(apart, "two names of marks side by side take spots apart");
  const phone = placedAll(namings, PHONE);
  assert.deepEqual(phone, [], "none fits a phone's window from out there");
});

// A phone "names three" was held only as a most: nothing showed it ever names one.
it("names a cell on a phone beside the keys' own, where its name stands clear by its mark", () => {
  const needs = naming("A", [150, 420], { ringed: true });
  const placed = placedAll([needs, naming("B", [150, 600])], PHONE);
  assert.deepEqual(
    placed.map((each) => [each.id, each.lead]),
    [
      ["A", undefined],
      ["B", undefined],
    ],
    "one that needs him and a quiet one, each by its mark",
  );
  for (const { box } of placed) {
    assert.ok(box.x0 >= 12 - 4 && box.x1 <= 390 - 12 + 4, `inside a phone's ground: ${box.x0}`);
  }
});

it("sets the cursor's name over the standing ones, which give way and never move", () => {
  const standing = placedAll([naming("A", [700, 500]), naming("B", [700, 530])]);
  const own = naming("A", [700, 500], { here: true, sub: 200 });
  const { beside, over } = cursorClear(own, among(), standing);
  const named = beside ?? over;
  assert.ok(named);
  const hidden = givingWay(named, standing, "A");
  assert.ok(hidden.has("A"), "its own standing name gives way to it");
  const kept = standing.filter((each) => !hidden.has(each.id));
  for (const each of kept) {
    const clear =
      each.box.x1 + 19 <= named.box.x0 ||
      named.box.x1 + 19 <= each.box.x0 ||
      each.box.y1 + 19 <= named.box.y0 ||
      named.box.y1 + 19 <= each.box.y0;
    assert.ok(clear, `${each.id} is left standing under the cursor's name`);
  }
});

// Joel, 12 Dec: "text hides most of the network". A spot over a heavy line or a mark only
// cost a name a little, never its place, so each of the busiest cells' names lay across the
// dense middle they stand in, and knocked every line out under it.
it("says a quiet name only where it lies on no heavy line and over no mark", () => {
  const one: Run[] = [[760, 300, 760, 700]];
  const beside = place(naming("A", [700, 500]), among({ lines: one }), []);
  assert.ok(beside && clearOf(beside.box, one), "a line to its right sends it elsewhere");
  assert.equal(
    place(naming("A", [700, 500]), among({ lines: middle }), []),
    undefined,
    "in a dense middle it has no clear spot, and is not said",
  );
  // Marks 30 px apart across and 15 down, so every spot round it holds one.
  const crowd = Array.from({ length: 15 * 11 }, (_, at) => ({
    at: [480 + (at % 15) * 30, 425 + Math.floor(at / 15) * 15] as const,
    r: 3,
  })).filter(({ at: [x, y] }) => Math.hypot(x - 700, y - 500) > 12);
  assert.equal(place(naming("A", [700, 500]), among({ marks: crowd }), []), undefined);
  const clipped: Run[] = [[712, 480, 706, 512]];
  const off = place(naming("A", [700, 500]), among({ lines: clipped }), []);
  assert.notEqual(off?.spot, 0, "a line that only clips its corner still lies under it");
});

// On a real fleet at 1024 by 700 a name that needs him stood 350 to 450 px from its mark,
// at the far side of the web, on a hair that ran through other names.
it("stands a name that needs him a short way off its mark, on a hair of a leader, when no spot by it is clear", () => {
  const near = place(naming("A", [700, 500], { ringed: true }), among(), []);
  assert.equal(near?.lead, undefined, "one with a clear spot stands by its mark, with no leader");
  const named = place(naming("A", [700, 500], { ringed: true }), among({ lines: knot }), []);
  assert.ok(named?.lead, "it is said, off its mark");
  assert.ok(clearOf(named.box, knot), `its box, ${JSON.stringify(named.box)}, is off the web`);
  assert.ok(longOf(named.lead) <= HAIR_MOST, `its hair runs ${longOf(named.lead)} px`);
  assert.equal(
    place(naming("A", [700, 500], { ringed: true }), among({ lines: middle }), []),
    undefined,
    "in a middle 200 px to either side it has no place a hair reaches, and its ring says it",
  );
  const [from, to] = named.lead;
  const off = Math.hypot(from[0] - 700, from[1] - 500);
  assert.ok(off >= 5 && off <= 14, `the leader leaves its mark's ring, ${off} px out`);
  const reaches =
    to[0] >= named.box.x0 - 8 &&
    to[0] <= named.box.x1 + 8 &&
    to[1] >= named.box.y0 - 8 &&
    to[1] <= named.box.y1 + 8;
  assert.ok(reaches, `and ends at its name: ${to} by ${JSON.stringify(named.box)}`);
  // A window that ends just right of the knot: the name has no room there, and goes left.
  const narrow = among({ lines: knot, frame: { ...DESK, width: 840 } });
  const inside = place(naming("A", [700, 500], { ringed: true }), narrow, []);
  assert.ok(inside?.lead && clearOf(inside.box, knot));
  assert.ok(inside.box.x1 < 620, `it stands past the ground: ${JSON.stringify(inside.box)}`);
});

// A name that needs him with no clear place was laid by its mark over the least of the web:
// on a fleet at 1024 by 700 that was a name across marks and heavy lines.
it("leaves a name that needs him to its ring where nothing near is clear, at a desk as on a phone, and still says the cursor's own", () => {
  const urgent = naming("A", [700, 500], { ringed: true });
  assert.equal(place(urgent, among({ lines: everywhere }), []), undefined, "never over the web");
  const mine = place({ ...urgent, here: true }, among({ lines: everywhere }), []);
  assert.ok(mine, "the keys' own name is said wherever it fits the ground");
  assert.deepEqual([mine.lead, mine.spot < 24], [undefined, true], "by its mark");
  const small = naming("A", [195, 500], { ringed: true });
  assert.equal(place(small, among({ lines: everywhere, frame: PHONE }), []), undefined);
  const own = place({ ...small, here: true }, among({ lines: everywhere, frame: PHONE }), []);
  assert.ok(own, "and a phone says the keys' own there all the same");
});

it("tries eight quiet names at the whole web, and every one in view only at the closest", () => {
  assert.equal(tried(1, false), 8);
  assert.equal(tried(3, false, 100), 40, "three times in, two in five of a hundred in view");
  assert.equal(tried(5.9, false, 100), 98, "a hair short of the closest, not yet every one");
  assert.equal(tried(6, false), Number.POSITIVE_INFINITY);
  assert.deepEqual(
    [1, 1.5, 2.25, 3.5].map((z) => tried(z, true, 40)),
    [0, 4, 10, 20],
    "a phone names none quietly at the whole web, and closer the share a desk does",
  );
  assert.equal(tried(3, true, 40, 15), 1, "less those that need him, which are named first");
  assert.equal(tried(6, true), Number.POSITIVE_INFINITY);
});

it("names, once closer, only cells in view: each that needs him or is stuck there, then the busiest there", () => {
  const within = new Set([...web.marks.keys()].filter((_, at) => at % 3 === 0));
  const { urgent, minor } = chosen(web, false, null, { z: 1.5, within });
  const wanted = [...inOrder(drawn.asks), ...inOrder(drawn.stuck)].filter((id) => within.has(id));
  assert.deepEqual(urgent, wanted, "those out of view are left to the view that shows them");
  assert.ok(minor.every((id) => within.has(id) && !urgent.includes(id)));
  const degrees = minor.map((id) => web.marks.get(id)?.degree ?? 0);
  assert.deepEqual(
    degrees,
    [...degrees].sort((one, other) => other - one),
    "the busiest in view first",
  );
  const cells = [...within].filter((id) => web.marks.get(id)?.cell !== null);
  const near = chosen(web, false, null, { z: 3, within });
  assert.ok(
    near.urgent.length + near.minor.length < cells.length / 2,
    "three times in, under half of them",
  );
  const all = chosen(web, false, null, { z: 6, within });
  assert.equal(all.urgent.length + all.minor.length, cells.length, "at the closest, every cell");
  // Twice in is a fifth of the way to the closest: a phone names that share, as a desk does.
  const quiet = Math.max(0, Math.round(within.size / 5) - wanted.length);
  const phone = chosen(web, true, null, { z: 2, within });
  assert.deepEqual(phone.urgent, wanted.slice(0, quiet + 2));
  assert.equal(phone.minor.length, quiet);
  assert.ok(quiet > 0, "which here is more than none");
});

// One step closer a fleet's window named sixteen of the busiest beside each that needs him,
// and forty a step on, laid through the web's middle: the words overtook the marks.
it("names one mark in four of those in view two steps closer, a share that grows evenly to every one at the closest, and never fewer than the whole web's eight", () => {
  /** How many a desk names `z` times in with the first `count` marks in view, and how many quietly. */
  const named = (z: number, count: number): [number, number] => {
    const within = new Set([...web.marks.keys()].slice(0, count));
    const { urgent, minor } = chosen(web, false, null, { z, within });
    return [urgent.length + minor.length, minor.length];
  };
  assert.equal(named(1.5, 96)[1], 8, "a step in, the eight busiest as at the whole web");
  assert.equal(named(2.25, 96)[0], 24, "two steps in, one mark in four");
  assert.equal(named(3.5, 96)[0], 48, "three and a half times in, one in two");
  assert.equal(named(5, 96)[0], 77, "five times in, four in five");
  assert.equal(named(2.25, 20)[1], 8, "of twenty in view, the eight busiest as at the whole web");
});

it("keeps a name out of each corner the head is said to keep, where it is said", () => {
  const band = place(naming("A", [900, 180]), among(), []);
  assert.equal(band?.spot, 0, "a mark right of the head's words is named beside it");
  const head = [
    { x0: -120, y0: -120, x1: 1560, y1: 120 },
    { x0: -120, y0: -120, x1: 950, y1: 191 },
  ];
  const kept = place(naming("A", [900, 180]), among({ head }), []);
  assert.ok(kept, "it is still named");
  assert.ok(kept.box.x0 >= 950 || kept.box.y0 >= 191, `its name starts at ${kept.box.x0}`);
  assert.equal(place(naming("A", [900, 100]), among({ head }), []), undefined);
});

it("stands no name down where the map thins out under the foot's line", () => {
  const low = place(naming("A", [700, 836]), among(), []);
  assert.ok(low, "a mark at the ground's foot is still named");
  assert.ok(low.box.y1 <= 900 - 56 - 22, `its name's foot is at ${low.box.y1}`);
  assert.ok(
    low.spot !== 0 && low.spot !== 1,
    "over its mark, not beside it in the thinning ground",
  );
});

it("finds the cursor's name a spot clear of the web beside the names that stand, and one over them", () => {
  const own = naming("A", [700, 500], { here: true, sub: 200 });
  const nothing = cursorClear(own, among(), []);
  assert.deepEqual(nothing.beside, nothing.over, "with no name standing the two are one spot");
  assert.equal(nothing.beside?.spot, 0);
  const standing = placedAll([naming("B", [745, 500])]);
  const { beside, over } = cursorClear(own, among(), standing);
  assert.equal(over?.spot, 0, "the nearest spot clear of the web lies over the name that stands");
  assert.ok(beside && beside.spot !== 0, "and a further one stands beside it");
  const dense = cursorClear(own, among({ lines: knot }), []);
  assert.ok(dense.beside?.lead, "in a knot of lines it stands off its mark, on a hair");
  assert.ok(longOf(dense.beside.lead) <= HAIR_MOST, "a short one");
  assert.deepEqual(
    cursorClear(own, among({ lines: middle }), []),
    { beside: undefined, over: undefined },
    "and in a middle 200 px to either side no hair reaches a clear place",
  );
  const lit: Run[] = [[700, 500, 1100, 505]];
  assert.notEqual(
    cursorClear(own, among({ lit }), []).beside?.spot,
    0,
    "by its mark it keeps off its own lit ties",
  );
});

it("says a name by its mark over the least of the web where nothing is clear, a mark weighing as several lines", () => {
  const marks = [{ at: [760, 505] as const, r: 6 }];
  const lines: Run[] = [
    [640, 480, 640, 520],
    [650, 480, 650, 520],
  ];
  const own = naming("A", [700, 500], { here: true });
  assert.equal(
    least(own, among({ marks, lines }), [])?.spot,
    6,
    "up and right, where nothing lies",
  );
  // Lines every 40 px, so each spot lies over three or four: the one over the mark too is
  // passed by for one that isn't.
  const picked = least(own, among({ marks, lines: everywhere }), []);
  assert.ok(picked, "it is said by its mark");
  const [mx, my] = marks[0]?.at ?? [0, 0];
  const { box } = picked;
  const over = mx > box.x0 && mx < box.x1 && my > box.y0 && my < box.y1;
  assert.equal(over, false, "over a few lines sooner than over a mark and as many");
  const crowd = Array.from({ length: 15 * 11 }, (_, at) => ({
    at: [480 + (at % 15) * 30, 425 + Math.floor(at / 15) * 15] as const,
    r: 3,
  })).filter(({ at: [x, y] }) => Math.hypot(x - 700, y - 500) > 12);
  assert.ok(
    least(own, among({ marks: crowd }), []),
    "the cursor's own lies over marks sooner than go unsaid",
  );
});

// One layout in sixty of a fleet's realm left a name that needs him no clear place within a
// hair's reach, and it lay over a mark: a shorter cut of it had one.
it("stands a name as the longest of its cuts that is clear, and leaves it out where none is", () => {
  // A knot of lines from the window's top to its foot, in a window that ends just past it.
  const wall: Run[] = knot.map(([x]): Run => [x, 0, x, 900]);
  const narrow = among({ lines: wall, frame: { ...DESK, width: 840 } });
  const long = naming("A", [700, 500], { ringed: true, width: 600 });
  const short = { ...long, width: 150 };
  const [named] = placedCuts([[long, short]], narrow);
  assert.ok(named, "it is said");
  assert.equal(named.cut, 1, "as its shorter cut");
  assert.equal(named.box.x1 - named.box.x0, 150);
  assert.ok(clearOf(named.box, wall), "which stands clear of the web");
  const [whole] = placedCuts([[short, { ...short, width: 100 }]], narrow);
  assert.equal(whole?.cut, undefined, "a first cut that is clear is the one said");
  assert.deepEqual(
    placedCuts([[long, { ...long, width: 590 }]], narrow),
    [],
    "with no cut clear it is left to its ring, never laid over the web",
  );
  assert.deepEqual(placedCuts([[]], narrow), [], "a name of no cuts is none");
});

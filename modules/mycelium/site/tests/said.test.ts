// Which names the map says, and where each stands: beside the cell the keys
// are on, each cell that needs him or is stuck and the eight busiest others,
// a phone's three, and more of those in view the closer the view; each at
// the nearest clear of 24 spots; a quiet one with no clear spot unsaid until
// the keys are on its cell, and one that needs him stood off at the web's
// edge on a hair of a leader.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Frame } from "../layout.ts";
import type { Run } from "../lines.ts";
import {
  type Among,
  busiest,
  chosen,
  cursorClear,
  cursorOver,
  least,
  neighbours,
  place,
  placedAll,
  placedCuts,
  tried,
} from "../said.ts";
import type { Naming } from "../spots.ts";
import { nearOf, webOf } from "../web.ts";
import { realm } from "./realm.ts";

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 520, bottom: 165 },
};
const PHONE: Frame = { ...DESK, width: 390, height: 844, phone: true };

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** `ids` in the order of their text, which is the order the realm tells its cells in. */
const inOrder = (ids: readonly string[]): string[] =>
  [...ids].sort((one, other) => (one < other ? -1 : Number(one > other)));

/** A quiet name 100 px wide for a mark of radius 5 at `at`. */
const naming = (id: string, at: readonly [number, number], more: Partial<Naming> = {}): Naming => ({
  id,
  width: 100,
  at,
  r: 5,
  ringed: false,
  here: false,
  sub: 0,
  ...more,
});

/** Open ground at a desk: nothing to keep clear of but what `more` says. */
const among = (more: Partial<Among> = {}): Among => ({
  frame: DESK,
  marks: [],
  lines: [],
  room: null,
  ...more,
});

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
  const placed = placedAll(namings, among());
  assert.deepEqual(
    placed.map((each) => each.id),
    ["A", "B", "C"],
  );
  const [a, b] = placed;
  assert.ok(a && b);
  const apart =
    a.box.x1 < b.box.x0 || b.box.x1 < a.box.x0 || a.box.y1 < b.box.y0 || b.box.y1 < a.box.y0;
  assert.ok(apart, "two names of marks side by side take spots apart");
  const phone = placedAll(namings, among({ frame: PHONE }));
  assert.deepEqual(phone, [], "none fits a phone's window from out there");
});

it("sets the cursor's name over the standing ones, which give way and never move", () => {
  const standing = placedAll([naming("A", [700, 500]), naming("B", [700, 530])], among());
  const over = cursorOver(naming("A", [700, 500], { here: true, sub: 200 }), among(), standing);
  assert.ok(over.named);
  assert.ok(over.hidden.has("A"), "its own standing name gives way to it");
  const kept = standing.filter((each) => !over.hidden.has(each.id));
  for (const each of kept) {
    const clear =
      each.box.x1 + 6 <= over.named.box.x0 ||
      over.named.box.x1 + 6 <= each.box.x0 ||
      each.box.y1 + 3 <= over.named.box.y0 ||
      over.named.box.y1 + 3 <= each.box.y0;
    assert.ok(clear, `${each.id} is left standing under the cursor's name`);
  }
});

/** Heavy lines down the window, 40 px apart from 500 to 900 across: a web's dense middle. */
const middle: Run[] = Array.from(
  { length: 11 },
  (_, at): Run => [500 + at * 40, 200, 500 + at * 40, 800],
);

/** Whether `box` lies clear of every one of `lines`, each of which runs straight down. */
const clearOf = (box: { x0: number; x1: number }, lines: readonly Run[]): boolean =>
  lines.every(([x]) => box.x1 < x - 2 || box.x0 > x + 2);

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

it("stands a name that needs him at the web's edge, on a hair of a leader, when no spot by its mark is clear", () => {
  const near = place(naming("A", [700, 500], { ringed: true }), among(), []);
  assert.equal(near?.lead, undefined, "one with a clear spot stands by its mark, with no leader");
  const named = place(naming("A", [700, 500], { ringed: true }), among({ lines: middle }), []);
  assert.ok(named?.lead, "it is said, off its mark");
  assert.ok(clearOf(named.box, middle), `its box, ${JSON.stringify(named.box)}, is off the web`);
  const [from, to] = named.lead;
  const off = Math.hypot(from[0] - 700, from[1] - 500);
  assert.ok(off >= 5 && off <= 14, `the leader leaves its mark's ring, ${off} px out`);
  const reaches =
    to[0] >= named.box.x0 - 8 &&
    to[0] <= named.box.x1 + 8 &&
    to[1] >= named.box.y0 - 8 &&
    to[1] <= named.box.y1 + 8;
  assert.ok(reaches, `and ends at its name: ${to} by ${JSON.stringify(named.box)}`);
  assert.equal(
    place(naming("A", [700, 500], { ringed: true }), among({ lines: middle }), [], named.spot)
      ?.spot,
    named.spot,
    "and it keeps that spot while it stands clear",
  );
  // A window that ends just right of the middle: the name has no room there, and goes left.
  const narrow = among({ lines: middle, frame: { ...DESK, width: 960 } });
  const inside = place(naming("A", [700, 500], { ringed: true }), narrow, []);
  assert.ok(inside?.lead && clearOf(inside.box, middle));
  assert.ok(inside.box.x1 < 500, `it stands past the ground: ${JSON.stringify(inside.box)}`);
});

it("still says a name that needs him where nothing near or far is clear, by its mark", () => {
  const everywhere: Run[] = Array.from({ length: 36 }, (_, at): Run => [at * 40, 0, at * 40, 900]);
  const named = place(naming("A", [700, 500], { ringed: true }), among({ lines: everywhere }), []);
  assert.ok(named, "it is always said");
  assert.equal(named.lead, undefined);
  assert.ok(named.spot < 24, "at one of the spots round its mark");
  const crowded = place(naming("A", [700, 500], { ringed: true }), among({ lines: everywhere }), [
    named,
  ]);
  assert.ok(crowded === undefined || crowded.spot !== named.spot, "and never over another name");
});

it("tries eight quiet names at the whole web and more the closer, every one in view from three times in", () => {
  assert.deepEqual(
    [1, 1.5, 2, 2.25].map((z) => tried(z, false)),
    [8, 16, 32, 45],
  );
  assert.equal(tried(3, false), Number.POSITIVE_INFINITY);
  assert.equal(tried(6, false), Number.POSITIVE_INFINITY);
  assert.deepEqual(
    [1, 1.5, 2].map((z) => tried(z, true)),
    [0, 2, 6],
    "a phone names two more for each it named a step out",
  );
  assert.equal(tried(3, true), Number.POSITIVE_INFINITY);
});

it("names, once closer, only cells in view: each that needs him or is stuck there, then the busiest there", () => {
  const within = new Set([...web.marks.keys()].filter((_, at) => at % 3 === 0));
  const { urgent, minor } = chosen(web, false, null, { z: 1.5, within });
  const wanted = [...inOrder(drawn.asks), ...inOrder(drawn.stuck)].filter((id) => within.has(id));
  assert.deepEqual(urgent, wanted, "those out of view are left to the view that shows them");
  assert.equal(minor.length, 16);
  assert.ok(minor.every((id) => within.has(id) && !urgent.includes(id)));
  const degrees = minor.map((id) => web.marks.get(id)?.degree ?? 0);
  assert.deepEqual(
    degrees,
    [...degrees].sort((one, other) => other - one),
    "the busiest in view first",
  );
  const all = chosen(web, false, null, { z: 3, within });
  const cells = [...within].filter((id) => web.marks.get(id)?.cell !== null);
  assert.equal(all.urgent.length + all.minor.length, cells.length, "three times in, every cell");
  const phone = chosen(web, true, null, { z: 2, within });
  assert.deepEqual(phone.urgent, wanted.slice(0, 8));
  assert.equal(phone.minor.length, 6);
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

it("leaves a name that needs him unsaid on a phone with no clear spot, where a desk says it by its mark", () => {
  const everywhere: Run[] = Array.from({ length: 36 }, (_, at): Run => [at * 40, 0, at * 40, 900]);
  const urgent = naming("A", [195, 500], { ringed: true });
  assert.equal(place(urgent, among({ lines: everywhere, frame: PHONE }), []), undefined);
  const own = place({ ...urgent, here: true }, among({ lines: everywhere, frame: PHONE }), []);
  assert.ok(own, "the cursor's own is said there all the same");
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
  const standing = placedAll([naming("B", [745, 500])], among());
  const { beside, over } = cursorClear(own, among(), standing);
  assert.equal(over?.spot, 0, "the nearest spot clear of the web lies over the name that stands");
  assert.ok(beside && beside.spot !== 0, "and a further one stands beside it");
  const dense = cursorClear(own, among({ lines: middle }), []);
  assert.ok(dense.beside?.lead, "in a dense middle it stands off its mark, on a hair");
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
  const everywhere: Run[] = Array.from({ length: 36 }, (_, at): Run => [at * 40, 0, at * 40, 900]);
  const picked = least(own, among({ marks, lines: everywhere }), []);
  assert.ok(picked, "it is said by its mark");
  const [mx, my] = marks[0]?.at ?? [0, 0];
  const { box } = picked;
  const over = mx > box.x0 && mx < box.x1 && my > box.y0 && my < box.y1;
  assert.equal(over, false, "over a few lines sooner than over a mark and as many");
  const boxed = least(naming("A", [700, 500], { ringed: true }), among({ marks, lines }), []);
  assert.ok(boxed, "one that needs him is said so too");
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
it("stands a name as the longest of its cuts that is clear, and by its mark as its longest where none is", () => {
  // A dense middle from the window's top to its foot, in a window that ends just past it.
  const wall: Run[] = middle.map(([x]): Run => [x, 0, x, 900]);
  const narrow = among({ lines: wall, frame: { ...DESK, width: 960 } });
  const long = naming("A", [700, 500], { ringed: true, width: 480 });
  const short = { ...long, width: 150 };
  const [named] = placedCuts([[long, short]], narrow);
  assert.ok(named, "it is said");
  assert.equal(named.cut, 1, "as its shorter cut");
  assert.equal(named.box.x1 - named.box.x0, 150);
  assert.ok(clearOf(named.box, wall), "which stands clear of the web");
  const [whole] = placedCuts([[short, { ...short, width: 100 }]], narrow);
  assert.equal(whole?.cut, undefined, "a first cut that is clear is the one said");
  const [stuck] = placedCuts([[long, { ...long, width: 470 }]], narrow);
  assert.ok(stuck, "with no cut clear it is said all the same");
  assert.deepEqual(
    [stuck.cut, stuck.lead, stuck.box.x1 - stuck.box.x0],
    [undefined, undefined, 480],
  );
  assert.deepEqual(placedCuts([[]], narrow), [], "a name of no cuts is none");
});

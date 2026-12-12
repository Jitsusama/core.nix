// Which names the map says, and where each stands: beside the cell the keys
// are on, each cell that needs him or is stuck and the eight busiest others,
// a phone's three; each at the least-cost of 24 spots; and one with no clear
// spot unsaid until the keys are on its cell.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Frame } from "../layout.ts";
import {
  type Among,
  busiest,
  chosen,
  cursorOver,
  type Naming,
  neighbours,
  place,
  placedAll,
} from "../said.ts";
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

/** A name 100 px wide for a mark of radius 5 at `at`. */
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
  samples: [],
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
  const marks = [{ at: [760, 505] as const, r: 6, own: 6 }];
  const off = place(naming("A", [700, 500]), among({ marks }), []);
  assert.equal(off?.spot, 1, "a mark to its right sends it left");
  const samples = [
    [760, 500],
    [640, 500],
  ] as const;
  const clear = place(naming("A", [700, 500]), among({ samples }), []);
  assert.ok(clear && clear.spot >= 2, "a line either side sends it over or under");
});

it("keeps the spot a name took while it still stands clear there", () => {
  const marks = [{ at: [760, 505] as const, r: 6, own: 6 }];
  assert.equal(place(naming("A", [700, 500]), among(), [], 5)?.spot, 5);
  assert.equal(
    place(naming("A", [700, 500]), among({ marks }), [], 0)?.spot,
    0,
    "over a mark is still clear enough to stay",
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

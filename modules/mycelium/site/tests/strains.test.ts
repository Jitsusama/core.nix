// A cell overloaded, as the ties say what each end sent the other in the
// last hour: put sixty or more by five cells or more, no one sender counted
// past twelve, and four times what the median other cell was put; never by
// four cells however many they sent, nor where every cell is as busy, and a
// tie that says no count reads as none. An overloaded living cell says so
// to a screen reader and opened, and wears two ember chevrons on each tie
// that put it something, pointing at it, clear of the ring of a question
// waiting, none on a tie too short to hold them, faint where its tie
// stepped back, and none crowding a busier or lit sender's round the cell.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now, Tie } from "../model.ts";
import { openedOf } from "../opened.ts";
import { BARB_TURN, barbsOf, strainsOf } from "../strains.ts";
import { webOf } from "../web.ts";
import { described } from "../words.ts";
import { AT, reading } from "./reading.ts";

/** A tie between `ends`, with what each sent the other in the last hour. */
const tie = (ends: readonly [string, string], hour: unknown): Tie => ({
  ends: [...ends],
  at: AT,
  hour,
  today: [0, 0],
  strength: 0.5,
});

/** Ties from each of `senders` into `on`, each sending `sent` this hour, and nothing back. */
const into = (on: string, senders: readonly string[], sent: number): Tie[] =>
  senders.map((from) => tie([from, on], [sent, 0]));

const FIVE = ["TERN01", "TERN02", "TERN03", "TERN04", "TERN05"];

it("reads a cell put sixty by five cells, four times the median, as overloaded", () => {
  const ties = [...into("SKIFF1", FIVE, 15), tie(["TERN01", "TERN02"], [1, 2])];
  assert.deepEqual(strainsOf(ties), new Map([["SKIFF1", { heard: 75, by: 5 }]]));
});

it("reads the far end of a tie by its second count", () => {
  const ties = FIVE.map((from) => tie(["SKIFF1", from], [0, 12]));
  assert.deepEqual([...strainsOf(ties).keys()], ["SKIFF1"]);
});

it("never reads a cell overloaded by four cells, however many they sent", () => {
  assert.equal(strainsOf(into("SKIFF1", FIVE.slice(0, 4), 40)).size, 0);
});

it("counts no sender past twelve toward the bar", () => {
  const one = [tie(["TERN01", "SKIFF1"], [100, 0]), ...into("SKIFF1", FIVE.slice(1), 3)];
  assert.equal(strainsOf(one).size, 0, "a hundred from one and twelve from four come to 24");
});

it("reads no cell overloaded where the median other is as busy", () => {
  const busy = [...into("SKIFF1", FIVE, 12), ...into("GULL03", FIVE, 3)];
  assert.equal(strainsOf(busy).size, 1, "GULL03's fifteen is a quarter of sixty");
  const busier = [...busy, ...into("SKUA02", FIVE, 4), ...into("WREN01", FIVE, 4)];
  assert.equal(strainsOf(busier).size, 0, "with a median of twenty, sixty is not four times");
});

it("weighs only a living cell, against the other living cells", () => {
  const ties = [...into("SKIFF1", FIVE, 12), ...into("GONE09", FIVE, 15)];
  assert.equal(strainsOf(ties).size, 0, "GONE09's 75 sets the bar past SKIFF1's sixty");
  const living = (id: string): boolean => id !== "GONE09";
  assert.deepEqual([...strainsOf(ties, living).keys()], ["SKIFF1"], "one that ended sets none");
});

it("reads a tie that says no count, or a bad one, as none", () => {
  for (const hour of [undefined, null, "many", [Number.NaN, 0], [-20, 0], [12]]) {
    const ties = [...into("SKIFF1", FIVE.slice(0, 4), 12), tie(["TERN05", "SKIFF1"], hour)];
    assert.equal(strainsOf(ties).size, 0, `an hour of ${JSON.stringify(hour)} counts none`);
  }
});

/** The web of SKIFF1 put upon by five cells, one of which sent nothing, and a husk's. */
function strained() {
  const names = ["SKIFF1", ...FIVE, "TERN06"];
  const web = webOf(
    reading({
      cells: names.map((name) => ({ name, title: name, machine: "kestrel", type: "session" })),
      ties: [
        ...into("SKIFF1", FIVE, 15),
        tie(["TERN06", "SKIFF1"], [0, 3]),
        ...into("GONE09", FIVE, 15),
      ] as Now["ties"],
      made: [{ by: "GONE09", cell: "TERN06" }],
    }),
  );
  assert.ok(web);
  return web;
}

it("marks a living cell overloaded, and says so to a screen reader and opened", () => {
  const web = strained();
  const mark = web.marks.get("SKIFF1");
  assert.deepEqual(mark?.strained, { heard: 75, by: 5 });
  assert.equal(web.marks.get("GONE09")?.strained, undefined, "a husk takes nothing");
  assert.ok(mark);
  const said = "overloaded by 75 messages from 5 cells this hour";
  assert.ok(described(mark).endsWith(`, ${said}`), described(mark));
  assert.deepEqual(openedOf(web, "SKIFF1")?.facts.slice(0, 1), [said]);
});

/** Where each mark falls: SKIFF1 in the middle, its senders around it, one close by. */
const shown = new Map([
  ["SKIFF1", { x: 0, y: 0, r: 6 }],
  ["TERN01", { x: 100, y: 0, r: 3 }],
  ["TERN02", { x: 0, y: -80, r: 3 }],
  ["TERN03", { x: 20, y: 20, r: 3 }],
]);
const none = { phone: false, recedes: () => false };
const overloaded = (id: string): boolean => id === "SKIFF1";

it("puts two chevrons on a tie that put the cell something, pointing at it, past its ring", () => {
  const barbs = barbsOf([tie(["TERN01", "SKIFF1"], [12, 0])], overloaded, shown, none);
  assert.deepEqual(
    barbs.map((barb) => [barb.tip, barb.toward]),
    [
      [
        [22, 0],
        [-1, -0],
      ],
      [
        [28, 0],
        [-1, -0],
      ],
    ],
    "16 and 22 px past a mark of 6, clear of a ring whose edge reaches 18.8",
  );
  const above = barbsOf([tie(["SKIFF1", "TERN02"], [0, 4])], overloaded, shown, none);
  assert.deepEqual(above[0]?.tip.map(Math.round), [0, -22], "a tie's far end is read too");
});

it("puts none on a tie that sent nothing this hour, into a cell not overloaded, or too short", () => {
  const quiet = barbsOf([tie(["TERN01", "SKIFF1"], [0, 9])], overloaded, shown, none);
  assert.deepEqual(quiet, [], "SKIFF1 sent to TERN01, and TERN01 is not overloaded");
  const close = barbsOf([tie(["TERN03", "SKIFF1"], [9, 0])], overloaded, shown, none);
  assert.deepEqual(close, [], "28 px apart is too close to hold them clear of either mark");
  const unseen = barbsOf([tie(["GULL03", "SKIFF1"], [9, 0])], overloaded, shown, none);
  assert.deepEqual(unseen, [], "nor from a mark not shown");
});

it("draws chevrons smaller on a phone, and faint where their tie stepped back", () => {
  const ties = [tie(["TERN01", "SKIFF1"], [12, 0])];
  const [phone] = barbsOf(ties, overloaded, shown, { phone: true, recedes: () => false });
  assert.deepEqual([phone?.tip, phone?.arm, phone?.width], [[18, 0], 4, 1.2]);
  const [back] = barbsOf(ties, overloaded, shown, { phone: false, recedes: () => true });
  assert.equal(back?.alpha, 0.22);
});

it("draws a chevron wide enough to read as one, and a tie's two clear of each other", () => {
  const ties = [tie(["TERN01", "SKIFF1"], [12, 0])];
  for (const phone of [false, true]) {
    const [near, far] = barbsOf(ties, overloaded, shown, { phone, recedes: () => false });
    assert.ok(near && far);
    const across = 2 * near.arm * Math.sin(BARB_TURN);
    assert.ok(across > 4.5, `${across} px across reads as a dot, not a chevron`);
    const deep = near.arm * Math.cos(BARB_TURN) + near.width;
    const step = Math.hypot(far.tip[0] - near.tip[0], far.tip[1] - near.tip[1]);
    assert.ok(step > deep, `two chevrons ${step} px apart, each ${deep} deep, blot into one`);
  }
});

/** SKIFF1 in the middle, three senders side by side on its right, and one above. */
const crowded = new Map([
  ["SKIFF1", { x: 0, y: 0, r: 6 }],
  ["WREN01", { x: 100, y: -2, r: 3 }],
  ["WREN02", { x: 100, y: 0, r: 3 }],
  ["WREN03", { x: 100, y: 2, r: 3 }],
  ["TERN02", { x: 0, y: -80, r: 3 }],
]);

it("leaves out a tie's chevrons that would crowd a busier sender's round the cell", () => {
  const ties = [
    tie(["WREN01", "SKIFF1"], [3, 0]),
    tie(["WREN02", "SKIFF1"], [12, 0]),
    tie(["WREN03", "SKIFF1"], [5, 0]),
    tie(["TERN02", "SKIFF1"], [1, 0]),
  ];
  const tips = barbsOf(ties, overloaded, crowded, none).map(({ tip }) => tip.map(Math.round));
  assert.deepEqual(
    tips,
    [
      [22, 0],
      [28, 0],
      [0, -22],
      [0, -28],
    ],
    "the busiest of three side by side stands, and the one above, however quiet",
  );
});

it("keeps a lit tie's chevrons before a busier one's that stepped back", () => {
  const ties = [tie(["WREN02", "SKIFF1"], [12, 0]), tie(["WREN03", "SKIFF1"], [2, 0])];
  const recedes = (a: string): boolean => a === "WREN02";
  const barbs = barbsOf(ties, overloaded, crowded, { phone: false, recedes });
  assert.deepEqual(
    barbs.map(({ tip, alpha }) => [tip.map(Math.round), alpha]),
    [
      [[22, 0], 1],
      [[28, 1], 1],
    ],
    "WREN03's two, a little below its middle,, lit, and none of WREN02's faint ones over them",
  );
});

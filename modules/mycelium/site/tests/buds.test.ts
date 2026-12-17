// A bud on a cell just made: on a cell that began less than ten minutes
// before the reading, receptors too, and on no husk, no cell out of reach
// and none that began earlier; one that says it began a little ahead of
// the reading's clock is budded, one far ahead is not. The page draws
// again as the first bud falls; a bud grows from a mark's edge to a round
// tip clear of every ring, as long on a small mark as on a large one; and
// a budded cell says it was just made, to a screen reader and opened,
// where no line says who made it already.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { BUD_MS, budded, budOf, budsFallOf } from "../buds.ts";
import { expiryOf } from "../model.ts";
import { openedOf } from "../opened.ts";
import { webOf } from "../web.ts";
import { described } from "../words.ts";
import { AT, reading } from "./reading.ts";

const MINUTE_MS = 60_000;

/** The time `minutes` before the reading's, or after it where they are fewer than none. */
const before = (minutes: number): string =>
  new Date(Date.parse(AT) - minutes * MINUTE_MS).toISOString();

it("buds a cell for the ten minutes after it began, and for no clock far ahead", () => {
  assert.equal(budded(before(0), AT), true, "one that begins as the page reads");
  assert.equal(budded(before(9.9), AT), true, "one nearly ten minutes old");
  assert.equal(budded(before(10), AT), false, "one ten minutes old is no longer just made");
  assert.equal(budded(before(120), AT), false, "nor one two hours old");
  assert.equal(budded(before(-0.5), AT), true, "a clock a little ahead is still read");
  assert.equal(budded(before(-5), AT), false, "one far ahead would outstay its ten minutes");
  assert.equal(budded(null, AT), false, "one that says nothing of when it began");
  assert.equal(budded("then", AT), false, "nor one that says no time");
});

it("draws again as the first bud falls, with nothing else moving", () => {
  const cells = [
    { name: "TERN01", since: before(3) },
    { name: "SKUA02", since: before(8) },
    { name: "GULL03", since: before(60) },
  ];
  const falls = Date.parse(before(8)) + BUD_MS;
  assert.equal(budsFallOf(cells, AT), falls);
  assert.equal(expiryOf(reading({ cells })), falls);
  assert.equal(budsFallOf(cells.slice(2), AT), undefined, "with no bud, nothing falls");
  assert.equal(expiryOf(reading({ cells: cells.slice(2) })), undefined);
});

/** The web of a cell just made, one long made, a receptor just made, and a husk. */
function small(made: readonly { by: string; cell: string }[] = []) {
  const web = webOf(
    reading({
      cells: [
        { name: "TERN01", since: before(4) },
        { name: "SKUA02", since: before(90) },
        { name: "HEARS1", since: before(2), type: "receptor" },
        { name: "FAR777", since: before(2), standing: "unreachable" },
      ].map((cell) => ({ title: cell.name, machine: "kestrel", type: "session", ...cell })),
      made: [{ by: "GONE09", cell: "SKUA02" }, ...made],
    }),
  );
  assert.ok(web);
  return web;
}

it("buds a living cell on the map just made, a receptor too, and no other", () => {
  const web = small();
  assert.equal(web.marks.get("TERN01")?.budded, true);
  assert.equal(web.marks.get("HEARS1")?.budded, true, "a receptor just made is new too");
  assert.equal(web.marks.get("SKUA02")?.budded, undefined, "one made long ago has none");
  assert.equal(web.marks.get("GONE09")?.budded, undefined, "a husk is gone");
  assert.equal(web.marks.get("FAR777")?.drawn, "unreached");
  assert.equal(web.marks.get("FAR777")?.budded, undefined, "of one out of reach, none is known");
});

it("says to a screen reader that a cell was just made", () => {
  const web = small();
  const said = (id: string): string => {
    const mark = web.marks.get(id);
    assert.ok(mark);
    return described(mark);
  };
  assert.equal(said("TERN01"), "TERN01, waiting, talks with no one, just made");
  assert.equal(said("SKUA02"), "SKUA02, waiting, talks with no one");
});

it("opens to that it was just made, and how long ago, where no line names its maker", () => {
  assert.deepEqual(openedOf(small(), "TERN01")?.facts, ["just made, 4m ago"]);
  assert.equal(openedOf(small(), "HEARS1")?.facts[0], "just made, 2m ago");
  const made = openedOf(small([{ by: "SKUA02", cell: "TERN01" }]), "TERN01");
  assert.deepEqual(made?.facts, [], "its maker's line says when already");
  assert.equal(made?.asides[0]?.rest, "4m ago");
});

/** A bud's hypha and its tip as numbers: where it starts, and its tip's middle and size. */
function shapeOf(r: number): { start: number; tip: [number, number]; size: number } {
  const { stem, tip } = budOf(r);
  const numbers = (d: string): number[] => d.match(/-?\d+(\.\d+)?/gu)?.map(Number) ?? [];
  const [x0, y0, , , x1, y1] = numbers(stem);
  const [left, , size] = numbers(tip);
  assert.ok(x0 !== undefined && y0 !== undefined && x1 !== undefined && y1 !== undefined);
  assert.ok(left !== undefined && size !== undefined);
  assert.ok(Math.abs(left + size - x1) < 0.02, "its tip rounds the hypha's end");
  return { start: Math.hypot(x0, y0), tip: [x1, y1], size };
}

it("grows a bud from a mark's edge, down and right, to a round tip past every ring", () => {
  const ring = 7.6;
  const reaches: number[] = [];
  for (const r of [1.5, 4, 9, 20]) {
    const { start, tip, size } = shapeOf(r);
    const [x, y] = tip;
    assert.ok(Math.abs(start - r) < 0.02, `a bud on a mark of ${r} starts at its edge`);
    assert.ok(x > 0 && y > 0, "it grows down and to the right, away from a cap");
    assert.ok(Math.hypot(x, y) - size > r + ring, `its tip is clear of a mark of ${r}'s rings`);
    reaches.push(Math.hypot(x, y) - r);
  }
  assert.ok(Math.max(...reaches) - Math.min(...reaches) < 0.02, "as long on every mark");
});

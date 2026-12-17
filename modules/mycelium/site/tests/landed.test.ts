// The work each cell landed, as the node tells it (its `landing` kind), and
// what the map makes of it: one count for each cell that landed some on the
// reading's own day, with when the last landed, the latest first; kept only
// on a living cell on the map; a cap above its mark, clear of every ring;
// and the words a cell says of it, to a screen reader and opened.
//
// Each time is said a few minutes either side of the reading's, or a day
// before it, so the day it falls on is the reading's, or not, in any zone
// the tests run in.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { capOf, dayEndOf, type Landing, landingsOf } from "../landed.ts";
import { expiryOf } from "../model.ts";
import { openedOf } from "../opened.ts";
import { webOf } from "../web.ts";
import { clock } from "../when.ts";
import { described } from "../words.ts";
import { AT, reading } from "./reading.ts";

/** A watch told `records` of the `landing` kind, cut to when and by whom as the map asks. */
function told(records: readonly Record<string, unknown>[]): Held {
  const held = new Held();
  held.took({
    records: records.map((each, at) => ({ key: `landing:${at}`, kind: "landing", ...each })),
  });
  return held;
}

const MINUTE_MS = 60_000;

/** The time `minutes` before the reading's, or after it where they are fewer than none. */
const before = (minutes: number): string =>
  new Date(Date.parse(AT) - minutes * MINUTE_MS).toISOString();

it("reads none while the node tells nothing of them, as an older node doesn't", () => {
  assert.equal(landingsOf(undefined, AT), null);
  assert.deepEqual(landingsOf(told([]), AT), []);
});

it("counts each cell's landings today, with the last, the cell that landed latest first", () => {
  const landed = landingsOf(
    told([
      { address: "TERN01", at: before(9) },
      { address: "SKUA02", at: before(2) },
      { address: "TERN01", at: before(4) },
      { address: "TERN01", at: before(7) },
    ]),
    AT,
  );
  assert.deepEqual(landed, [
    { address: "SKUA02", count: 1, last: before(2) },
    { address: "TERN01", count: 3, last: before(4) },
  ]);
});

it("counts none landed on another day, ahead of the reading, or naming no cell or time", () => {
  const landed = landingsOf(
    told([
      { address: "TERN01", at: before(25 * 60) },
      { address: "TERN01", at: before(-3) },
      { address: "", at: before(3) },
      { at: before(3) },
      { address: "SKUA02" },
      { address: "GULL03", at: before(3) },
    ]),
    AT,
  );
  assert.deepEqual(landed, [{ address: "GULL03", count: 1, last: before(3) }]);
});

it("draws again as the day its caps were drawn for ends, with nothing else moving", () => {
  const end = new Date(dayEndOf(AT));
  assert.deepEqual(
    [end.getHours(), end.getMinutes(), end.getSeconds(), end.getMilliseconds()],
    [0, 0, 0, 0],
    "a day ends at the reader's midnight",
  );
  assert.equal(end.getTime() - Date.parse(AT) <= 24 * 60 * MINUTE_MS, true, "the next one");
  assert.equal(end.getTime() > Date.parse(AT), true, "and not one gone");
  const landed = [{ address: "TERN01", count: 1, last: before(4) }];
  assert.equal(expiryOf(reading({ landed })), end.getTime());
  assert.equal(expiryOf(reading({ landed: [] })), undefined, "with no cap, nothing ends");
  assert.equal(expiryOf(reading({ landed: null })), undefined, "nor while none is told");
});

/** The web of two cells, a receptor and a husk TERN01 made, `landed` on them. */
function small(landed: readonly Landing[]) {
  const web = webOf(
    reading({
      cells: ["TERN01", "SKUA02", "HEARS1"].map((name) => ({
        name,
        title: name,
        machine: "kestrel",
        type: name === "HEARS1" ? "receptor" : "session",
      })),
      made: [{ by: "GONE09", cell: "TERN01" }],
      landed,
    }),
  );
  assert.ok(web);
  return web;
}

/** That `address` landed `count` changes, the last `minutes` before the reading. */
const landing = (address: string, count: number, minutes: number): Landing => ({
  address,
  count,
  last: before(minutes),
});

it("keeps a cap only on a living cell on the map", () => {
  const web = small([
    landing("TERN01", 3, 4),
    landing("HEARS1", 1, 2),
    landing("GONE09", 1, 2),
    landing("FAR777", 1, 2),
  ]);
  assert.deepEqual(web.marks.get("TERN01")?.landed, { count: 3, last: before(4) });
  assert.equal(web.marks.get("SKUA02")?.landed, undefined, "a cell that landed nothing has none");
  assert.equal(web.marks.get("HEARS1")?.landed, undefined, "a receptor lands nothing");
  assert.equal(web.marks.get("GONE09")?.landed, undefined, "a husk is gone");
  assert.equal(web.marks.has("FAR777"), false, "a cell the map doesn't hold isn't drawn for it");
});

it("says to a screen reader how many changes a cell landed today", () => {
  const web = small([landing("TERN01", 3, 4), landing("SKUA02", 1, 2)]);
  const said = (id: string): string => {
    const mark = web.marks.get(id);
    assert.ok(mark);
    return described(mark);
  };
  assert.equal(said("TERN01"), "TERN01, waiting, talks with no one, landed 3 changes today");
  assert.equal(said("SKUA02"), "SKUA02, waiting, talks with no one, landed 1 change today");
});

it("opens to how many it landed today and when the last did, first among its facts", () => {
  const web = small([landing("TERN01", 3, 4), landing("SKUA02", 1, 2)]);
  const [tern, skua] = [openedOf(web, "TERN01"), openedOf(web, "SKUA02")];
  assert.equal(tern?.facts[0], `landed 3 changes today, the last at ${clock(before(4), false)}`);
  assert.equal(skua?.facts[0], `landed 1 change today, at ${clock(before(2), false)}`);
  assert.deepEqual(openedOf(small([]), "TERN01")?.facts, [], "one that landed none says none");
});

/** The cap's dome as numbers: its left, its right, its base and its top, from its path. */
function domeOf(d: string): { left: number; right: number; base: number; top: number } {
  const numbers = d.match(/-?\d+(\.\d+)?/gu)?.map(Number) ?? [];
  const [left, base, , rise, , , , right] = numbers;
  assert.ok(left !== undefined && base !== undefined && rise !== undefined && right !== undefined);
  return { left, right, base, top: base - rise };
}

it("draws a cap as a low dome above a mark, clear of its rings, as wide as it is large", () => {
  const ring = 5;
  for (const r of [1.5, 4, 9, 20]) {
    const { left, right, base, top } = domeOf(capOf(r, ring).d);
    assert.equal(left, -right, `a cap on a mark of ${r} stands over its middle`);
    assert.ok(base < -(r + ring), `a cap on a mark of ${r} stands clear of its rings`);
    assert.ok(top < base, "a cap's dome rises away from its mark");
    assert.ok(right - left >= 7 && right - left <= 16, "a cap is never lost, nor a canopy");
  }
  const [narrow, wide] = [domeOf(capOf(4, ring).d), domeOf(capOf(9, ring).d)];
  assert.ok(wide.right > narrow.right, "a larger mark wears a wider cap");
});

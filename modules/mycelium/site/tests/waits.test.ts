// The questions waiting between cells, as the node tells them (its
// `unanswered` kind), and what the map makes of them: one for each pair of
// who asked and who owes, the oldest first; kept only between two living
// cells on the map; a ring on the line between the two at the end of the
// cell that owes, stepping back with the rest while another cell is open;
// and the words a cell says of them, to a screen reader and opened.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { laidOut } from "../layout.ts";
import type { Frame } from "../layout.ts";
import { openedOf } from "../opened.ts";
import { linesOf, type Scene, shownOf } from "../scene.ts";
import { viewOf, WHOLE } from "../view.ts";
import { ringAt, type Wait, waitsOf } from "../waits.ts";
import { bodiesOf, springsOf, webOf } from "../web.ts";
import { described } from "../words.ts";
import { AT, reading } from "./reading.ts";
import { realm } from "./realm.ts";

/** A watch told `records` of the `unanswered` kind whole. */
function told(records: readonly Record<string, unknown>[]): Held {
  const held = new Held();
  held.took({
    records: records.map((each, at) => ({ key: `unanswered:${at}`, kind: "unanswered", ...each })),
  });
  return held;
}

/** A question as the node tells one: from `from`, waiting on `on`, since `since`. */
const question = (from: string, on: readonly string[], since: string) => ({
  from,
  waiting_on: on,
  since,
  intent: "question",
});

it("reads none while the node tells nothing of them, as an older node doesn't", () => {
  assert.equal(waitsOf(undefined), null);
  assert.deepEqual(waitsOf(told([])), []);
});

it("reads one wait for each pair of who asked and who owes, at its oldest, the oldest first", () => {
  const waits = waitsOf(
    told([
      question("TERN01", ["SKUA02"], "2026-12-12T00:09:00Z"),
      question("TERN01", ["SKUA02"], "2026-12-12T00:02:00Z"),
      question("GULL03", ["SKUA02", "TERN01"], "2026-12-12T00:05:00Z"),
    ]),
  );
  assert.deepEqual(waits, [
    { from: "TERN01", on: "SKUA02", since: "2026-12-12T00:02:00Z", count: 2 },
    { from: "GULL03", on: "SKUA02", since: "2026-12-12T00:05:00Z", count: 1 },
    { from: "GULL03", on: "TERN01", since: "2026-12-12T00:05:00Z", count: 1 },
  ]);
});

it("reads no hold, no question put to the one that asked it and none missing its ends", () => {
  const waits = waitsOf(
    told([
      { ...question("TERN01", ["SKUA02"], "2026-12-12T00:02:00Z"), intent: "hold" },
      question("TERN01", ["TERN01"], "2026-12-12T00:02:00Z"),
      { waiting_on: ["SKUA02"], since: "2026-12-12T00:02:00Z", intent: "question" },
      { from: "TERN01", waiting_on: ["SKUA02"], intent: "question" },
      question("TERN01", [], "2026-12-12T00:02:00Z"),
    ]),
  );
  assert.deepEqual(waits, []);
});

/** A wait from `from` on `on`, asked at three minutes past midnight. */
const wait = (from: string, on: string): Wait => ({
  from,
  on,
  since: "2026-12-12T00:03:00Z",
  count: 1,
});

/** The web of three cells and a receptor, `waits` between them. */
function small(waits: readonly Wait[]) {
  const web = webOf(
    reading({
      cells: ["TERN01", "SKUA02", "GULL03", "HEARS1"].map((name) => ({
        name,
        title: name,
        machine: "kestrel",
        type: name === "HEARS1" ? "receptor" : "session",
      })),
      waits,
    }),
  );
  assert.ok(web);
  return web;
}

it("keeps a wait only between two living cells on the map, and counts each cell's", () => {
  const web = small([
    wait("TERN01", "SKUA02"),
    wait("GULL03", "SKUA02"),
    wait("SKUA02", "HEARS1"),
    wait("GONE09", "TERN01"),
  ]);
  assert.deepEqual(
    web.waits.map((each) => [each.from, each.on]),
    [
      ["TERN01", "SKUA02"],
      ["GULL03", "SKUA02"],
    ],
    "a receptor is asked nothing, and a cell the map doesn't hold asks nothing of it",
  );
  assert.deepEqual(web.marks.get("SKUA02")?.owing, { owes: 2, awaits: 0 });
  assert.deepEqual(web.marks.get("TERN01")?.owing, { owes: 0, awaits: 1 });
  assert.equal(web.marks.get("HEARS1")?.owing, undefined);
  assert.equal(webOf(reading({ cells: [] }))?.waits.length, 0, "a reading of none keeps none");
});

it("says to a screen reader whom a cell owes an answer, and how many it waits on", () => {
  const web = small([wait("TERN01", "SKUA02"), wait("GULL03", "SKUA02"), wait("SKUA02", "GULL03")]);
  const said = (id: string): string => {
    const mark = web.marks.get(id);
    assert.ok(mark);
    return described(mark);
  };
  assert.equal(
    said("SKUA02"),
    "SKUA02, waiting, talks with no one, owes 2 cells an answer, waits on 1 cell for one",
  );
  assert.equal(said("TERN01"), "TERN01, waiting, talks with no one, waits on 1 cell for one");
});

it("opens to who it owes an answer and who it waits on, the oldest first, with how long", () => {
  const web = small([
    wait("TERN01", "SKUA02"),
    { ...wait("GULL03", "SKUA02"), since: "2026-12-12T00:01:00Z" },
  ]);
  const owes = openedOf(web, "SKUA02")?.asides.find((each) => each.kind === "wait");
  assert.equal(owes?.lead, "owes an answer to");
  assert.deepEqual(
    owes?.named.map((each) => [each.name, each.href]),
    [
      ["GULL03", "#cell=GULL03"],
      ["TERN01", "#cell=TERN01"],
    ],
    "GULL03 asked first, so it is named first",
  );
  assert.equal(owes?.rest, "");
  assert.equal(owes?.note, "asked 11m ago", `asked at 00:01, read at ${AT}`);
  const waits = openedOf(web, "TERN01")?.asides.filter((each) => each.kind === "wait");
  assert.deepEqual(
    waits?.map((each) => [each.lead, each.named.map((named) => named.name), each.note]),
    [["waits for an answer from", ["SKUA02"], "asked 9m ago"]],
  );
  assert.deepEqual(
    openedOf(small([]), "SKUA02")?.asides.filter((each) => each.kind === "wait"),
    [],
    "a cell nothing waits on says nothing of it",
  );
});

it("sets a ring on the line just past the edge of the cell that owes, none if they crowd", () => {
  const on = { x: 100, y: 100, r: 6 };
  const at = ringAt({ x: 200, y: 100, r: 6 }, on, false);
  assert.deepEqual(at, [100 + 6 + 6 + 3.4, 100], "its own radius past a gap past the mark's edge");
  const slant = ringAt({ x: 130, y: 140, r: 4 }, on, false);
  assert.ok(slant);
  const [dx, dy] = [slant[0] - on.x, slant[1] - on.y];
  assert.ok(Math.abs(dx / dy - 30 / 40) < 1e-9, "it stands on the line between the two");
  assert.equal(ringAt({ x: 120, y: 100, r: 6 }, on, false), undefined);
});

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 1416, bottom: 165 },
};

it("rings each wait between two marks drawn, stepping back while another cell is open", () => {
  const drawn = realm();
  const plain = webOf(drawn.now);
  assert.ok(plain);
  const [other] = [...plain.marks.keys()].filter(
    (id) => id !== drawn.cursor && plain.marks.get(id)?.cell?.receptor === false,
  );
  assert.ok(other);
  const web = webOf({ ...drawn.now, waits: [wait(other, drawn.cursor)] });
  assert.ok(web);
  const places = laidOut(bodiesOf(web, false), springsOf(web), DESK);
  const scene = (more: Partial<Scene> = {}): Scene => ({
    web,
    places,
    frame: DESK,
    view: WHOLE,
    open: null,
    cursor: drawn.cursor,
    found: null,
    settled: true,
    ...more,
  });
  const ringed = (drawing: Scene) => linesOf(drawing, shownOf(drawing)).rings;
  const [rest] = ringed(scene());
  assert.equal(ringed(scene()).length, 1);
  assert.deepEqual([rest?.alpha, rest?.r], [1, 3.4]);
  const shown = shownOf(scene());
  const [owes, asks] = [shown.get(drawn.cursor), shown.get(other)];
  assert.ok(owes && asks && rest);
  const near = Math.hypot(rest.x - owes.x, rest.y - owes.y);
  const far = Math.hypot(rest.x - asks.x, rest.y - asks.y);
  assert.ok(near < far, "the ring stands at the end of the cell that owes the answer");
  const elsewhere = [...web.marks.keys()].find((id) => id !== drawn.cursor && id !== other);
  assert.ok(elsewhere);
  const at = places.get(elsewhere);
  assert.ok(at);
  const [faded] = ringed(scene({ open: elsewhere, cursor: elsewhere, view: viewOf(DESK, at) }));
  assert.ok(faded === undefined || faded.alpha < 1, "it steps back with the line it stands on");
  const mine = places.get(drawn.cursor);
  assert.ok(mine);
  const [lit] = ringed(scene({ open: drawn.cursor, view: viewOf(DESK, mine) }));
  assert.equal(lit?.alpha, 1, "the opened cell's own ring stays lit");
});

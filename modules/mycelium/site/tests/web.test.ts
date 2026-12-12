// The web the map draws of a reading: a mark for each cell, sized by how
// many it talks with and drawn by how it stands; one line a pair, as wide as
// the pair is strong and as bright as the two heard each other lately; one
// line a making, its maker a husk once it has ended; and a receptor tied to
// each cell it fed. The sizes are the drawing's own, written out.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now } from "../model.ts";
import {
  bodiesOf,
  freshOf,
  nearOf,
  needing,
  radiusOf,
  restOf,
  shareOf,
  springsOf,
  talkOf,
  webOf,
  widthOf,
} from "../web.ts";
import { realm } from "./realm.ts";

const AT = "2026-12-12T00:12:00.000Z";
const MINUTE_MS = 60_000;

/** A time `minutes` before the reading's. */
const ago = (minutes: number): string =>
  new Date(Date.parse(AT) - minutes * MINUTE_MS).toISOString();

/** A session's cell as the node prints it, standing as said. */
const session = (name: string, standing = "quiet") => ({ name, type: "session", standing });

/** A tie between two cells, as strong as said, last heard `minutes` ago. */
const tie = (a: string, b: string, strength = 1, minutes = 5) => ({
  ends: [a, b] as const,
  at: ago(minutes),
  hour: [1, 0],
  today: [2, 1],
  strength,
});

/** A reading of `more` and nothing else. */
const reading = (more: Partial<Now>): Now => ({
  at: AT,
  cells: [],
  machines: [],
  builders: [],
  balance: null,
  ties: [],
  fed: [],
  made: [],
  forages: [],
  ...more,
});

it("a cell is as large as the number it talks with, a phone's smaller", () => {
  const sizes = [0, 1, 4, 46].map((degree) => radiusOf({ drawn: "idle", degree }, false));
  assert.deepEqual(
    sizes.map((size) => Number(size.toFixed(2))),
    [2.3, 3.42, 4.54, 9.9],
  );
  const phone = [0, 4, 46].map((degree) => radiusOf({ drawn: "idle", degree }, true));
  assert.deepEqual(
    phone.map((size) => Number(size.toFixed(2))),
    [1.5, 2.74, 5.71],
  );
  assert.equal(radiusOf({ drawn: "receptor", degree: 3 }, false), 4, "a receptor is a square of 4");
  assert.equal(radiusOf({ drawn: "receptor", degree: 3 }, true), 2.6);
});

it("a line is as wide as its pair is strong, a phone's a little thinner", () => {
  assert.deepEqual(
    [0, 0.5, 1].map((share) => Number(widthOf(share, false).toFixed(2))),
    [0.55, 1.38, 3.25],
  );
  assert.equal(Number(widthOf(1, true).toFixed(3)), 2.275);
});

it("a pair's strength, which has no ceiling, fills a line by its doublings", () => {
  assert.equal(shareOf(0), 0);
  assert.equal(Number(shareOf(1).toFixed(3)), 0.198, "one message just now");
  assert.equal(shareOf(32), 1, "a busy hour's talk fills the line");
  assert.equal(shareOf(500), 1, "and nothing overfills it");
  assert.equal(shareOf(-1), 0, "a strength below nought is none");
  assert.ok(shareOf(8) - shareOf(4) > shareOf(32) - shareOf(16) - 0.05, "each doubling adds alike");
});

it("a line is as bright as its pair heard each other lately", () => {
  assert.deepEqual(
    [0, 15, 16, 60, 61, 240, 241, 1400].map((minutes) => freshOf(ago(minutes), AT)),
    [1, 1, 0.75, 0.75, 0.4, 0.4, 0.16, 0.16],
  );
});

it("draws a mark for each cell: filled at work, hollow waiting, small when it talks with no one", () => {
  const web = webOf(
    reading({
      cells: [session("WORK01", "moving"), session("WAIT01"), session("LONE01", "moving")],
      ties: [tie("WAIT01", "WORK01")],
    }),
  );
  assert.ok(web);
  assert.deepEqual(
    [...web.marks.values()].map((mark) => [mark.id, mark.drawn, mark.degree]),
    [
      ["WORK01", "moving", 1],
      ["WAIT01", "idle", 1],
      ["LONE01", "silent", 0],
    ],
  );
});

it("draws nothing until the node has said who talks with whom", () => {
  assert.equal(webOf(reading({ cells: [session("WORK01")], ties: null })), undefined);
  assert.equal(webOf(reading({ cells: [session("WORK01")] }))?.marks.size, 1);
});

it("draws one line a pair, the faintest and lightest first, and none to a cell it doesn't hold", () => {
  const web = webOf(
    reading({
      cells: [session("A"), session("B"), session("C")],
      ties: [tie("A", "B", 32, 5), tie("A", "C", 1, 300), tie("B", "C", 4, 5), tie("A", "GONE01")],
    }),
  );
  assert.ok(web);
  assert.deepEqual(
    web.pairs.map((pair) => [pair.a, pair.b, pair.fresh, Number(pair.share.toFixed(2))]),
    [
      ["A", "C", 0.16, 0.2],
      ["B", "C", 1, 0.46],
      ["A", "B", 1, 1],
    ],
  );
  assert.equal(web.marks.get("A")?.degree, 2, "a tie to a cell that has gone counts for nothing");
});

it("draws a maker that has ended as a husk, and one making a cell", () => {
  const web = webOf(
    reading({
      cells: [session("MADE01"), session("MADE02"), session("MAKER1")],
      made: [
        { cell: "MADE01", by: "ENDED1" },
        { cell: "MADE01", by: "MAKER1", asked: true },
        { cell: "MADE02", by: "MAKER1", split: true },
      ],
    }),
  );
  assert.ok(web);
  assert.deepEqual(web.makings, [
    { by: "ENDED1", cell: "MADE01", how: "made" },
    { by: "MAKER1", cell: "MADE02", how: "split" },
  ]);
  const husk = web.marks.get("ENDED1");
  assert.deepEqual([husk?.drawn, husk?.cell, husk?.degree], ["husk", null, 0]);
});

it("ties a receptor to each cell it fed, and never by talk", () => {
  const calls = { name: "calls@kestrel", type: "receptor", title: "Calls", state: "reading" };
  const web = webOf(
    reading({
      cells: [session("TAKER1"), session("OTHER1"), calls],
      ties: [tie("OTHER1", "calls@kestrel")],
      fed: [
        { receptor: "calls@kestrel", cell: "TAKER1", at: ago(1) },
        { receptor: "calls@kestrel", cell: "TAKER1", at: ago(2) },
        { receptor: "calls@kestrel", cell: "GONE01", at: ago(1) },
        { receptor: "TAKER1", cell: "OTHER1", at: ago(1) },
      ],
    }),
  );
  assert.ok(web);
  assert.deepEqual(web.wants, [{ receptor: "calls@kestrel", cell: "TAKER1" }]);
  assert.deepEqual(web.pairs, [], "a receptor is never talked to");
  const mark = web.marks.get("calls@kestrel");
  assert.deepEqual([mark?.drawn, mark?.degree], ["receptor", 1]);
  assert.deepEqual(springsOf(web), [{ a: "calls@kestrel", b: "TAKER1", weight: 0.5 }]);
});

it("pulls a talking pair the harder the stronger it is, and a making not at all", () => {
  const web = webOf(
    reading({
      cells: [session("A"), session("B"), session("C")],
      ties: [tie("A", "B", 32)],
      made: [{ cell: "C", by: "A" }],
    }),
  );
  assert.ok(web);
  assert.deepEqual(springsOf(web), [{ a: "A", b: "B", weight: 1.35 }]);
  assert.deepEqual(
    bodiesOf(web, false).map((body) => [body.id, body.degree, Number(body.r.toFixed(2))]),
    [
      ["A", 1, 3.42],
      ["B", 1, 3.42],
      ["C", 0, 2.3],
    ],
  );
});

const drawn = realm();
const whole = webOf(drawn.now);

it("the made-up realm is the drawing's: 243 cells, four receptors, three husks", () => {
  assert.ok(whole);
  const kinds = [...whole.marks.values()].map((mark) => mark.drawn);
  assert.equal(kinds.filter((kind) => kind === "receptor").length, 4);
  assert.equal(kinds.filter((kind) => kind === "husk").length, 3);
  assert.equal(kinds.length, 250);
  assert.ok(whole.pairs.length > 440 && whole.pairs.length < 480, `${whole.pairs.length} pairs`);
  assert.ok(kinds.filter((kind) => kind === "silent").length >= 40, "some talk with no one");
});

it("an opened cell is drawn with each it talks with, made, was made by, or fed", () => {
  assert.ok(whole);
  const near = nearOf(whole, drawn.cursor);
  const talkers = talkOf(whole, drawn.cursor).map((each) => each.with);
  assert.equal(talkers.length, whole.marks.get(drawn.cursor)?.degree);
  assert.ok(near.has(drawn.cursor) && talkers.every((id) => near.has(id)));
  const maker = whole.makings.find((each) => each.cell === drawn.cursor);
  assert.ok(maker && near.has(maker.by), "its maker is drawn with it");
});

it("the keys rest first on a cell that needs him, and step through those by name", () => {
  assert.ok(whole);
  assert.deepEqual(needing(whole), [drawn.cursor, drawn.asks[1], drawn.asks[2]]);
  assert.equal(restOf(whole), drawn.cursor, "the busiest of those that need him");
  const quiet = webOf(reading({ cells: [session("A"), session("B")], ties: [tie("A", "B")] }));
  assert.ok(quiet);
  assert.equal(restOf(quiet), "A", "with none needing him, the busiest, the first by id of equals");
  assert.equal(restOf(webOf(reading({})) ?? quiet), null, "and nowhere on an empty web");
});

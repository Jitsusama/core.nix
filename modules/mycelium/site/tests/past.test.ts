// A reading as it stood at an earlier moment of the day: the cells that
// were there then, by when each began and, for one ended since, by its
// talk; none said to stand as it does now; the ties, the questions waiting,
// the caps and the buds of that moment; and the one reading of every cell
// the day may draw, which places are settled of.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Landing } from "../landed.ts";
import { cellsAt, type Day, endedOf, pastOf, wholeDayOf } from "../past.ts";
import { spansOf } from "../talked.ts";
import { webOf } from "../web.ts";
import { reading } from "./reading.ts";

const MINUTE_MS = 60_000;
const NOON = Date.parse("2026-12-12T12:00:00Z");

/** The time `minutes` past ten on the day the cases are told of. */
const at = (minutes: number): number => Date.parse("2026-12-12T10:00:00Z") + minutes * MINUTE_MS;

/** That time as the node writes one. */
const said = (minutes: number): string => new Date(at(minutes)).toISOString();

/** A session's record as the node tells one now, begun `minutes` past ten. */
const session = (name: string, minutes: number, more: Record<string, unknown> = {}) => ({
  key: `cell:${name}`,
  kind: "cell",
  type: "session",
  name,
  title: name,
  machine: "kestrel",
  since: said(minutes),
  standing: "moving",
  ...more,
});

// At noon three sessions and a receptor live. TERN01 began before ten and needs him now;
// SKUA02 began at ten to eleven; GULL03 began again at half past eleven, having talked at
// ten; ENDED4 talked from ten to twenty past and has ended since.
const NOW = reading({
  at: new Date(NOON).toISOString(),
  cells: [
    session("TERN01", -30, {
      standing: "needs_you",
      asks: 2,
      asked: "Which way?",
      want: "an answer",
      raised: 3,
      choices: ["one", "other"],
      other: true,
      doing: "reading",
      paused: true,
      parked: true,
      unreachable_since: said(110),
      usage: { tokens: 9 },
    }),
    session("SKUA02", 50),
    session("GULL03", 90),
    { ...session("HEARS1", -60), type: "receptor", state: "ringing" },
  ],
  made: [
    { by: "TERN01", cell: "SKUA02" },
    { by: "TERN01", cell: "GULL03" },
  ],
  looks: [{ cell: "TERN01", title: "A look", to: "x", at: said(100) }],
  talks: [{ cell: "TERN01", words: "go on", at: said(100), state: "read" }],
} as Parameters<typeof reading>[0]);

const span = (minutes: number, pairs: readonly unknown[], waits: readonly unknown[] = []) => ({
  key: `talked:${said(minutes)}`,
  at: said(minutes),
  pairs,
  waits,
});

const SPANS = spansOf([
  span(0, [
    ["ENDED4", "TERN01", 2, 1, 3],
    ["GULL03", "TERN01", 1, 0, 1],
  ]),
  span(10, [["ENDED4", "TERN01", 1, 0, 3.5]], [["ENDED4", "TERN01", said(15)]]),
  span(50, [["SKUA02", "TERN01", 4, 4, 8]]),
  span(60, [["node", "TERN01", 1, 0, 1]]),
]);

const LANDED: Landing[] = [{ address: "TERN01", count: 1, last: said(5) }];
const DAY: Day = { spans: SPANS, landed: (iso) => (iso >= said(5) ? LANDED : []) };

/** The names of the cells there at `minutes` past ten. */
const there = (minutes: number): string[] =>
  cellsAt(NOW, SPANS, at(minutes))
    .map((cell) => String(cell["name"]))
    .sort((one, other) => one.localeCompare(other));

it("draws a living cell from when its record says it began", () => {
  assert.deepEqual(there(40), ["GULL03", "HEARS1", "TERN01"]);
  assert.deepEqual(there(50), ["GULL03", "HEARS1", "SKUA02", "TERN01"], "as it begins");
  assert.deepEqual(there(120), ["GULL03", "HEARS1", "SKUA02", "TERN01"]);
});

it("draws a cell that had talked by then though its record says it began later", () => {
  assert.deepEqual(there(-10), ["HEARS1", "TERN01"], "not before its first talk");
  assert.deepEqual(there(0), ["HEARS1", "TERN01"], "nor as its first span begins");
  assert.equal(there(10).includes("GULL03"), true, "a session begun again was there before");
});

it("draws a cell that has ended since from its first talk to its last, by its address", () => {
  assert.equal(there(0).includes("ENDED4"), false);
  assert.equal(there(10).includes("ENDED4"), true);
  assert.equal(there(20).includes("ENDED4"), true, "through the end of its last span");
  assert.equal(there(30).includes("ENDED4"), false);
  const ended = cellsAt(NOW, SPANS, at(10)).find((cell) => cell["name"] === "ENDED4");
  assert.deepEqual(ended, {
    kind: "cell",
    type: "session",
    name: "ENDED4",
    title: "ENDED4",
    standing: "moving",
  });
  assert.equal(there(70).includes("node"), false, "what talked that is no session is no cell");
});

it("says nothing of how a cell stands now: at work where it spoke then, else waiting", () => {
  const cells = new Map(cellsAt(NOW, SPANS, at(60)).map((cell) => [cell["name"], cell]));
  assert.deepEqual(cells.get("TERN01"), {
    key: "cell:TERN01",
    kind: "cell",
    type: "session",
    name: "TERN01",
    title: "TERN01",
    machine: "kestrel",
    since: said(-30),
    standing: "moving",
  });
  assert.equal(cells.get("SKUA02")?.["standing"], "moving", "it spoke in those ten minutes");
  assert.equal(cells.get("GULL03")?.["standing"], "quiet", "and this one didn't");
  const quiet = cellsAt(NOW, SPANS, at(40)).find((cell) => cell["name"] === "TERN01");
  assert.equal(quiet?.["standing"], "quiet", "needing him now is of now alone");
  assert.equal(cells.get("HEARS1")?.["state"], "listening", "a receptor rings for now alone");
});

it("reads the ties, the waits, the caps and who made whom as they stood then", () => {
  const then = pastOf(NOW, DAY, at(20));
  assert.equal(then.at, said(20));
  assert.deepEqual(
    then.ties?.map((tie) => [tie.ends.join("~"), tie.strength]),
    [
      ["ENDED4~TERN01", 3.5],
      ["GULL03~TERN01", Math.round(0.5 ** (10 / 120) * 1000) / 1000],
    ],
  );
  assert.deepEqual(then.waits, [{ from: "ENDED4", on: "TERN01", since: said(15), count: 1 }]);
  assert.deepEqual(then.landed, LANDED);
  assert.deepEqual(then.made, [{ by: "TERN01", cell: "GULL03" }], "of the cells there then");
  assert.deepEqual([then.fed, then.looks, then.talks], [[], [], []], "and nothing that is now's");
  assert.equal(pastOf(NOW, DAY, at(0)).landed?.length, 0, "no cap before the work landed");
  assert.equal(then.machines, NOW.machines);
});

it("makes a web of a past reading as of any: a bud on a cell just made, a wait, no need", () => {
  const web = webOf(pastOf(NOW, DAY, at(55)));
  assert.ok(web);
  assert.equal(web.past, true, "a past web doesn't say it is of then, where nothing is acted on");
  assert.equal(webOf(NOW)?.past, false, "the web of now says it is of then");
  assert.equal(web.marks.get("SKUA02")?.budded, true, "made five minutes before");
  assert.equal(web.marks.get("TERN01")?.budded, undefined);
  assert.equal(web.marks.get("TERN01")?.cell?.standing, "moving", "at work, not needing him");
  assert.equal(web.marks.get("TERN01")?.cell?.wants, null);
  const earlier = webOf(pastOf(NOW, DAY, at(20)));
  assert.ok(earlier);
  assert.equal(earlier.marks.has("ENDED4"), true, "a cell ended since is a mark of then");
  assert.equal(earlier.marks.has("SKUA02"), false, "and one not yet made is none");
  assert.deepEqual(
    earlier.waits.map((wait) => [wait.from, wait.on]),
    [["ENDED4", "TERN01"]],
  );
});

it("holds every cell the day may draw in one reading, for places to be settled of", () => {
  const whole = wholeDayOf(NOW, DAY);
  assert.deepEqual(
    whole.cells.map((cell) => cell["name"]),
    ["TERN01", "SKUA02", "GULL03", "HEARS1", "ENDED4"],
  );
  assert.equal(whole.cells[0], NOW.cells[0], "the living as they stand now");
  assert.equal(whole.at, NOW.at);
  assert.deepEqual(
    whole.ties?.map((tie) => tie.ends.join("~")).sort((one, other) => one.localeCompare(other)),
    ["ENDED4~TERN01", "GULL03~TERN01", "node~TERN01", "SKUA02~TERN01"],
    "with every tie of the day, so each is settled near what it talked with",
  );
});

it("says when each cell that has ended since stood, and of none that lives", () => {
  assert.deepEqual(
    [...endedOf(NOW, SPANS)],
    [["ENDED4", { from: at(0), to: at(20) }]],
    "from its first talk to its last: no living cell, and nothing that is no session",
  );
});

// A cell with no title, no window and no machine is named by where it runs, which for one
// ended since read "a cell on no machine": every row of them alike in the outline.
it("names a cell that has ended since by its address, on the map and in the outline", () => {
  const web = webOf(pastOf(NOW, DAY, at(20)));
  assert.equal(web?.marks.get("ENDED4")?.cell?.short, "ENDED4");
});

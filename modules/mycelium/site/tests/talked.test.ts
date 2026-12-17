// The day's talk as the node tells it when asked (its `talked` read), and
// what the map makes of it at a moment: the spans read whatever a record
// says; a tie as its pair's last span by then, faded to the moment, with
// what each end sent in the hour before and in the day; the questions
// waiting at a span's end and none between spans; who spoke in the ten
// minutes shown; and when each cell first and last talked.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { livedOf, SPAN_MS, spansOf, spokeAt, tiesAt, waitsAt } from "../talked.ts";

const MINUTE_MS = 60_000;

/** Names in the order of the alphabet, whatever order they were told in. */
const inOrder = (names: Iterable<string>): string[] =>
  [...names].sort((one, other) => one.localeCompare(other));

/** The time `minutes` past ten on the day the cases are told of. */
const at = (minutes: number): number => Date.parse("2026-12-12T10:00:00Z") + minutes * MINUTE_MS;

/** That time as the node writes one, to the second. */
const said = (minutes: number): string => new Date(at(minutes)).toISOString().replace(".000", "");

/** A span's record as the node answers one: its start, its pairs and what waited at its end. */
const span = (minutes: number, pairs: readonly unknown[], waits: readonly unknown[] = []) => ({
  key: `talked:${said(minutes)}`,
  kind: "talked",
  at: said(minutes),
  pairs,
  waits,
});

// Three spans: two cells talk from ten, a third joins at ten past, and the first two talk
// again at half past eleven. A question waits at the first span's end and is answered after.
const DAY = spansOf([
  span(0, [["AAAA", "BBBB", 3, 1, 4]], [["AAAA", "BBBB", said(5)]]),
  span(10, [
    ["AAAA", "BBBB", 2, 0, 5.5],
    ["BBBB", "CCCC", 1, 1, 2],
  ]),
  span(90, [["AAAA", "BBBB", 0, 7, 9]]),
]);

it("reads each span the node tells, the earliest first, and one for each start", () => {
  assert.deepEqual(
    DAY.map((each) => each.start),
    [at(0), at(10), at(90)],
  );
  assert.equal(SPAN_MS, 10 * MINUTE_MS);
  assert.deepEqual(DAY[0], {
    start: at(0),
    pairs: [{ ends: ["AAAA", "BBBB"], sent: [3, 1], strength: 4 }],
    waits: [{ from: "AAAA", on: "BBBB", since: said(5) }],
  });
  const twice = spansOf([span(10, [["AAAA", "BBBB", 1, 1, 1]]), span(0, []), span(10, [])]);
  assert.deepEqual(
    twice.map((each) => [each.start, each.pairs.length]),
    [
      [at(0), 0],
      [at(10), 0],
    ],
    "a start told twice is read as it was last told",
  );
});

it("passes over what a record says that is no span, pair or question", () => {
  const read = spansOf([
    { key: "talked:then", at: "then", pairs: [["AAAA", "BBBB", 1, 1, 1]] },
    { key: "talked:none", pairs: [] },
    {
      key: `talked:${said(0)}`,
      at: said(0),
      pairs: [
        ["AAAA", "BBBB", 1, 2, 3],
        ["AAAA", "AAAA", 1, 2, 3],
        ["AAAA", "BBBB", -1, 2, 3],
        ["AAAA", "BBBB", 1, 2],
        ["AAAA", "", 1, 2, 3],
        "AAAA~BBBB",
        null,
      ],
      waits: [
        ["AAAA", "BBBB", said(1)],
        ["AAAA", "BBBB", "then"],
        ["AAAA", "AAAA", said(1)],
        ["AAAA"],
        7,
      ],
    },
    { key: `talked:${said(10)}`, at: said(10), pairs: "none", waits: null },
  ]);
  assert.deepEqual(read, [
    {
      start: at(0),
      pairs: [{ ends: ["AAAA", "BBBB"], sent: [1, 2], strength: 3 }],
      waits: [{ from: "AAAA", on: "BBBB", since: said(1) }],
    },
    { start: at(10), pairs: [], waits: [] },
  ]);
});

it("reads a tie at a span's end as that span says it, with what each end sent in the hour", () => {
  assert.deepEqual(tiesAt(DAY, at(0)), [], "nothing of a span that hasn't begun");
  assert.deepEqual(tiesAt(DAY, at(10)), [
    {
      ends: ["AAAA", "BBBB"],
      at: new Date(at(10)).toISOString(),
      hour: [3, 1],
      today: [3, 1],
      strength: 4,
    },
  ]);
  assert.deepEqual(
    tiesAt(DAY, at(20)),
    [
      {
        ends: ["AAAA", "BBBB"],
        at: new Date(at(20)).toISOString(),
        hour: [5, 1],
        today: [5, 1],
        strength: 5.5,
      },
      {
        ends: ["BBBB", "CCCC"],
        at: new Date(at(20)).toISOString(),
        hour: [1, 1],
        today: [1, 1],
        strength: 2,
      },
    ],
    "the strongest first, each as its last span by then says it",
  );
});

it("fades a tie from its last span to the moment, halving every two hours", () => {
  const [strong, faint, ...rest] = tiesAt(DAY, at(140));
  assert.deepEqual(rest, []);
  // Heard last at twenty to twelve, forty minutes before: a third of a half-life.
  assert.deepEqual(strong, {
    ends: ["AAAA", "BBBB"],
    at: new Date(at(100)).toISOString(),
    hour: [0, 7],
    today: [5, 8],
    strength: Math.round(9 * 0.5 ** (1 / 3) * 1000) / 1000,
  });
  // Heard last at twenty past ten, two hours before: half as strong, and nothing this hour.
  assert.deepEqual(faint, {
    ends: ["BBBB", "CCCC"],
    at: new Date(at(20)).toISOString(),
    hour: [0, 0],
    today: [1, 1],
    strength: 1,
  });
});

it("counts the hour as the six spans before the moment, and reads an open span as it stands", () => {
  assert.deepEqual(tiesAt(DAY, at(60))[0]?.hour, [5, 1], "a span begun an hour before is in it");
  assert.deepEqual(tiesAt(DAY, at(70))[0]?.hour, [2, 0], "and one begun earlier is not");
  assert.deepEqual(tiesAt(DAY, at(80))[0]?.hour, [0, 0]);
  const [open] = tiesAt(DAY, at(5));
  assert.equal(open?.at, new Date(at(5)).toISOString(), "heard no later than the moment");
  assert.equal(open?.strength, 4);
});

it("holds a tie for a day after its pair last talked, and no longer", () => {
  const day = 24 * 60;
  assert.deepEqual(
    tiesAt(DAY, at(100 + day - 10)).map((tie) => tie.ends),
    [["AAAA", "BBBB"]],
    "the pair that talked last is still tied ten minutes short of a day on",
  );
  assert.deepEqual(tiesAt(DAY, at(100 + day)), []);
});

it("reads the questions waiting at a span's end, and none where the node tells no span", () => {
  assert.deepEqual(waitsAt(DAY, at(10)), [{ from: "AAAA", on: "BBBB", since: said(5), count: 1 }]);
  assert.deepEqual(waitsAt(DAY, at(5)), waitsAt(DAY, at(10)), "a moment in a span reads its end");
  assert.deepEqual(waitsAt(DAY, at(20)), [], "answered by the next span's end");
  assert.deepEqual(waitsAt(DAY, at(30)), [], "and a span the node tells none of had none");
  assert.deepEqual(waitsAt(DAY, at(0)), []);
});

it("counts a pair's questions as one wait, since the oldest, the oldest wait first", () => {
  const waits = waitsAt(
    spansOf([
      span(
        0,
        [],
        [
          ["BBBB", "CCCC", said(7)],
          ["AAAA", "BBBB", said(4)],
          ["BBBB", "AAAA", said(6)],
          ["AAAA", "BBBB", said(2)],
        ],
      ),
    ]),
    at(10),
  );
  assert.deepEqual(waits, [
    { from: "AAAA", on: "BBBB", since: said(2), count: 2 },
    { from: "BBBB", on: "AAAA", since: said(6), count: 1 },
    { from: "BBBB", on: "CCCC", since: said(7), count: 1 },
  ]);
});

it("says who sent another something in the ten minutes shown", () => {
  assert.deepEqual(inOrder(spokeAt(DAY, at(10))), ["AAAA", "BBBB"]);
  assert.deepEqual(inOrder(spokeAt(DAY, at(20))), ["AAAA", "BBBB", "CCCC"]);
  assert.deepEqual([...spokeAt(DAY, at(100))], ["BBBB"], "an end that only heard didn't speak");
  assert.deepEqual([...spokeAt(DAY, at(40))], [], "nobody in a span the node tells none of");
});

it("says when each cell first and last talked in the day told", () => {
  const lived = livedOf(DAY);
  assert.deepEqual(inOrder(lived.keys()), ["AAAA", "BBBB", "CCCC"]);
  assert.deepEqual(
    [lived.get("AAAA"), lived.get("BBBB"), lived.get("CCCC")],
    [
      { from: at(0), to: at(100) },
      { from: at(0), to: at(100) },
      { from: at(10), to: at(20) },
    ],
  );
  assert.deepEqual([...livedOf([])], []);
});

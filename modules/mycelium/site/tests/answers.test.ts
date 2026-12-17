// What he answers from the cell the map opens: that a cell that asks is
// offered each choice it names as a press of its place's digit, asked
// twice and before what steers it; that it is offered none where its
// record names no want, more choices than the digits or one the page can't
// read, where the page may ask no answer, or where it doesn't ask; how a
// pick is drawn, carrying its want, its value and its raising; that a
// second press of another choice is a first; and what the page says of a
// pick's first press, of one answered and of one kept.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Armed, armedWords, type Press, saidOf } from "../acting.ts";
import { allow } from "../acts.ts";
import { type Opened, openedOf } from "../opened.ts";
import { hung } from "../rows.ts";
import { webOf } from "../web.ts";
import { reading } from "./reading.ts";

/** The want a cell's record names, by the id its session knows it by. */
const WANT = "question@2026-12-16T20:00:00.000Z";

/** A cell that asks, as the node's record says one: its line, its want and its choices. */
const ASKS = {
  standing: "needs-you",
  machine: "kestrel",
  asks: "Merge the change now?",
  want: WANT,
  raised: 2,
  choices: [
    { value: "yes", label: "Yes, merge it now and say so to the others" },
    { value: "no", label: "No" },
  ],
};

/** The one cell of a small web, opened, a session that asks but for what `more` says. */
function lone(more: Record<string, unknown> = {}): Opened {
  allow(["pause", "answer"]);
  const small = webOf(reading({ cells: [{ name: "SKIFF7", type: "session", ...ASKS, ...more }] }));
  assert.ok(small);
  const opened = openedOf(small, "SKIFF7");
  assert.ok(opened);
  return opened;
}

/** Each act of `opened` as its act, its word, its key and whether it is asked twice. */
const offered = (opened: Opened): string[] =>
  opened.acts.map((each) => `${each.act}: ${each.words} ${each.key}${each.twice ? " twice" : ""}`);

/** A press of the choice `value` of SKIFF7's want, whose question says more where `more`. */
const pick = (value: string, more = false, want = WANT): Press => ({
  act: "answer",
  address: "SKIFF7",
  key: "1",
  words: "Yes, merge it",
  twice: true,
  picks: { want, raised: 2, value, label: "Yes, merge it now and say so to the others", more },
});

it("offers a cell that asks each choice by its place, asked twice, before what steers it", () => {
  const opened = lone();
  assert.deepEqual(offered(opened), [
    "answer: Yes, merge it now and say... 1 twice",
    "answer: No 2 twice",
    "pause: Pause p",
  ]);
  assert.deepEqual(
    opened.acts.slice(0, 2).map((each) => each.picks),
    [
      { want: WANT, raised: 2, value: "yes", label: ASKS.choices[0]?.label, more: false },
      { want: WANT, raised: 2, value: "no", label: "No", more: false },
    ],
  );
});

it("says a want its session counts no raising of as raised by none, and one that says more", () => {
  const { raised: _, ...uncounted } = ASKS;
  const opened = lone({
    ...uncounted,
    raised: undefined,
    asked: "Merge the change now?\nIt is 9.",
  });
  const { picks } = opened.acts[0] ?? {};
  assert.deepEqual([picks?.raised, picks?.more], [null, true]);
});

it("offers no pick of a want unnamed, of more choices than the digits or of one unread", () => {
  const steers = ["pause: Pause p"];
  assert.deepEqual(offered(lone({ want: undefined })), steers, "a want unnamed is picked");
  const many = Array.from({ length: 10 }, (_, at) => ({ value: `v${at}`, label: `L${at}` }));
  assert.deepEqual(
    offered(lone({ choices: many })),
    steers,
    "ten choices are offered by nine keys",
  );
  const unread = [{ value: "yes", label: "Yes" }, { label: "No" }];
  assert.deepEqual(offered(lone({ choices: unread })), steers, "half a want's choices are offered");
  assert.deepEqual(offered(lone({ choices: [] })), steers, "a want of no choice is picked");
});

it("offers no pick where the page may ask no answer, or of a cell that doesn't ask", () => {
  const opened = lone();
  allow(["pause"]);
  const small = webOf(reading({ cells: [{ name: "SKIFF7", type: "session", ...ASKS }] }));
  assert.ok(small);
  assert.deepEqual(offered(openedOf(small, "SKIFF7") ?? opened), ["pause: Pause p"]);
  assert.deepEqual(offered(lone({ standing: "moving" })), ["pause: Pause p"]);
});

it("draws a pick as a press asked twice that carries its want, its value and its raising", () => {
  const drawn = hung(lone({ asked: "Merge the change now?\nIt is 9." }));
  const press =
    '<button type="button" data-act="answer" data-for="SKIFF7" data-twice title="No"' +
    ` data-want="${WANT}" data-value="no" data-raised="2" data-more data-way="2">` +
    "No <kbd>2</kbd></button>";
  assert.ok(drawn.includes(press), `a pick isn't drawn whole: ${drawn}`);
});

it("a second press of another choice, or of another want's, is a first", () => {
  const armed = new Armed();
  assert.equal(armed.asks(pick("yes"), 0), false, "a pick's first press asked");
  assert.equal(armed.asks(pick("no"), 1), false, "another choice's press asked");
  assert.equal(armed.asks(pick("no", false, "question@later"), 2), false, "another want's asked");
  assert.equal(armed.asks(pick("no", false, "question@later"), 3), true, "a second press didn't");
});

it("says which choice a first press would pick, and where its question is whole", () => {
  const whole = "Press 1 again to answer: Yes, merge it now and say so to the others.";
  assert.equal(armedWords(pick("yes")), whole);
  assert.equal(armedWords(pick("yes", true)), `${whole} The launcher has its question whole.`);
});

it("says a pick answered, and one no session heard as kept until its session asks again", () => {
  assert.equal(saidOf("answer", { acted: true, machine: "kestrel" }), "Answered on kestrel.");
  assert.equal(
    saidOf("answer", { acted: true, machine: null, kept: true }),
    "Answer kept: nothing hears its session now, and it is given it when it asks again.",
  );
});

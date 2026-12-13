// The days a line has been passed, as the hold says them: your line's and
// the guard's budget's each by its own name, under the hold's facts and in
// that order, before the count's notes, since both stand there and «it»
// would read as either; the two as one sentence where the record tells the
// same days of both, since two alike but for a name read as a repeat; and a
// line the disk is within or at, or one whose days the record doesn't tell,
// says nothing and leaves no empty sentence.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { holdInside } from "../inside.ts";
import type { Account } from "../model.ts";
import { at, GIB, read, theDay, told } from "./day.ts";
import { NOW } from "./drawn.ts";

const ROOM = { wide: 575, rem: 16 };

/** What the hold says of the budget's days: the day's disk is past it on each of thirty kept. */
const PAST_THE_BUDGET =
  '<p class="fact">Past the guard&#39;s budget on each of the 30 days the disk&#39;s use is kept for, the oldest 11 Nov UTC.</p>';
/** What it says of your line's, on a disk last within it on 2 December. */
const PAST_YOUR_LINE =
  '<p class="fact">Last within your line on 2 Dec UTC, and past it on each of the 7 days kept since.</p>';
/** Days no line was past: what a record with none told leaves each field as. */
const NO_DAYS = {
  last_within: null,
  days_past_since: null,
  days_past: null,
  past_each_day_since: null,
};
/** Your line's days as a record tells them once the disk has been past it. */
const LAST_WITHIN = { last_within: "2026-12-02", days_past_since: 7 };
/** The day's disk, as its record says its size. */
const DISK = 952.9 * GIB;
/** A use past your line, which the day's disk is within, and so past the guard's budget too. */
const PAST_BOTH = { used_bytes: 700 * GIB, free_bytes: DISK - 700 * GIB };

/** The day's record, read and counted at moments on this machine's clock. */
function day(more: { readonly [field: string]: unknown } = {}): Account {
  return read(told({ read_at: NOW - 60, counted_at: at("2026-12-09T23:32"), ...more }));
}

/** What a case changes of one budget's fields. */
interface More {
  readonly [field: string]: unknown;
}

/**
 * The day's budgets with the one on `on` changed by `more`, and the one on `other` by
 * `too` where a case changes two: "healthy" is your line, "used" the guard's.
 */
function budgeted(on: string, more: More, other = "", too: More = {}): unknown[] {
  return (theDay()["budgets"] as { on: string }[]).map((held) => {
    if (held.on === on) {
      return { ...held, ...more };
    }
    return held.on === other ? { ...held, ...too } : held;
  });
}

/** The hold of the day's disk, opened, as `more` changes its record. */
function hold(more: { readonly [field: string]: unknown } = {}): string {
  return holdInside(day(more), false, { now: NOW, room: ROOM });
}

it("a disk past the guard's budget says since when, by the budget's name, after its facts", () => {
  const drawn = hold();
  const at_ = drawn.indexOf(PAST_THE_BUDGET);
  const facts = drawn.indexOf("</dl>");
  assert.ok(at_ >= 0, "a budget the disk is past didn't say since when");
  assert.ok(facts >= 0, "the hold drew no list of facts to stand after");
  assert.ok(at_ > facts, "the budget's days stand before the facts that state it");
  assert.ok(!drawn.includes('<p class="fact"></p>'), "a sentence of nothing was drawn");
});

it("your line with days told says none of them while the disk is within it", () => {
  // The day's disk is within your line, which here tells days as though it had been past.
  const drawn = hold({ budgets: budgeted("healthy", LAST_WITHIN) });
  assert.ok(!drawn.includes("your line on"), "a line the disk is within said days it was past");
  assert.ok(drawn.includes(PAST_THE_BUDGET), "and the budget's days went with them");
});

it("a disk past both says your line's days and then the budget's, each by its name", () => {
  const drawn = hold({ ...PAST_BOTH, budgets: budgeted("healthy", LAST_WITHIN) });
  const line = drawn.indexOf(PAST_YOUR_LINE);
  const budget = drawn.indexOf(PAST_THE_BUDGET);
  const facts = drawn.indexOf("</dl>");
  assert.ok(line >= 0, "your line's days weren't said by its name");
  assert.ok(facts >= 0 && line > facts, "your line's days stand before the facts that state it");
  assert.ok(budget > line, "the budget's days weren't said after your line's");
  assert.ok(!(drawn.includes("ithin it on") || drawn.includes("Past it on")), "a line was «it»");
});

it("a disk past both over the same days says them once, of both by name", () => {
  // The day's budget is past on each of the thirty days kept; here your line is too.
  const each = { days_past: 30, past_each_day_since: "2026-11-11" };
  const drawn = hold({ ...PAST_BOTH, budgets: budgeted("healthy", each) });
  assert.ok(
    drawn.includes(
      '<p class="fact">Past your line and the guard&#39;s budget on each of the 30 days the disk&#39;s use is kept for, the oldest 11 Nov UTC.</p>',
    ),
    "two lines past over the same days weren't said as one sentence naming both",
  );
  assert.ok(!drawn.includes(PAST_THE_BUDGET), "and the budget's days were said again");
  assert.equal(drawn.split('<p class="fact">Past ').length, 2, "more than one sentence of days");
});

it("a disk last within both on the same day says it once, and both past since", () => {
  const last = { ...NO_DAYS, ...LAST_WITHIN };
  const drawn = hold({ ...PAST_BOTH, budgets: budgeted("healthy", last, "used", last) });
  assert.ok(
    drawn.includes(
      '<p class="fact">Last within your line and the guard&#39;s budget on 2 Dec UTC, and past both on each of the 7 days kept since.</p>',
    ),
    "two lines last kept on the same day weren't said as one sentence naming both",
  );
  assert.equal(drawn.split("Last within ").length, 2, "more than one sentence of days");
  const one = { ...last, days_past_since: 1 };
  assert.ok(
    hold({ ...PAST_BOTH, budgets: budgeted("healthy", one, "used", one) }).includes(
      "Last within your line and the guard&#39;s budget on 2 Dec UTC, and past both on the one day kept since.</p>",
    ),
    "two lines past for the one day since weren't said as both",
  );
  const lone = { ...NO_DAYS, days_past: 1, past_each_day_since: "2026-12-09" };
  assert.ok(
    hold({ ...PAST_BOTH, budgets: budgeted("healthy", lone, "used", lone) }).includes(
      "Past your line and the guard&#39;s budget on 9 Dec UTC, the one day the disk&#39;s use is kept for.</p>",
    ),
    "two lines past on the one day kept weren't said as one sentence naming both",
  );
});

it("a day the record tells that is no day is said as written, as words, with no clock", () => {
  const odd = { ...NO_DAYS, last_within: "<b>soon</b>", days_past_since: 2 };
  const drawn = hold({ budgets: budgeted("used", odd) });
  assert.ok(
    drawn.includes(
      "Last within the guard&#39;s budget on &lt;b&gt;soon&lt;/b&gt;, and past it on each of the 2 days kept since.</p>",
    ),
    "what is no day wasn't said as written, as words, or was given a clock",
  );
  assert.ok(!drawn.includes("<b>soon"), "a record's words were drawn as markup");
});

it("a disk last within each line on another day says each line's own days", () => {
  // The budget is under your line, so the disk was last within it the sooner.
  const sooner = { ...NO_DAYS, last_within: "2026-11-28", days_past_since: 11 };
  const drawn = hold({
    ...PAST_BOTH,
    budgets: budgeted("healthy", LAST_WITHIN, "used", sooner),
  });
  const line = drawn.indexOf(PAST_YOUR_LINE);
  const budget = drawn.indexOf(
    '<p class="fact">Last within the guard&#39;s budget on 28 Nov UTC, and past it on each of the 11 days kept since.</p>',
  );
  assert.ok(line >= 0, "your line's own days weren't said where the budget's differ");
  assert.ok(budget > line, "the budget's own days weren't said after them");
  assert.ok(!drawn.includes("your line and"), "two lines last kept on other days were said as one");
});

it("a line the disk is within or at is left out of the one sentence, whatever its days", () => {
  // Your line tells the very days the budget does, and the day's disk is within it.
  const same = { ...NO_DAYS, days_past: 30, past_each_day_since: "2026-11-11" };
  const within = hold({ budgets: budgeted("healthy", same) });
  assert.ok(within.includes(PAST_THE_BUDGET), "the budget's days weren't said by its own name");
  assert.ok(!within.includes("your line and"), "a line the disk is within was said as past");
  const used = 667 * GIB + 20 * 2 ** 20;
  const at_ = hold({
    used_bytes: used,
    free_bytes: DISK - used,
    budgets: budgeted("healthy", { budget_bytes: 667 * GIB, ...same }),
  });
  assert.ok(at_.includes(PAST_THE_BUDGET), "the budget's days weren't said by its own name");
  assert.ok(!at_.includes("your line and"), "a line the disk is at was said as past");
});

it("a disk at your line, nearer than the page's tenths tell, says no days of it", () => {
  // Your line is 667 GiB of the day's disk; a use 20 MiB past it is said as at it.
  const used = 667 * GIB + 20 * 2 ** 20;
  const drawn = hold({
    used_bytes: used,
    free_bytes: DISK - used,
    budgets: budgeted("healthy", { budget_bytes: 667 * GIB, ...LAST_WITHIN }),
  });
  assert.ok(!drawn.includes("your line on"), "a line the disk is at said days it was past");
  assert.ok(drawn.includes(PAST_THE_BUDGET), "and the budget's days went with them");
});

it("a disk last within the guard's budget says the day, and the days kept since", () => {
  const last = budgeted("used", { ...NO_DAYS, ...LAST_WITHIN });
  assert.ok(
    hold({ budgets: last }).includes(
      '<p class="fact">Last within the guard&#39;s budget on 2 Dec UTC, and past it on each of the 7 days kept since.</p>',
    ),
    "a budget last kept didn't say the day by the budget's name",
  );
});

it("the budget's days stand before the count's notes", () => {
  const drawn = hold({ count_notes: 2 });
  const notes = drawn.indexOf("The count had two notes");
  const days = drawn.indexOf(PAST_THE_BUDGET);
  assert.ok(notes >= 0, "a count with notes didn't say so");
  assert.ok(days >= 0, "a budget the disk is past didn't say since when");
  assert.ok(days < notes, "the notes stand before the budget's days");
});

it("a disk within the guard's budget says no days of it", () => {
  const drawn = hold({ budgets: budgeted("used", { budget_bytes: 900 * GIB }) });
  assert.ok(!drawn.includes("guard&#39;s budget on"), "a budget the disk is within said days");
});

it("a disk past a budget whose days the record doesn't tell says none, and no empty sentence", () => {
  const drawn = hold({ budgets: budgeted("used", NO_DAYS) });
  assert.ok(drawn.includes("over by"), "the day's disk wasn't past the guard's budget");
  assert.ok(!drawn.includes("guard&#39;s budget on"), "days were said that no record told");
  assert.ok(!drawn.includes('<p class="fact"></p>'), "a sentence of nothing was drawn");
});

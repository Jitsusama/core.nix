// The guard's budget in the hold: a disk past it says since when under
// the hold's facts, naming the budget, since that sentence stands under
// no row of its own as your line's does; and a disk within it says no
// days at all.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { holdInside } from "../inside.ts";
import type { Account } from "../model.ts";
import { at, GIB, read, theDay, told } from "./day.ts";
import { NOW } from "./drawn.ts";

const ROOM = { wide: 575, rem: 16 };

/** What the hold says of the budget's days: the day's disk is past it on each of thirty kept. */
const PAST_THE_BUDGET =
  '<p class="fact">Past the guard&#39;s budget on each of the 30 days the disk&#39;s use is kept for, the oldest 11 Nov.</p>';

/** The day's record, read and counted at moments on this machine's clock. */
function day(more: { readonly [field: string]: unknown } = {}): Account {
  return read(told({ read_at: NOW - 60, counted_at: at("2026-12-09T23:32"), ...more }));
}

/** The day's budgets with the guard's own, the one on the disk's use, changed by `more`. */
function budgeted(more: { readonly [field: string]: unknown }): unknown[] {
  return (theDay()["budgets"] as { on: string }[]).map((held) =>
    held.on === "used" ? { ...held, ...more } : held,
  );
}

it("a disk past the guard's budget says since when, by the budget's name, under its facts", () => {
  const drawn = holdInside(day(), false, { now: NOW, room: ROOM });
  assert.ok(drawn.includes(PAST_THE_BUDGET), "a budget the disk is past didn't say since when");
  assert.ok(!drawn.includes("Past it on"), "your line, which the disk is within, said days too");
});

it("a disk last within the guard's budget says the day, and the days kept since", () => {
  const last = budgeted({
    last_within: "2026-12-02",
    days_past_since: 7,
    days_past: null,
    past_each_day_since: null,
  });
  const drawn = holdInside(day({ budgets: last }), false, { now: NOW, room: ROOM });
  assert.ok(
    drawn.includes(
      '<p class="fact">Last within the guard&#39;s budget on 2 Dec, and past it on each of the 7 days kept since.</p>',
    ),
    "a budget last kept didn't say the day by the budget's name",
  );
});

it("a disk within the guard's budget says no days of it", () => {
  const within = budgeted({ budget_bytes: 900 * GIB });
  const drawn = holdInside(day({ budgets: within }), false, { now: NOW, room: ROOM });
  assert.ok(!drawn.includes("guard&#39;s budget on"), "a budget the disk is within said days");
});

// Every day the page names says whose clock it is by: a day the guard kept
// says UTC, and a moment says its time by this machine's clock. Here the
// day's account, which keeps ten days, a span of them, a fullest day and a
// day written most, is drawn with each row that names a day opened, the
// hold, the swap files and the drive, each shown to have said its days, and
// read for a day with no clock named, one said with UTC twice or one left
// as the record writes it; and the pattern that reads it is shown to find
// such a day, so a scan that finds none is one that could have.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { DRIVE, HOLD, MORE, WITHIN } from "../outline.ts";
import { keptSpan } from "../words.ts";
import { read } from "./day.ts";
import { BARE_DAY, NOW, words } from "./drawn.ts";

/** A day said with UTC twice, or left as the record writes it, «2026-12-08». */
const TWICE_OR_RAW = /UTC UTC|\d{4}-\d\d-\d\d/u;

it("the scan for a day with no clock finds one, and passes each a clock names", () => {
  for (const bare of ["on 10 Dec, the one day kept", "Fullest on 8 Dec", "28 Nov to soon"]) {
    assert.match(bare, BARE_DAY, `«${bare}» names a day with no clock, and the scan passed it`);
  }
  const named = [
    "on 10 Dec UTC, the one day kept",
    "1 to 10 Dec UTC",
    "28 Nov to 3 Dec UTC",
    "10 Dec, 06:32, two nights ago",
    "31 Dec 2025, 06:32",
  ];
  for (const each of named) {
    assert.doesNotMatch(each, BARE_DAY, `«${each}» names its clock, and the scan refused it`);
  }
});

it("the hold, the swap files and the drive, opened, name no day without its clock", () => {
  const account = read();
  const room = { wide: 960, rem: 16 };
  const unfolded = new Set([WITHIN, MORE]);
  // Each row that names a day, with a day it must be seen to have said.
  const rows: readonly (readonly [string, string])[] = [
    [HOLD, "the oldest 11 Nov UTC."],
    ["class:swap files", "on 8 Dec UTC"],
    [DRIVE, "1 to 10 Dec UTC"],
  ];
  for (const [id, day] of rows) {
    const drawn = words(outline(account, { path: [id], unfolded }, { now: NOW, room }));
    assert.ok(drawn.includes(day), `the row «${id}» didn't open on «${day}»: ${drawn}`);
    assert.doesNotMatch(drawn, BARE_DAY, `the row «${id}» names a day with no clock: ${drawn}`);
    assert.doesNotMatch(drawn, TWICE_OR_RAW, `the row «${id}» says a day wrongly: ${drawn}`);
  }
});

it("the scan for a day said wrongly finds UTC said twice, and a day as the record writes it", () => {
  assert.match("on 8 Dec UTC UTC", TWICE_OR_RAW, "UTC said twice was passed");
  assert.match("the oldest 2026-11-11", TWICE_OR_RAW, "a day as the record writes it was passed");
  assert.doesNotMatch("1 to 10 Dec UTC", TWICE_OR_RAW, "a span said rightly was refused");
});

it("a span of kept days says UTC once, at its end, and a day that is none as written", () => {
  assert.equal(keptSpan("2026-12-01", "2026-12-10"), "1 to 10 Dec UTC", "one month is said once");
  assert.equal(keptSpan("2026-11-28", "2026-12-03"), "28 Nov to 3 Dec UTC", "two months, both");
  assert.equal(keptSpan("2026-12-10", "2026-12-10"), "10 Dec UTC", "one day is no span");
  assert.equal(keptSpan("2025-12-10", "2026-12-10"), "10 Dec UTC", "nor is one said alike");
  assert.equal(keptSpan("2026-11-28", "soon"), "28 Nov UTC to soon", "a day keeps its clock");
  assert.equal(keptSpan("once", "2026-12-03"), "once to 3 Dec UTC", "what is no day has none");
  // What is no day may read as the day beside it would be said: that day keeps its clock.
  assert.equal(keptSpan("2026-12-03", "3 Dec"), "3 Dec UTC to 3 Dec", "a day beside its like");
  assert.equal(keptSpan("3 Dec", "2026-12-03"), "3 Dec to 3 Dec UTC", "and its like before it");
  assert.equal(keptSpan("soon", "soon"), "soon", "one thing that is no day is said once");
});

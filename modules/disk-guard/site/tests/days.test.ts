// Every day the page names says whose clock it is by: a day the guard kept
// says UTC, and a moment says its time by this machine's clock. Here the
// day's account, which keeps ten days, a span of them, a fullest day and a
// day written most, is drawn with each of its rows opened and read for a
// day with no clock named; and the pattern that reads it is shown to find
// such a day, so a scan that finds none is one that could have.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { DRIVE, HOLD, MORE, WITHIN } from "../outline.ts";
import { keptSpan } from "../words.ts";
import { read } from "./day.ts";
import { BARE_DAY, NOW, words } from "./drawn.ts";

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

it("no row of the day's account, opened, names a day without its clock", () => {
  const account = read();
  const room = { wide: 960, rem: 16 };
  const unfolded = new Set([WITHIN, MORE]);
  for (const id of ["", HOLD, "class:swap files", DRIVE]) {
    const drawn = words(outline(account, { path: [id], unfolded }, { now: NOW, room }));
    assert.doesNotMatch(drawn, BARE_DAY, `the row «${id}» names a day with no clock: ${drawn}`);
  }
  const swap = words(
    outline(account, { path: ["class:swap files"], unfolded }, { now: NOW, room }),
  );
  const drive = words(outline(account, { path: [DRIVE], unfolded }, { now: NOW, room }));
  assert.ok(swap.includes("Fullest"), "the swap files' row didn't open on its fullest day");
  assert.ok(drive.includes("1 to 10 Dec UTC"), "the drive's row didn't open on its days' span");
});

it("a span of kept days says UTC once, at its end, and a day that is none as written", () => {
  assert.equal(keptSpan("2026-12-01", "2026-12-10"), "1 to 10 Dec UTC", "one month is said once");
  assert.equal(keptSpan("2026-11-28", "2026-12-03"), "28 Nov to 3 Dec UTC", "two months, both");
  assert.equal(keptSpan("2026-12-10", "2026-12-10"), "10 Dec UTC", "one day is no span");
  assert.equal(keptSpan("2026-11-28", "soon"), "28 Nov UTC to soon", "a day keeps its clock");
  assert.equal(keptSpan("once", "2026-12-03"), "once to 3 Dec UTC", "what is no day has none");
});

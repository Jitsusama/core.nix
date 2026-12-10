// The words the disk's page says a disk in: its sizes as the guard's own
// command says them, the moments its figures are from, and the sentence it
// opens on, for the day in day.ts and for the ways a disk can stand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  dayOf,
  gib,
  headline,
  lede,
  setPoint,
  share,
  sinceSaid,
  size,
  stamps,
  standingSaid,
  when,
} from "../words.ts";
import { at, GIB, read, theDay, told } from "./day.ts";

/** The afternoon of the day the account was read on, on this machine's clock. */
const NOW = at("2026-12-10T14:05");

/** The day's record, read and counted at moments on this machine's clock. */
function day(more: { readonly [field: string]: unknown } = {}) {
  return read(told({ read_at: NOW - 60, counted_at: at("2026-12-10T06:32"), ...more }));
}

/** The day's budgets with the class `name` allowed `may` GiB. */
function allowing(name: string, may: number): unknown {
  return (theDay()["budgets"] as { class: string | null }[]).map((held) =>
    held.class === name ? { ...held, budget_bytes: may * GIB } : held,
  );
}

/** The day's budgets with every class allowed all it holds, and every folder too. */
function allWithin(): unknown {
  return (theDay()["budgets"] as { on: string; bytes: number }[]).map((held) =>
    held.on === "healthy" || held.on === "used" ? held : { ...held, budget_bytes: held.bytes },
  );
}

it("a size reads as the guard's command says it, in binary units to a tenth", () => {
  assert.deepEqual(
    [143.3 * GIB, 0.9 * GIB, 1.83e12, 512, 0].map(size),
    ["143.3 GiB", "921.6 MiB", "1.7 TiB", "512 B", "0 B"],
    "each size takes the largest unit it fills, to a tenth",
  );
  assert.deepEqual(
    [143.3 * GIB, 0, 0.01 * GIB, 1907.3 * GIB].map(gib),
    ["143.3", "0", "under 0.1", "1,907.3"],
    "a column's figure is GiB alone: nothing as 0, and never a tenth rounded away",
  );
});

it("a measured share keeps its tenth, and a share that was set gains no zero", () => {
  assert.equal(share(659.4, 952.9), "69.2%", "a measured share is to a tenth of a percent");
  assert.equal(setPoint(667.03, 952.9), "70%", "a line set at 70% reads as 70%");
  assert.equal(setPoint(233, 952.9), "24.5%", "a line that isn't a whole percent keeps its tenth");
});

it("a moment is said by the clock today, and with its day before that", () => {
  assert.equal(when(at("2026-12-10T06:32"), NOW), "at 06:32", "today is a bare time");
  assert.equal(
    when(at("2026-12-09T23:40"), NOW),
    "yesterday at 23:40",
    "the day before is yesterday",
  );
  assert.equal(when(at("2026-12-07T06:32"), NOW), "on 7 Dec at 06:32", "an older day is dated");
  assert.equal(
    when(at("2025-12-31T06:32"), NOW),
    "on 31 Dec 2025 at 06:32",
    "another year's day carries its year",
  );
  assert.equal(dayOf("2026-12-08"), "8 Dec", "a day the guard kept is said without its year");
});

it("the sentence says how full the disk is and how many are over", () => {
  assert.deepEqual(
    headline(day()),
    { lead: "69.2% full,", turn: "four over." },
    "the day's disk is 69.2% full with four classes past their lines",
  );
});

it("the sentence says all within once nothing is past its line", () => {
  assert.deepEqual(
    headline(day({ budgets: allWithin() })),
    { lead: "69.2% full,", turn: "all within." },
    "with every class and folder within its line, the turn says so",
  );
});

it("the sentence leads with the disk's own line once the disk is past it", () => {
  const used = 700 * GIB;
  const account = day({ used_bytes: used, free_bytes: 952.9 * GIB - used });
  assert.deepEqual(
    headline(account),
    { lead: "73.5% full,", turn: "past your line." },
    "a disk past Joel's line says that before any class",
  );
  assert.equal(
    lede(account, NOW),
    "The disk holds 700.0 GiB, 33.0 past your 70% line. " +
      "Four classes are past their own too, rest of home furthest, by 79.2 GiB. " +
      "One folder is past its own line too.",
    "the lede should say how far past the line the disk is, then count the classes over",
  );
});

it("the sentence counts folders where only a folder is over", () => {
  const within = (allWithin() as { on: string; bytes: number }[]).map((held) =>
    held.on === "item" ? { ...held, budget_bytes: GIB } : held,
  );
  assert.deepEqual(
    headline(day({ budgets: within })),
    { lead: "69.2% full,", turn: "one folder over." },
    "a folder past what each may hold is over, though its class is within",
  );
});

it("the sentence says a disk not yet counted, and one held to no line", () => {
  const swap = (theDay()["classes"] as { name: string }[]).filter(
    (each) => each.name === "swap files",
  );
  const uncounted = day({ counted_at: null, classes: swap, budgets: [] });
  assert.equal(headline(uncounted).turn, "not yet counted.", "no count, so no class to judge");
  const unread = day({ budgets: null, budgets_unread: "the config wouldn't read" });
  assert.equal(headline(unread).turn, "held to no line.", "no budgets read, so no line to hold to");
});

it("the lede says the disk against Joel's line, then the class furthest past its own", () => {
  const said = lede(day(), NOW);
  assert.equal(
    said,
    "The disk holds 659.4 GiB, 7.6 under your 70% line. " +
      "Furthest past its own: rest of home, by 79.2 GiB. One folder is past its own line too.",
    "the day's lede should say the line, the worst class and the folder",
  );
  assert.ok(said.split(" ").length <= 40, "a lede stays under forty words");
});

it("the lede names the one class over where only one is", () => {
  const budgets = (allWithin() as { class: string | null; on: string }[]).map((held) =>
    held.class === "caches" && held.on === "class" ? { ...held, budget_bytes: 10 * GIB } : held,
  );
  assert.equal(
    lede(day({ budgets }), NOW),
    "The disk holds 659.4 GiB, 7.6 under your 70% line. Past its own line: caches, by 9.4 GiB.",
    "one class over is said as the one, not the furthest of several",
  );
});

it("the lede says a count that has missed a night is old, in place of its folders", () => {
  const stale = day({ counted_at: at("2026-12-07T06:32") });
  assert.equal(
    lede(stale, NOW),
    "The disk holds 659.4 GiB, 7.6 under your 70% line. " +
      "Furthest past its own: rest of home, by 79.2 GiB. The count is three nights old.",
    "an old count is the third thing said, and the lede says three at the most",
  );
});

it("the stamps say when the disk was read and when its classes were counted", () => {
  assert.equal(
    stamps(day(), NOW),
    "Disk read at 14:04 · classes counted at 06:32",
    "a morning's count and a reading a minute old are both today's",
  );
  assert.equal(
    stamps(day({ counted_at: at("2026-12-07T06:32") }), NOW),
    "Disk read at 14:04 · classes counted on 7 Dec at 06:32, three nights ago",
    "a count that missed a night says how many",
  );
  assert.equal(
    stamps(day({ counted_at: null, read_at: null }), NOW),
    "Disk read · classes not yet counted",
    "a disk never counted says so, and a reading with no time claims none",
  );
});

it("a row's state is a word with by how much", () => {
  const rows = new Map(day().cargo.map((row) => [row.name, standingSaid(row)]));
  assert.deepEqual(
    ["rest of home", "swap files", "Nix store", "the filesystem's own"].map((name) =>
      rows.get(name),
    ),
    ["over by 79.2", "at its line", "within, 4.3 to spare", "no line set"],
    "over, at its line, within and held to nothing should each be said",
  );
  assert.equal(
    rows.get("the yard's trees"),
    "within, one folder over",
    "a class within its line with a folder past its own says the folder",
  );
  const caches = day({ budgets: allowing("caches", 19) }).cargo.find(
    (row) => row.name === "caches",
  );
  assert.equal(caches && standingSaid(caches), "over by 0.4", "a row newly past its line is over");
});

it("a line passed says since when, as far as the days kept say", () => {
  const { budget } = day();
  assert.equal(
    budget && sinceSaid(budget),
    "Past it on each of the 30 days its use is kept for, the oldest 11 Nov.",
    "a line past on every day kept says how many those are",
  );
  const within = (theDay()["budgets"] as { on: string }[]).map((held) =>
    held.on === "used"
      ? {
          ...held,
          last_within: "2026-12-02",
          days_past_since: 7,
          days_past: null,
          past_each_day_since: null,
        }
      : held,
  );
  const since = day({ budgets: within }).budget;
  assert.equal(
    since && sinceSaid(since),
    "Last within it on 2 Dec, and past it on each of the 7 days kept since.",
    "a line last kept says the day, and the days kept since",
  );
});

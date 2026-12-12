// What the outline lists of a disk and what each row says before it's
// opened: the hold first, the rows past a line with the furthest first, the
// rows inside their lines behind their fold, nine listed before the rest
// fold again, and the drive's phrase, for the day in day.ts and for the
// ways a disk can stand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { logOf } from "../drive.ts";
import {
  driveLife,
  driveSaid,
  holdSaid,
  largestOf,
  lineSet,
  listedOf,
  MORE,
  moreSaid,
  NIX_STORE,
  withinHolds,
  withinSaid,
} from "../outline.ts";
import { size } from "../words.ts";
import { GIB, read, theDay, told } from "./day.ts";
import { NOW, withDrive } from "./drawn.ts";

/** Nothing opened and nothing unfolded, as the page opens. */
const AT_REST = { path: [], unfolded: new Set<string>() };

/** The day's disk with `used` bytes in use. */
function using(used: number) {
  return read(told({ used_bytes: used, free_bytes: 952.9 * GIB - used }));
}

it("the rows past a line come the furthest past first, then those with only a folder past its", () => {
  const { past } = listedOf(read(), AT_REST);
  assert.deepEqual(
    past.map((row) => row.name),
    [
      "rest of home",
      "cargo's builds",
      "the yard's git store",
      "quests' scratch",
      "the yard's trees",
    ],
    "by how far past, not by size: the git store holds most and is third",
  );
});

it("the rows inside their lines stand behind one fold, the largest first, nine listed", () => {
  const account = read();
  const { within } = listedOf(account, AT_REST);
  assert.equal(within.folds, true, "classes are among them, so they fold");
  assert.deepEqual(
    within.rows.slice(0, 3).map((row) => row.name),
    ["swap files", "Nix store", "the filesystem's own"],
    "the largest first, the lines beside the classes among them",
  );
  assert.deepEqual([within.rows.length, within.listed.length, within.more], [17, 9, 8]);
  assert.equal(withinSaid(within.rows), "14 classes, the largest swap files");
  assert.equal(size(withinHolds(within.rows)), "344.7 GiB", "the fold weighs what its rows hold");
  assert.equal(moreSaid(within), "and 8 more, each under 4 GiB", "the largest hidden holds 3.2");
  assert.equal(
    account.cargo.length,
    1 + within.rows.length + 4,
    "with the rows past a line they are every row of the disk",
  );
});

it("the second fold opened lists every row, and a row on the open path is listed whatever its size", () => {
  const account = read();
  const all = listedOf(account, { path: [], unfolded: new Set([MORE]) }).within;
  assert.deepEqual([all.listed.length, all.more], [17, 0], "opened, none waits behind it");
  const kept = listedOf(account, { path: ["class:package stores"], unfolded: new Set() }).within;
  assert.ok(
    kept.listed.some((row) => row.name === "package stores"),
    "a row that is open is never folded away under the reader",
  );
  assert.equal(kept.listed.length, 9, "and it takes one of the nine places");
});

it("rows with no class among them stand as they are, behind no fold", () => {
  const account = read(told({ classes: [], budgets: [], counted_at: null }));
  const { past, within } = listedOf(account, AT_REST);
  assert.deepEqual(past, [], "nothing is past a line where none is set");
  assert.equal(within.folds, false, "a fold of no class would stand for nothing");
  assert.deepEqual(
    within.rows.map((row) => row.kind),
    ["own", "between", "uncounted"],
    "the three lines beside the classes, each a row of its own",
  );
});

it("the hold says how full the disk is, then how it stands to your line", () => {
  assert.deepEqual(holdSaid(read()), {
    asks: "",
    rest: "69.2% full · 7.6 GiB under your line",
  });
  assert.equal(lineSet(read()), "at 70%", "and the line is said where it was set");
  assert.deepEqual(
    holdSaid(using(680 * GIB)),
    { asks: "13.0 GiB past your line", rest: "71.4% full" },
    "past the line is said in gold, apart",
  );
  // Nearer the line than a tenth can say, to either side, is at it: never "0 B under".
  for (const near of [667.03 * GIB - 2 ** 20, 667.03 * GIB + 2 ** 20]) {
    assert.equal(holdSaid(using(near)).rest, "70.0% full · at your line");
    assert.equal(holdSaid(using(near)).asks, "", "and nothing so near is past it");
  }
  const lines = (theDay()["budgets"] as { on: string }[]).filter((each) => each.on !== "healthy");
  assert.equal(
    holdSaid(read(told({ budgets: lines }))).rest,
    "69.2% full · held to no line",
    "a disk its machine sets no line for says so",
  );
});

it("every crate is drawn against the most any row of the disk holds", () => {
  assert.equal(size(largestOf(read())), "143.3 GiB", "the yard's git store holds most");
});

it("the drive says what it was written a day and how much of its rated life is used", () => {
  const log = logOf(read().days, NOW);
  assert.ok(log, "the day keeps ten days of one drive");
  assert.equal(driveSaid(log), "1.7 TiB a day · 11 in 100 of its life");
  assert.equal(size(driveLife(log) ?? 0), "63.3 TiB", "its figure is what it was written in all");
  const two = logOf(read(told({ written: withDrive("sda", 10 * GIB) })).days, NOW);
  assert.ok(two, "a second drive on every day is a drive of the log");
  assert.equal(driveSaid(two), "2 drives · 1.7 TiB a day", "several are counted, and summed");
});

it("what keeps the Nix store is a row of its own only where no class is the store's", () => {
  assert.equal(listedOf(read(), AT_REST).store, false, "the day has a class named Nix store");
  const classes = (theDay()["classes"] as { name: string }[]).filter(
    (each) => `class:${each.name}` !== NIX_STORE,
  );
  assert.equal(
    listedOf(read(told({ classes })), AT_REST).store,
    true,
    "with none, it stands apart",
  );
  assert.equal(
    listedOf(read(told({ classes, store: null })), AT_REST).store,
    false,
    "and a store the guard never read is no row",
  );
});

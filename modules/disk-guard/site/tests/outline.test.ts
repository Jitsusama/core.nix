// What the outline lists of a disk and what each row says before it's
// opened: the hold first, the rows past a line with the furthest first, the
// rows inside their lines behind their fold, nine listed before the rest
// fold again, the classes held to no line apart from them, and the drive's
// phrase, for the day in day.ts and for the ways a disk can stand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { logOf } from "../drive.ts";
import {
  behind,
  driveLife,
  driveSaid,
  foldedHolds,
  foldedSaid,
  HOLD,
  holdSaid,
  largestOf,
  lineSet,
  listedOf,
  MORE,
  moreSaid,
  NIX_STORE,
  UNHELD,
  UNHELD_MORE,
  WITHIN,
} from "../outline.ts";
import { size } from "../words.ts";
import { at, GIB, read, theDay, told } from "./day.ts";
import { NOW, withDrive, written } from "./drawn.ts";

/** Nothing opened and nothing unfolded, as the page opens. */
const AT_REST = { path: [], unfolded: new Set<string>() };

/** A budget as the day tells one: what it is on, and the class it names where it names one. */
interface Held {
  on: string;
  class: string | null;
}

/** The day's budgets, less every one that names a class among `names`. */
function without(names: readonly string[]): Held[] {
  return (theDay()["budgets"] as Held[]).filter(
    (held) => held.class === null || !names.includes(held.class),
  );
}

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
  assert.equal(foldedSaid(within.rows), "14 classes, the largest swap files");
  assert.equal(size(foldedHolds(within.rows)), "344.7 GiB", "the fold weighs what its rows hold");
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
  const { past, within, unheld } = listedOf(account, AT_REST);
  assert.deepEqual(past, [], "nothing is past a line where none is set");
  assert.deepEqual(
    [within.folds, unheld.folds],
    [false, false],
    "a fold of no class would stand for nothing",
  );
  assert.deepEqual(within.rows, [], "and none of them is within a line, where none is set");
  assert.deepEqual(
    unheld.listed.map((row) => row.kind),
    ["own", "between", "uncounted"],
    "the three lines beside the classes, each a row of its own",
  );
});

it("with no class held to a line, every class stands behind a fold of those held to none", () => {
  const unset = (theDay()["budgets"] as Held[]).filter((held) => held.on === "healthy");
  for (const [why, record] of [
    [
      "what the machine holds the disk to couldn't be read",
      { budgets: null, budgets_unread: true },
    ],
    ["its machine sets no class a line", { budgets: unset }],
  ] as const) {
    const { past, within, unheld } = listedOf(read(told(record)), AT_REST);
    assert.deepEqual(past, [], `${why}, so no row is past one`);
    assert.deepEqual(
      [within.folds, within.rows.length],
      [false, 0],
      `${why}, so no row is said as within one`,
    );
    assert.equal(unheld.folds, true, "nineteen classes are too many to stand as rows");
    assert.deepEqual([unheld.rows.length, unheld.listed.length, unheld.more], [22, 9, 13]);
    assert.equal(foldedSaid(unheld.rows), "19 classes, the largest the yard's git store");
    assert.equal(size(foldedHolds(unheld.rows)), "659.4 GiB", "all the disk has in use");
    assert.equal(moreSaid(unheld), "and 13 more, each under 19 GiB");
    const all = listedOf(read(told(record)), { path: [], unfolded: new Set([UNHELD_MORE]) });
    assert.deepEqual([all.unheld.listed.length, all.unheld.more], [22, 0], "its own second fold");
  }
});

it("a class held to no line is no row of those within theirs: few stand as rows, more fold", () => {
  const two = listedOf(read(told({ budgets: without(["caches", "checkouts"]) })), AT_REST);
  assert.equal(
    foldedSaid(two.within.rows),
    "12 classes, the largest swap files",
    "the fold of those within their lines counts only the classes held to one",
  );
  assert.deepEqual(
    [two.unheld.folds, two.unheld.listed.map((row) => row.name)],
    [false, ["caches", "checkouts"]],
    "two held to none stand as rows of their own",
  );
  assert.ok(
    two.within.rows.some((row) => row.kind === "own"),
    "the lines beside the classes stay behind the fold, so its rows still sum",
  );
  const four = ["caches", "checkouts", "rest of system", "logs and journal"];
  const three = listedOf(read(told({ budgets: without(four.slice(0, 3)) })), AT_REST);
  assert.deepEqual(
    [three.unheld.folds, three.unheld.listed.length],
    [false, 3],
    "three are as many as stand as rows of their own",
  );
  const { within, unheld } = listedOf(read(told({ budgets: without(four) })), AT_REST);
  assert.deepEqual(
    [unheld.folds, foldedSaid(unheld.rows), size(foldedHolds(unheld.rows))],
    [true, "4 classes, the largest caches", "46.8 GiB"],
    "past three they fold, behind a row of their own",
  );
  assert.equal(foldedSaid(within.rows), "10 classes, the largest swap files");
});

it("a row a reading puts behind a fold not opened names that fold, and its second where it is past nine", () => {
  const moved = read(told({ budgets: null, budgets_unread: true }));
  const open = { path: ["class:caches"], unfolded: new Set([WITHIN]) };
  assert.deepEqual(behind(read(), open, "class:caches"), [], "its fold is open as the day stands");
  assert.deepEqual(
    behind(moved, open, "class:caches"),
    [UNHELD],
    "open, it is kept listed, so only the fold it now stands behind is in its way",
  );
  const last = moved.cargo.filter((row) => row.kind === "class").at(-1)?.key ?? "";
  assert.deepEqual(
    behind(moved, AT_REST, last),
    [UNHELD, UNHELD_MORE],
    "the smallest class is past the nine listed, behind both",
  );
  assert.deepEqual(
    behind(moved, { path: [], unfolded: new Set([UNHELD, UNHELD_MORE]) }, last),
    [],
    "and behind neither once both are open",
  );
  const loose = read(told({ budgets: without(["caches", "checkouts"]) }));
  assert.deepEqual(behind(loose, AT_REST, "class:caches"), [], "a row of its own is behind none");
  assert.deepEqual(behind(moved, AT_REST, HOLD), [], "and so is a row that is no cargo");
  assert.deepEqual(behind(moved, AT_REST, "class:no such"), [], "or one the disk doesn't hold");
});

it("a fold names the largest class behind it, and never a line beside the classes", () => {
  // A disk not yet counted: the kernel's list gives its swap files, and nothing else is a class.
  const classes = (theDay()["classes"] as { name: string }[]).filter(
    (each) => each.name === "swap files",
  );
  const budgets = (theDay()["budgets"] as Held[]).filter(
    (held) => held.on === "healthy" || held.class === "swap files",
  );
  const account = { counted_at: null, uncounted_bytes: 400 * GIB, store: null };
  const { within, unheld } = listedOf(read(told({ ...account, classes, budgets })), AT_REST);
  assert.equal(within.rows[0]?.kind, "uncounted", "what none has counted is the largest row");
  assert.equal(foldedSaid(within.rows), "1 class, the largest swap files");
  assert.deepEqual(unheld.rows, [], "every row there is rides behind the one fold");
  // The same disk on a machine that sets no line: nothing is within one, and nothing folds.
  const unset = listedOf(read(told({ ...account, classes, budgets: [] })), AT_REST);
  assert.deepEqual(
    [unset.within.rows.length, unset.unheld.folds, unset.unheld.listed.map((row) => row.kind)],
    [0, false, ["uncounted", "class", "own", "between"]],
    "its one class stands with the lines beside it, each a row saying no line is set",
  );
});

it("a folder past its line puts its class among the rows past one, held to a line or to none", () => {
  const budgets = (theDay()["budgets"] as Held[]).filter(
    (held) => !(held.on === "class" && held.class === "the yard's trees"),
  );
  const { past, unheld } = listedOf(read(told({ budgets })), AT_REST);
  assert.equal(
    past.at(-1)?.name,
    "the yard's trees",
    "its folders are held to a line of their own",
  );
  assert.equal(past.at(-1)?.may, null, "though the class is held to none");
  assert.deepEqual(unheld.rows, [], "so it is no row of those held to no line");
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

it("a drive whose one day is still being written says that day's writes, and no mean", () => {
  const today = written().slice(-1);
  const first = logOf(read(told({ written: today })).days, at("2026-12-10T10:00"));
  assert.ok(first, "the first day the guard runs is a day of the log");
  assert.equal(
    driveSaid(first),
    "661.2 GiB on 10 Dec UTC, the one day kept · 11 in 100 of its life",
    "part of a day is said as that day's, never as what the drive is written a day",
  );
  const card = logOf(read(told({ written: withDrive("sda", 3 * GIB, ["2026-12-10"]) })).days, NOW);
  assert.ok(card, "a drive first seen today is a drive of the log");
  assert.equal(
    driveSaid(card),
    "2 drives · 1.7 TiB a day",
    "the mean is of the drive that has one",
  );
  const both = today.map((day) => ({
    ...day,
    disks: [...day.disks, { name: "sda", written_bytes: 3 * GIB }],
  }));
  const none = logOf(read(told({ written: both })).days, NOW);
  assert.ok(none, "two drives on the one day kept are drives of the log");
  assert.equal(driveSaid(none), "2 drives · 664.2 GiB on 10 Dec UTC, the one day kept");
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

// The drives' log reckoned for the drive's row: one drive over the days
// kept, two by their names, a drive there on only some days, one whose
// only day is still being written, its wear from one day, what the machine
// swapped out said once, a day after today left unsaid, and a day the
// daemon told as nothing left off.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { logOf } from "../drive.ts";
import { size } from "../words.ts";
import { at, GIB, read, theDay, told } from "./day.ts";
import { NOW, withDrive, written } from "./drawn.ts";

it("one drive is written a day the mean of the days before its newest, which is still open", () => {
  const log = logOf(read().days, NOW);
  const [drive] = log?.drives ?? [];
  assert.ok(log && drive, "the day keeps ten days of one drive");
  assert.deepEqual([log.drives.length, drive.name, drive.days.length], [1, "nvme0n1", 10]);
  assert.equal(size(drive.aDay), "1.7 TiB", "the nine days before the newest, averaged");
  assert.deepEqual(
    [size(drive.most.bytes), drive.most.day],
    ["2.2 TiB", "2026-12-08"],
    "the day it was written most is one of those nine",
  );
  assert.equal(drive.open, true, "its newest day is the newest kept, and still being written");
  assert.equal(log.span, "1 to 10 Dec UTC", "the days drawn are said as one span, UTC's");
});

it("a drive's wear is all three parts from the newest day that says them all", () => {
  const days = written();
  const newest = days.at(-1);
  assert.ok(newest, "the day keeps days");
  // The newest day says how worn the drive is, and not what it was written in its life.
  newest.disks = newest.disks.map(({ written_in_life_bytes: _, ...rest }) => rest);
  const [drive] = logOf(read(told({ written: days })).days, NOW)?.drives ?? [];
  assert.deepEqual(
    [drive?.worn?.day, drive?.worn?.usedPercent, drive?.worn?.hoursOn],
    ["2026-12-09", 11, 1145],
    "no figure of one day is dated by another's",
  );
});

it("two drives are followed by their names, and one there on only some days keeps its own", () => {
  const some = ["2026-12-03", "2026-12-04"];
  const log = logOf(read(told({ written: withDrive("sda", 10 * GIB, some) })).days, NOW);
  assert.deepEqual(
    log?.drives.map((drive) => drive.name),
    ["nvme0n1", "sda"],
    "in the order of their names",
  );
  const card = log?.drives[1];
  assert.deepEqual(
    card?.days.map((bytes) => bytes !== undefined),
    [false, false, true, true, false, false, false, false, false, false],
    "a day it wasn't there for keeps its place empty",
  );
  assert.deepEqual(
    [size(card?.aDay ?? 0), card?.open, card?.worn],
    ["10.0 GiB", false, undefined],
    "its mean is of the day before its own newest, which is closed, and it said no wear",
  );
});

it("a drive there for one day that is over says that day's writes as its day's", () => {
  const log = logOf(read(told({ written: withDrive("sda", 3 * GIB, ["2026-12-05"]) })).days, NOW);
  const card = log?.drives[1];
  assert.deepEqual(
    [size(card?.aDay ?? 0), card?.most?.day, card?.open],
    ["3.0 GiB", "2026-12-05", false],
  );
});

it("a drive whose one day is the newest kept has no day's writes yet, and that day is open", () => {
  // The first day the guard runs, at ten in the morning: the day is still being written.
  const first = logOf(read(told({ written: written().slice(-1) })).days, at("2026-12-10T10:00"));
  const [drive] = first?.drives ?? [];
  assert.ok(drive, "the one day kept holds the drive");
  assert.deepEqual(
    [drive.open, drive.aDay, drive.most],
    [true, undefined, undefined],
    "part of a day is no mean of days, and no day it was written most",
  );
  assert.deepEqual(
    [drive.newest.day, size(drive.newest.bytes)],
    ["2026-12-10", "661.2 GiB"],
    "what it has been written that day is kept as that day's",
  );
  assert.equal(first?.span, "10 Dec UTC");
  // A drive first seen today, beside one kept ten days.
  const log = logOf(read(told({ written: withDrive("sda", 3 * GIB, ["2026-12-10"]) })).days, NOW);
  const card = log?.drives[1];
  assert.deepEqual(
    [card?.open, card?.aDay, size(card?.newest.bytes ?? 0)],
    [true, undefined, "3.0 GiB"],
  );
  assert.equal(size(log?.drives[0]?.aDay ?? 0), "1.7 TiB", "the other's mean is its own");
});

it("what the machine swapped out is said once, of the newest day, where it swapped any", () => {
  const log = logOf(read().days, NOW);
  assert.deepEqual(
    [log?.swapped?.day, size(log?.swapped?.bytes ?? 0)],
    ["2026-12-10", "111.8 GiB"],
  );
  const days = written();
  const newest = days.at(-1);
  assert.ok(newest, "the day keeps days");
  newest.swapped_out_bytes = 0;
  assert.equal(logOf(read(told({ written: days })).days, NOW)?.swapped, undefined);
});

it("a day after today is left unsaid, and no day kept is no log", () => {
  const early = at("2026-12-08T14:05");
  const log = logOf(read().days, early);
  assert.equal(log?.span, "1 to 8 Dec UTC", "the clock's today ends the span, whatever is kept");
  assert.equal(log?.drives[0]?.days.length, 8);
  assert.equal(logOf(read(told({ written: [] })).days, NOW), undefined, "no day, no row");
  const months = withDrive("sda", GIB).map((day, at_) =>
    at_ === 0 ? { ...day, day: "2026-11-28" } : day,
  );
  assert.equal(
    logOf(read(told({ written: months })).days, NOW)?.span,
    "28 Nov to 10 Dec UTC",
    "a span across two months names both",
  );
});

it("a day the daemon told as nothing is left off with its sizes, and the others stay", () => {
  // The daemon tells a day that isn't written as one as nothing, and leaves its sizes.
  const days = written().map((each, nth) => (nth === 3 ? { ...each, day: null } : each));
  const peaks = (theDay()["swap_peaks"] as object[]).map((peak) => ({ ...peak, day: null }));
  const account = read(told({ written: days, swap_peaks: peaks }));
  assert.deepEqual(
    [account.days.length, account.peaks.length],
    [written().length - 1, 0],
    "a day or a peak with no day to say it under was kept",
  );
  assert.ok(
    !account.days.some((day) => day.day === written()[3]?.day),
    "the day told as nothing should be the one left off",
  );
});

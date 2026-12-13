// The drives' log reckoned for the drive's row: what each drive was written
// a day over the days the guard keeps, a drive followed from day to day by
// the name the kernel gives it, since a day holds only the drives that were
// there; the day it was written most; what it was written on its newest
// day, which is no day's writes while it is the newest kept; what it last
// said of its wear, all three parts from one day; and what memory the
// machine swapped out on the newest day, said once since it is no one
// drive's. Nothing here touches the page, so every case is tried in Node
// (tests/drive.test.ts).

import { type Day, upTo } from "./kept.ts";
import { dayOf, keptDay } from "./words.ts";

/** How many days the row draws at the most: the thirty the guard keeps. */
const KEPT = 30;

/** What a drive was written on one day. */
interface Written {
  readonly day: string;
  readonly bytes: number;
}

/** What a drive said of its wear on one day: all three parts of it, and the day. */
interface Worn {
  readonly day: string;
  readonly usedPercent: number;
  readonly writtenInLife: number;
  readonly hoursOn: number;
}

/** One drive over the days kept. */
interface Drive {
  /** The kernel's name for it. */
  readonly name: string;
  /** What it was written on each day kept, a day it wasn't there for left empty. */
  readonly days: readonly (number | undefined)[];
  /**
   * What it was written a day: the mean of the days before its newest, or that newest
   * day's where it is the only one and is over. Nothing where its one day is the newest
   * kept: that day is still being written, and part of a day is no day's writes.
   */
  readonly aDay: number | undefined;
  /** The day it was written most, of those the mean is taken over. */
  readonly most: Written | undefined;
  /** Its newest day, and what it was written on it. */
  readonly newest: Written;
  /** Whether its newest day is the newest kept, and so still being written. */
  readonly open: boolean;
  /** What it last said of its wear, where it has said all three parts on one day. */
  readonly worn: Worn | undefined;
}

/** The log as the drive's row draws it. */
interface Log {
  /** Every drive the days hold, in the order of their names. */
  readonly drives: readonly Drive[];
  /** The days drawn, as their bars' span is said: "1 to 10 Dec UTC". */
  readonly span: string;
  /** What the machine swapped out on the newest day, where it did and a drive was there. */
  readonly swapped: Written | undefined;
}

/**
 * The days from `first` to `last` as a strip's span is said: "1 to 10 Dec UTC", "28 Nov to
 * 3 Dec UTC". They are days the guard kept, so the span's last says whose clock both are by.
 */
function spanOf(first: string, last: string): string {
  const [from, to] = [dayOf(first), keptDay(last)];
  if (first === last) {
    return to;
  }
  const [date, month] = from.split(" ");
  const shared = month !== undefined && dayOf(last).endsWith(` ${month}`);
  return shared ? `${date} to ${to}` : `${from} to ${to}`;
}

/** What the drive `name` last said of its wear, from the newest day that holds all three. */
function wornOn(days: readonly Day[], name: string): Worn | undefined {
  for (const day of days.toReversed()) {
    const drive = day.drives.find((each) => each.name === name);
    const used = drive?.usedPercent ?? null;
    const life = drive?.writtenInLife ?? null;
    const hours = drive?.hoursOn ?? null;
    if (used !== null && life !== null && hours !== null) {
      return { day: day.day, usedPercent: used, writtenInLife: life, hoursOn: hours };
    }
  }
  return undefined;
}

/** The drive `name` over `days`, or nothing where no day holds it. */
function driveOf(days: readonly Day[], name: string): Drive | undefined {
  const written = days.map((day) => day.drives.find((each) => each.name === name)?.written);
  const told = days.flatMap((day, at) => {
    const bytes = written[at];
    return bytes === undefined ? [] : [{ day: day.day, bytes }];
  });
  const newest = told.at(-1);
  if (newest === undefined) {
    return undefined;
  }
  const open = newest.day === days.at(-1)?.day;
  const before = told.length > 1 || open ? told.slice(0, -1) : told;
  const sum = before.reduce((bytes, each) => bytes + each.bytes, 0);
  const none = before.length === 0;
  return {
    name,
    days: written,
    aDay: none ? undefined : sum / before.length,
    most: none ? undefined : before.reduce((one, other) => (other.bytes > one.bytes ? other : one)),
    newest,
    open,
    worn: wornOn(days, name),
  };
}

/**
 * The log of `kept`, the days an account holds, as far as `now`, in seconds since 1970:
 * the thirty newest, or nothing where no day holds a drive.
 */
function logOf(kept: readonly Day[], now: number): Log | undefined {
  const days = upTo(kept, now).slice(-KEPT);
  const names = [...new Set(days.flatMap((day) => day.drives.map((drive) => drive.name)))];
  names.sort((one, other) => one.localeCompare(other));
  const drives = names.map((name) => driveOf(days, name)).filter((drive) => drive !== undefined);
  const [first] = days;
  const last = days.at(-1);
  if (drives.length === 0 || first === undefined || last === undefined) {
    return undefined;
  }
  const swapped =
    last.swappedOut > 0 && last.drives.length > 0
      ? { day: last.day, bytes: last.swappedOut }
      : undefined;
  return { drives, span: spanOf(first.day, last.day), swapped };
}

export type { Drive, Log, Worn, Written };
export { logOf };

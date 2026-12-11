// What the guard keeps beside its count of a disk, as the disk's page reads
// it from the account: what each drive was written each day and what it
// last said of its wear, each drive known by the name the kernel gives it,
// since a day holds only the drives that were there; what memory the
// machine swapped out that day, which is no one drive's; the most swap in
// use each day; and what keeps the Nix store, each kind of root said by
// what it's for or else by its kind's name, never by a root's own link.

import type { Fields } from "../../local-sites/kit/records.ts";
import { number, object, text } from "../../local-sites/kit/records.ts";
import { count, listed } from "./read.ts";

/** A day as the guard names one: "2026-12-10". */
const DATED = /^\d{4}-\d{2}-\d{2}$/u;

/** What one drive was written in a day, and what it last said of its wear. */
interface Drive {
  /** The kernel's name for it, which is what makes it the same drive on another day. */
  readonly name: string;
  readonly written: number;
  readonly discarded: number | null;
  readonly usedPercent: number | null;
  readonly writtenInLife: number | null;
  readonly hoursOn: number | null;
}

/** One day of the drives' log, by the day in UTC. */
interface Day {
  readonly day: string;
  /** What memory the machine swapped out, to whichever drive or to none. */
  readonly swappedOut: number;
  /** The drives that were there that day, which needn't be another day's. */
  readonly drives: readonly Drive[];
}

/** The most swap in use on one day, and the most of it on the disk. */
interface Peak {
  readonly day: string;
  readonly used: number;
  readonly onDisk: number;
  readonly programs: number | null;
}

/** One kind of root that keeps the Nix store, said by what it's for. */
interface Keeper {
  /** The kind's name, as the machine declared it or the guard's own for the rest. */
  readonly name: string;
  readonly roots: number;
  readonly alone: number;
  readonly shared: number;
  readonly madeBy: string;
  readonly whatFor: string;
}

/** What keeps the Nix store, as the guard last read it. */
interface Store {
  readonly at: number;
  readonly paths: number;
  readonly bytes: number;
  readonly keepers: readonly Keeper[];
  readonly unrootedPaths: number;
  readonly unrooted: number;
  readonly shared: number;
}

/** A day's drives. One with no name can't be followed to another day, so it isn't kept. */
function drivesOf(day: Fields): readonly Drive[] {
  return listed(day, "disks").flatMap((disk) => {
    const name = text(disk, "name");
    const written = count(disk, "written_bytes");
    return name === undefined || written === undefined
      ? []
      : [
          {
            name,
            written,
            discarded: count(disk, "discarded_bytes") ?? null,
            usedPercent: count(disk, "used_percent") ?? null,
            writtenInLife: count(disk, "written_in_life_bytes") ?? null,
            hoursOn: count(disk, "hours_on") ?? null,
          },
        ];
  });
}

/** Each day of the drives' log, oldest first. */
function daysOf(record: Fields): readonly Day[] {
  const days = listed(record, "written").flatMap((said) => {
    const day = text(said, "day");
    return day === undefined
      ? []
      : [{ day, swappedOut: count(said, "swapped_out_bytes") ?? 0, drives: drivesOf(said) }];
  });
  return days.sort((one, other) => one.day.localeCompare(other.day));
}

/** The day `now`, in seconds since 1970, falls on in UTC, as the guard names its days. */
function dayAt(now: number): string {
  return new Date(now * 1000).toISOString().slice(0, 10);
}

/**
 * The days up to today's. The guard keeps a day dated after today, which a clock
 * that ran ahead left, and its command says none until the calendar reaches it;
 * neither does the page. A day that is no date is kept, and said as written.
 */
function upTo(days: readonly Day[], now: number): readonly Day[] {
  const today = dayAt(now);
  return days.filter((day) => !DATED.test(day.day) || day.day <= today);
}

function peaksOf(record: Fields): readonly Peak[] {
  return listed(record, "swap_peaks").flatMap((said) => {
    const day = text(said, "day");
    const used = count(said, "used_bytes");
    if (day === undefined || used === undefined) {
      return [];
    }
    const onDisk = count(said, "on_disk_bytes") ?? 0;
    return [{ day, used, onDisk, programs: count(said, "programs_bytes") ?? null }];
  });
}

/** What keeps the Nix store, none where the guard read none, the keeper of most alone first. */
function storeOf(record: Fields): Store | null {
  const said = object(record, "store");
  const at = said && number(said, "at");
  const paths = said && count(said, "paths");
  const bytes = said && count(said, "bytes");
  if (said === undefined || at === undefined || paths === undefined || bytes === undefined) {
    return null;
  }
  const keepers = listed(said, "kinds").map((kind) => ({
    name: text(kind, "name") ?? "",
    roots: count(kind, "roots") ?? 0,
    alone: count(kind, "alone_bytes") ?? 0,
    shared: count(kind, "shared_bytes") ?? 0,
    madeBy: text(kind, "made_by") ?? "",
    whatFor: text(kind, "for") ?? text(kind, "what_for") ?? "",
  }));
  keepers.sort((one, other) => other.alone - one.alone);
  return {
    at,
    paths,
    bytes,
    keepers,
    unrootedPaths: count(said, "unrooted_paths") ?? 0,
    unrooted: count(said, "unrooted_bytes") ?? 0,
    shared: count(said, "shared_bytes") ?? 0,
  };
}

export type { Day, Drive, Keeper, Peak, Store };
export { daysOf, peaksOf, storeOf, upTo };

// No test: what the tests of the page's markup share. The afternoon they
// read the day on, the day's log of its drives for a test to add a drive
// to, a row by its name, and markup read as the words a reader sees.

import type { Account, Cargo } from "../model.ts";
import { at, theDay } from "./day.ts";

/** The afternoon of the day the account was read on, on this machine's clock. */
const NOW = at("2026-12-10T14:05");

/**
 * A day named with no clock: «10 Dec» with no UTC after it, as a day the guard kept has,
 * and no time by this machine's clock, as a moment has, its year first where it says one.
 * The first day of a span is said by the clock its last names, «28 Nov to 3 Dec UTC», and
 * by none where the span's last names none.
 */
const BARE_DAY =
  /\b\d{1,2} (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\b(?! UTC| to \d{1,2} [A-Z][a-z]{2} UTC|(?: \d{4})?, \d\d:\d\d)/u;

/** A size in MiB, for an amount too small for the page's tenths of a GiB to say. */
const MIB = 2 ** 20;

/** One drive on one day, as the daemon tells it. */
interface Disk {
  name: string;
  written_bytes: number;
  [field: string]: unknown;
}

/** One day of the drives' log, as the daemon tells it. */
interface Written {
  day: string;
  swapped_out_bytes: number;
  disks: Disk[];
}

/** The day's log of its drives, afresh, for a test to change. */
function written(): Written[] {
  return theDay()["written"] as Written[];
}

/** The day's log with a drive named `name`, written `bytes` a day, on each of `on`. */
function withDrive(name: string, bytes: number, on?: readonly string[]): Written[] {
  return written().map((each) =>
    on === undefined || on.includes(each.day)
      ? { ...each, disks: [{ name, written_bytes: bytes }, ...each.disks] }
      : each,
  );
}

/** The row named `name` in `account`, which the day holds. */
function row(account: Account, name: string): Cargo {
  const found = account.cargo.find((each) => each.name === name);
  if (found === undefined) {
    throw new Error(`the account has no row named ${name}`);
  }
  return found;
}

/** `markup` as the words a reader sees, its tags and the space between them left out. */
function words(markup: string): string {
  return markup
    .replace(/<[^>]*>/gu, " ")
    .replace(/&#39;/gu, "'")
    .replace(/\s+/gu, " ")
    .replace(/ (['.,:])/gu, "$1")
    .trim();
}

export type { Written };
export { BARE_DAY, MIB, NOW, row, withDrive, words, written };

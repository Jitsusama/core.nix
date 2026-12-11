// No test: what the tests of the page's markup share. The afternoon they
// read the day on, the day's log of its drives for a test to add a drive
// to, a row by its name, and markup read as the words a reader sees.

import type { Account, Cargo } from "../model.ts";
import { at, theDay } from "./day.ts";

/** The afternoon of the day the account was read on, on this machine's clock. */
const NOW = at("2026-12-10T14:05");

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
export { MIB, NOW, row, withDrive, words, written };

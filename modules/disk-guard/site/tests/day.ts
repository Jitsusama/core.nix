// No test: a real day's account for the tests to read, the one the page's
// live test hands its stand-in daemon (disk-account.json): a laptop's 1 TB
// disk on 10 December 2026, 69.2% full, four classes past what they may
// hold. Its figures are that day's; the names of the classes its machine
// declared are made up, since core names nothing built on it.

import { readFileSync } from "node:fs";
import { Held } from "../../../local-sites/kit/records.ts";
import { type Account, accountsOf } from "../model.ts";

/** A GiB, the unit the day's figures are said in. */
const GIB = 2 ** 30;

/** A record as the daemon tells one: its key, and fields a test may change. */
interface Told {
  key: string;
  [field: string]: unknown;
}

/** The day's record, afresh each time, so a test may change its own. */
function theDay(): Told {
  const day = JSON.parse(readFileSync(new URL("./disk-account.json", import.meta.url), "utf8"));
  return day.kinds["disk-account"][0];
}

/** The day's record with `more` over its fields. */
function told(more: { readonly [field: string]: unknown } = {}): Told {
  return { ...theDay(), ...more };
}

/** What a watch holds once its first answer has told it `records`. */
function holding(records: readonly Told[]): Held {
  const held = new Held();
  held.took({ id: 2, records });
  return held;
}

/** The one account `record` reads as, which a test of a readable record expects. */
function read(record: Told = theDay()): Account {
  const [account] = accountsOf(holding([record])).accounts;
  if (account === undefined) {
    throw new Error(`${record.key} didn't read as an account`);
  }
  return account;
}

/** The moment `stamp` names on this machine's clock, as "2026-12-10T06:32", in seconds since 1970. */
function at(stamp: string): number {
  return new Date(stamp).getTime() / 1000;
}

export type { Told };
export { at, GIB, holding, read, theDay, told };

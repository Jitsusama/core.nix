// No test: a day's account for the tests to read, the one the page's live
// test hands its stand-in daemon (disk-account.json): a laptop's 1 TB disk
// on 10 December 2026, 69.2% full, four classes past what they may hold, in
// the shape the disk-account daemon tells (the tests' README says which).
// It is the disk as it stands straight after a count, its classes summing
// to what it stores; `since` moves it on to the ordinary daytime, when more
// has been written or cleared than the count knows. The names of the
// classes and kinds its machine declared are made up, since core names
// nothing built on it.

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

/** A Btrfs disk's lines as a record tells them, and each kind of chunk in them. */
interface Chunks {
  chunks_bytes: number;
  stored_bytes: number;
  empty_bytes: number;
}
interface Pool {
  unallocated_bytes: number;
  data: Chunks;
}

/**
 * The day's fields as the daemon reads the disk once `more` bytes more of data are
 * stored than at its count, or that many fewer where `more` is under nothing: written
 * or cleared by day. The disk's own figures move and its classes stay as counted, and
 * what none has counted is the guard's own remainder, which is never under nothing
 * (`uncounted`, modules/disk-guard/src/accounting.rs).
 */
function since(more: number): { readonly [field: string]: unknown } {
  const day = theDay();
  const sized = (field: string): number => day[field] as number;
  const pool = structuredClone(day["btrfs"] as Pool);
  pool.data.stored_bytes += more;
  pool.data.empty_bytes -= more;
  // Data past its chunks' empty room is cut new chunks from what's unallocated.
  const short = Math.max(0, -pool.data.empty_bytes);
  pool.data.empty_bytes += short;
  pool.data.chunks_bytes += short;
  pool.unallocated_bytes -= short;
  const lines = (day["lines"] as { name: string; bytes: number }[]).map((line) => {
    if (line.name === "data stored") {
      return { ...line, bytes: pool.data.stored_bytes };
    }
    if (line.name === "data chunks' empty room") {
      return { ...line, bytes: pool.data.empty_bytes };
    }
    return line.name === "unallocated" ? { ...line, bytes: pool.unallocated_bytes } : line;
  });
  return {
    used_bytes: sized("used_bytes") + more,
    free_bytes: sized("free_bytes") - more,
    divided_bytes: sized("divided_bytes") + more,
    uncounted_bytes: Math.max(0, sized("uncounted_bytes") + more),
    btrfs: pool,
    lines,
  };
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
export { at, GIB, holding, read, since, theDay, told };

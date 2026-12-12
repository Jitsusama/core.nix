// When things happened, as the page says it against the reading's own
// time. Every time here is written in the reader's own zone, with no offset,
// so the words are the same wherever the tests run. The zone is set half an
// hour off any whole one before when.ts loads, since a build runs in UTC,
// where a time read as UTC rather than the reader's own reads the same.

import assert from "node:assert/strict";
import { test as it } from "node:test";

process.env["TZ"] = "Asia/Kolkata";
const { age, clock, dayClock, leftWords } = await import("../when.ts");

const AT = "2026-11-19T10:00:00";

it("reads each time in the reader's own zone, not in UTC", () => {
  assert.deepEqual(
    [clock("2026-11-19T03:00:00", false), dayClock("2026-11-19T03:00:00", AT)],
    ["03:00", "03:00"],
    "a time early in the reader's day should keep its clock and its day",
  );
});

it("reads a clock to the second, or to the minute", () => {
  assert.equal(clock("2026-11-19T06:49:05"), "06:49:05", "a clock should keep its seconds");
  assert.equal(clock("2026-11-19T06:49:05", false), "06:49", "a clock asked should drop them");
});

it("says a time's day only off the reading's own", () => {
  const said = [
    dayClock("2026-11-19T06:49:00", AT),
    dayClock("2026-11-18T06:49:00", AT),
    dayClock("2026-11-20T06:49:00", AT),
    dayClock("2026-11-03T06:49:00", AT),
    dayClock("2025-11-03T06:49:00", AT),
    dayClock("2027-01-03T06:49:00", AT),
  ];
  assert.deepEqual(
    said,
    [
      "06:49",
      "yesterday at 06:49",
      "tomorrow at 06:49",
      "3 Nov at 06:49",
      "3 Nov 2025 at 06:49",
      "3 Jan 2027 at 06:49",
    ],
    "a time should carry its day only when that isn't the reading's, and its year likewise",
  );
});

it("says how long a lease has left, and when it ends", () => {
  const said = [
    leftWords("2026-11-19T11:30:00", AT),
    leftWords("2026-11-19T12:00:00", AT),
    leftWords("2026-11-19T10:05:00", AT),
    leftWords("2026-11-19T10:00:30", AT),
    leftWords("2026-11-19T09:00:00", AT),
    leftWords("not a time", AT),
    leftWords("2026-11-21T09:59:00", AT),
    leftWords("2026-11-21T10:00:00", AT),
    leftWords("2027-12-19T10:00:00", AT),
  ];
  assert.deepEqual(
    said,
    [
      "1\u00a0h 30\u00a0min left, until 11:30",
      "2\u00a0h left, until 12:00",
      "5\u00a0min left, until 10:05",
      "0\u00a0min left, until 10:00",
      "its time is up",
      "its time is up",
      "47\u00a0h 59\u00a0min left, until 21 Nov at 09:59",
      "2\u00a0days left, until 21 Nov at 10:00",
      "395\u00a0days left, until 19 Dec 2027 at 10:00",
    ],
    "a lease should count hours up to two days and days past them, or say its time is up, " +
      "with no figure parted from its unit where a line breaks",
  );
});

it("says an age short, by the minute, the hour and the day", () => {
  const said = [
    age("2026-11-19T09:59:50", AT),
    age("2026-11-19T09:48:00", AT),
    age("2026-11-19T08:00:00", AT),
    age("2026-11-17T10:00:00", AT),
    age("2026-11-19T10:05:00", AT),
    age(null, AT),
    age("no time", AT),
  ];
  assert.deepEqual(
    said,
    ["1m", "12m", "2h", "2d", "", "", ""],
    "an age is a minute at the least, and a time ahead or none says nothing",
  );
});

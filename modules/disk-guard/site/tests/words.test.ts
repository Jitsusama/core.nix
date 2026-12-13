// The words the disk's page says a disk in: its sizes as the guard's own
// command says them, the moments its figures are from, how a row stands
// against its line, and what is said of a daemon never heard, for the day
// in day.ts and for the ways a disk can stand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  countedSaid,
  keptDay,
  listed,
  margin,
  moment,
  setPoint,
  share,
  sinceSaid,
  size,
  standingSaid,
  unheardSaid,
  unheardStands,
} from "../words.ts";
import { at, GIB, nameless, read, theDay, told } from "./day.ts";

// What the skill's rest probe (modules/theme/web/skill/rest.js) counts as a word, a run of
// letters and digits, so a contraction is two; what it takes for a figure; and how many
// words with no figure among them make a line it names as one that explains.
const A_WORD = /[\p{L}\p{N}%]+/gu;
const A_FIGURE = /\p{Nd}/u;
const EXPLAINS = 8;

/** The afternoon of the day the account was read on, on this machine's clock. */
const NOW = at("2026-12-10T14:05");

/** The day's record, read and counted at moments on this machine's clock. */
function day(more: { readonly [field: string]: unknown } = {}) {
  return read(told({ read_at: NOW - 60, counted_at: at("2026-12-10T06:32"), ...more }));
}

/** A size in MiB, for an amount too small for the page's tenths of a GiB to say. */
const MIB = 2 ** 20;

/** What the day's row `name` holds. */
function holdsOf(name: string): number {
  return day().cargo.find((row) => row.name === name)?.holds ?? 0;
}

/** How the row `name` is said to stand once its class is allowed `may` bytes. */
function standingAt(name: string, may: number): string | undefined {
  const row = day({ budgets: allowing(name, may / GIB) }).cargo.find((each) => each.name === name);
  return row && standingSaid(row);
}

/** The day's budgets with the class `name` allowed `may` GiB. */
function allowing(name: string, may: number): unknown {
  return (theDay()["budgets"] as { class: string | null }[]).map((held) =>
    held.class === name ? { ...held, budget_bytes: may * GIB } : held,
  );
}

it("a size reads as the guard's command says it, in binary units to a tenth", () => {
  assert.deepEqual(
    [143.3 * GIB, 0.9 * GIB, 1.83e12, 512, 0].map(size),
    ["143.3 GiB", "921.6 MiB", "1.7 TiB", "512 B", "0 B"],
    "each size takes the largest unit it fills, to a tenth",
  );
  assert.deepEqual(
    [143.3 * GIB, 0.01 * GIB, 1907.3 * GIB].map(margin),
    ["143.3", "10.2 MiB", "1,907.3"],
    "how far from a line is in GiB alone, and a size with its unit where a tenth would round it away",
  );
});

// Each expectation is what `shown` in modules/disk-guard/src/units.rs writes for the
// same bytes, which is Rust's `{:.1}`: it parts no thousands, and rounds a value
// exactly between two tenths to the even one.
it("a size the command writes with four digits or on a tie reads the same here", () => {
  assert.deepEqual(
    [1010 * MIB, 1023.94 * GIB, 1000 * GIB].map(size),
    ["1010.0 MiB", "1023.9 GiB", "1000.0 GiB"],
    "a size from 1000 to 1023.9 of its unit has no comma, as the command writes none",
  );
  assert.deepEqual(
    [0.25 * GIB, 1.25 * GIB, 2.25 * GIB, 0.75 * GIB, 1.75 * GIB, 2.5 * GIB].map(size),
    ["256.0 MiB", "1.2 GiB", "2.2 GiB", "768.0 MiB", "1.8 GiB", "2.5 GiB"],
    "a size exactly between two tenths goes to the even one, as the command's does",
  );
  assert.equal(margin(1.25 * GIB), "1.2", "and how far from a line rounds as a size does");
});

it("a measured share keeps its tenth, and a share that was set gains no zero", () => {
  assert.equal(share(659.4, 952.9), "69.2%", "a measured share is to a tenth of a percent");
  assert.equal(setPoint(667.03, 952.9), "70%", "a line set at 70% reads as 70%");
  assert.equal(setPoint(233, 952.9), "24.5%", "a line that isn't a whole percent keeps its tenth");
});

it("a moment is said by the clock today, and with its day before that", () => {
  assert.equal(moment(at("2026-12-10T06:32"), NOW), "06:32", "today is a bare time");
  assert.equal(
    moment(at("2026-12-09T23:40"), NOW),
    "yesterday, 23:40",
    "the day before is yesterday",
  );
  assert.equal(moment(at("2026-12-07T06:32"), NOW), "7 Dec, 06:32", "an older day is dated");
  assert.equal(
    moment(at("2025-12-31T06:32"), NOW),
    "31 Dec 2025, 06:32",
    "another year's day carries its year",
  );
});

it("a day the guard kept says it is UTC's, and one that is no day is said as written", () => {
  assert.equal(keptDay("2026-12-08"), "8 Dec UTC", "a kept day is said by UTC, without its year");
  assert.equal(keptDay("last week"), "last week", "what is no day was given a clock's name");
});

it("a count is said by its moment, with how many nights old once it has missed one", () => {
  assert.equal(countedSaid(at("2026-12-10T06:32"), NOW), "06:32", "a morning's count is today's");
  assert.equal(
    countedSaid(at("2026-12-09T23:32"), NOW),
    "yesterday, 23:32",
    "last night's count has missed no night",
  );
  assert.equal(
    countedSaid(at("2026-12-07T06:32"), NOW),
    "7 Dec, 06:32, three nights ago",
    "a count that missed a night says how many",
  );
});

it("a row's state is a word with by how much", () => {
  const rows = new Map(day().cargo.map((row) => [row.name, standingSaid(row)]));
  assert.deepEqual(
    ["rest of home", "swap files", "Nix store", "the filesystem's own"].map((name) =>
      rows.get(name),
    ),
    ["over by 79.2", "at its line", "4.3 to spare", "no line set"],
    "over, at its line, within and held to nothing should each be said",
  );
  assert.equal(
    rows.get("the yard's trees"),
    "one folder is past its own line",
    "a class within its line with a folder past its own says the folder",
  );
  const caches = day({ budgets: allowing("caches", 19) }).cargo.find(
    (row) => row.name === "caches",
  );
  assert.equal(caches && standingSaid(caches), "over by 0.4", "a row newly past its line is over");
});

it("a class with folders past their line says how many, held to a line itself or to none", () => {
  const budgets = theDay()["budgets"] as { on: string; class: string | null }[];
  const trees = (held: { on: string; class: string | null }): boolean =>
    held.class === "the yard's trees";
  const said = (held: readonly object[]): string | undefined => {
    const row = day({ budgets: held }).cargo.find((each) => each.name === "the yard's trees");
    return row && standingSaid(row);
  };
  assert.equal(
    said(budgets.filter((held) => !(trees(held) && held.on === "class"))),
    "one folder is past its own line",
    "a folder is held to its line where its class is held to none, and that is said first",
  );
  const one = budgets.find((held) => trees(held) && held.on === "item");
  assert.equal(
    said([...budgets, { ...one, bytes: 1.2 * GIB }]),
    "two folders are past their own lines",
  );
  assert.equal(
    said(budgets.filter((held) => !trees(held))),
    "no line set",
    "and with no line on it or its folders it says so",
  );
});

it("a row nearer its line than a tenth can say is at it, never over or within by under 0.1", () => {
  const holds = holdsOf("caches");
  assert.deepEqual(
    [holds - 10 * MIB, holds + 10 * MIB, holds - 60 * MIB, holds + 60 * MIB].map((may) =>
      standingAt("caches", may),
    ),
    ["at its line", "at its line", "over by 0.1", "0.1 to spare"],
    "within a twentieth of a GiB is at the line, and past that says a tenth",
  );
});

it("a row on a line far under a GiB says by how much in a unit that can", () => {
  const said = (own: number): string | undefined => {
    const classes = (theDay()["classes"] as { name: string }[]).map((each) =>
      each.name === "caches" ? { ...each, own_bytes: own } : each,
    );
    const account = day({ classes, budgets: allowing("caches", (64 * MIB) / GIB) });
    const row = account.cargo.find((each) => each.name === "caches");
    return row && standingSaid(row);
  };
  assert.deepEqual(
    [110 * MIB, 66 * MIB, 30 * MIB].map(said),
    ["over by 46.0 MiB", "at its line", "34.0 MiB to spare"],
    "a class held to 64 MiB is over, at its line or within it, never by under 0.1",
  );
});

it("a class told with no name says no line is told, whether or not one is set", () => {
  const row = day(nameless(["rest of home"])).cargo.find((each) => !each.named);
  assert.equal(row && standingSaid(row), "no line told", "its budget names no class to match");
});

it("a class whose line couldn't be read is not judged, and a line beside the classes still has none", () => {
  const unread = { budgets: null, budgets_unread: true };
  const account = day({ ...nameless(["rest of home"]), ...unread });
  const said = (name: string): string | undefined => {
    const row = account.cargo.find((each) => each.name === name);
    return row && standingSaid(row, account.unjudged);
  };
  assert.equal(said("caches"), "not judged", "it is held to a line the page couldn't read");
  const unnamed = account.cargo.find((each) => each.kind === "class" && !each.named);
  assert.equal(unnamed && standingSaid(unnamed, account.unjudged), "not judged");
  assert.equal(said("the filesystem's own"), "no line set", "which can have no line");
});

it("a line passed says since when by its name, as far as the days kept say", () => {
  // The day's mark with days told is the guard's budget's: a mark is said by whichever name
  // it is given, so the same one stands in below where your line's words are tried.
  const { budget: mark } = day();
  assert.equal(
    mark && sinceSaid(mark, "your line"),
    "Past your line on each of the 30 days the disk's use is kept for, the oldest 11 Nov UTC.",
    "a mark past on every day kept says how many those are, by the name given",
  );
  const oneDay = (theDay()["budgets"] as { on: string }[]).map((held) =>
    held.on === "used" ? { ...held, days_past: 1, past_each_day_since: "2026-12-09" } : held,
  );
  const lone = day({ budgets: oneDay }).budget;
  assert.equal(
    lone && sinceSaid(lone, "the guard's budget"),
    "Past the guard's budget on 9 Dec UTC, the one day the disk's use is kept for.",
    "a line past on the one day kept says that day, and no count of days",
  );
  const within = (theDay()["budgets"] as { on: string }[]).map((held) =>
    held.on === "used"
      ? {
          ...held,
          last_within: "2026-12-02",
          days_past_since: 7,
          days_past: null,
          past_each_day_since: null,
        }
      : held,
  );
  const last = day({ budgets: within }).budget;
  assert.equal(
    last && sinceSaid(last, "your line"),
    "Last within your line on 2 Dec UTC, and past it on each of the 7 days kept since.",
    "a line last kept says the day, and the days kept since",
  );
  assert.equal(
    last && sinceSaid(last, "the guard's budget"),
    "Last within the guard's budget on 2 Dec UTC, and past it on each of the 7 days kept since.",
    "a line is named once, and «it» after",
  );
  assert.equal(
    mark && sinceSaid(mark, "the guard's budget"),
    "Past the guard's budget on each of the 30 days the disk's use is kept for, the oldest 11 Nov UTC.",
    "the guard's budget is said by its own name",
  );
  const since = (after: number) =>
    day({
      budgets: within.map((held) =>
        held.on === "used" ? { ...held, days_past_since: after } : held,
      ),
    }).budget;
  const today = since(0);
  assert.equal(
    today && sinceSaid(today, "the guard's budget"),
    "Last within the guard's budget on 2 Dec UTC.",
    "a line last kept with no day kept since says the day alone",
  );
  const oneSince = since(1);
  assert.equal(
    oneSince && sinceSaid(oneSince, "your line"),
    "Last within your line on 2 Dec UTC, and past it on the one day kept since.",
    "one day kept since is said as the one day, and no count of days",
  );
});

it("names are listed as a sentence lists them", () => {
  assert.equal(listed([]), "", "no name said something");
  assert.equal(listed(["/"]), "/", "one name wasn't said alone");
  assert.equal(listed(["/", "/home"]), "/ and /home", "two weren't joined by and");
  assert.equal(listed(["/", "/home", "/nix"]), "/, /home and /nix", "three weren't listed");
});

it("a daemon never heard is said by why: its socket isn't there, or it didn't answer", () => {
  const socket = "/run/user/1000/daemons/disk-account.sock doesn't answer";
  assert.equal(
    unheardSaid(`${socket}: No such file or directory (os error 2)`),
    "Its daemon's socket isn't there, so there is no account to draw.",
    "a socket that isn't there is said as that, and never as a machine that runs no daemon",
  );
  for (const reason of [
    `${socket}: Connection refused (os error 111)`,
    `${socket}: Is a directory (os error 21)`,
    // What a daemon that was reached may say as it refuses, the server's own words among
    // it: none is the server's line for a socket that isn't there.
    "the watch was refused: the disk at / isn't there (os error 2)",
    `the watch was refused: ${socket}: No such file or directory (os error 2)`,
    `${socket}: No such file or directory (os error 2), or so its daemon said`,
    "/ isn't there (os error 2)",
    "its daemon didn't answer",
    undefined,
  ]) {
    assert.equal(
      unheardSaid(reason),
      "Its daemon isn't answering on this machine.",
      `a daemon that is there and said "${reason}" is one that isn't answering`,
    );
  }
});

it("the foot of a daemon never heard says why, without the socket's path", () => {
  const socket = "/run/user/1000/daemons/disk-account.sock doesn't answer";
  const stands: readonly (readonly [string, string])[] = [
    [`${socket}: No such file or directory (os error 2)`, "No daemon to reach here."],
    [
      `${socket}: Connection refused (os error 111)`,
      "Not reaching its daemon: Connection refused (os error 111).",
    ],
    [
      "the watch was refused: the disk at / isn't there (os error 2)",
      "Its daemon isn't answering: the watch was refused: the disk at / isn't there (os error 2).",
    ],
    // The two reasons the kit gives where the server gave none (kit/feed.ts): of a
    // watch said broken, which says no more than the line's opening, and of one refused.
    ["its daemon didn't answer", "Its daemon isn't answering."],
    ["the feed refused the watch", "Its daemon isn't answering: the feed refused the watch."],
    // The server's reason for a daemon that holds the connection and says nothing says what
    // the opening would, so it is said once and shorter. Only the server's words whole are
    // said so: anything longer, which nothing sends, is said as any other reason is.
    [
      "the daemon took the connection and hasn't answered",
      "Connected, and its daemon hasn't answered.",
    ],
    [
      "the daemon took the connection and hasn't answered the disk at /",
      "Its daemon isn't answering: the daemon took the connection and hasn't answered the disk at /.",
    ],
  ];
  for (const [reason, said] of stands) {
    const line = unheardStands(reason);
    assert.equal(line, said, `a daemon never heard for "${reason}" stands as "${line}"`);
    assert.ok(
      !(line.includes("how it stood") || line.includes(".sock")),
      `"${line}" says the socket's path, or that something stood where nothing was drawn`,
    );
  }
});

it("the foot's own sentences for a daemon never heard stay short of a line that explains", () => {
  const words = (line: string) => line.toLowerCase().match(A_WORD)?.length ?? 0;
  const socket = "/run/user/1000/daemons/disk-account.sock doesn't answer";
  for (const reason of [
    undefined,
    "its daemon didn't answer",
    "the daemon took the connection and hasn't answered",
    `${socket}: No such file or directory (os error 2)`,
  ]) {
    const line = unheardStands(reason);
    assert.ok(!A_FIGURE.test(line), `"${line}" holds a figure, so the probe passes it by that`);
    assert.ok(
      words(line) < EXPLAINS,
      `"${line}" is ${words(line)} words to the probe, a line that explains`,
    );
  }
});

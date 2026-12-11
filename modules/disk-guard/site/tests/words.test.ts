// The words the disk's page says a disk in: its sizes as the guard's own
// command says them, the moments its figures are from, and the sentence it
// opens on, for the day in day.ts and for the ways a disk can stand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  dayOf,
  gib,
  headline,
  lede,
  listed,
  mountSaid,
  setPoint,
  share,
  sinceSaid,
  size,
  stamps,
  standingSaid,
  unheardSaid,
  unheardStands,
  when,
} from "../words.ts";
import { at, GIB, nameless, read, since, theDay, told } from "./day.ts";

/** The afternoon of the day the account was read on, on this machine's clock. */
const NOW = at("2026-12-10T14:05");

/** The day's record, read and counted at moments on this machine's clock. */
function day(more: { readonly [field: string]: unknown } = {}) {
  return read(told({ read_at: NOW - 60, counted_at: at("2026-12-10T06:32"), ...more }));
}

/** A size in MiB, for an amount too small for the page's tenths of a GiB to say. */
const MIB = 2 ** 20;

/** Words that would promise a disk a count to come. */
const PROMISED = /yet|by night/u;

/** What the day's row `name` holds. */
function holdsOf(name: string): number {
  return day().cargo.find((row) => row.name === name)?.holds ?? 0;
}

/** How the row `name` is said to stand once its class is allowed `may` bytes. */
function standingAt(name: string, may: number): string | undefined {
  const row = day({ budgets: allowing(name, may / GIB) }).cargo.find((each) => each.name === name);
  return row && standingSaid(row);
}

/** The day's disk with `used` bytes in use. */
function using(used: number) {
  return day({ used_bytes: used, free_bytes: 952.9 * GIB - used });
}

/** A disk off Btrfs that was never counted, as a second disk on another filesystem is told. */
function offBtrfs() {
  const lines = (theDay()["budgets"] as { on: string }[]).filter(
    (each) => each.on === "healthy" || each.on === "used",
  );
  return day({
    btrfs: null,
    divided_bytes: theDay()["used_bytes"],
    counted_at: null,
    classes: [],
    budgets: lines,
    shared_between_classes_bytes: 0,
    uncounted_bytes: theDay()["used_bytes"],
  });
}

/** The day's budgets with the class `name` allowed `may` GiB. */
function allowing(name: string, may: number): unknown {
  return (theDay()["budgets"] as { class: string | null }[]).map((held) =>
    held.class === name ? { ...held, budget_bytes: may * GIB } : held,
  );
}

/** The day's budgets with every class allowed all it holds, and every folder too. */
function allWithin(): unknown {
  return (theDay()["budgets"] as { on: string; bytes: number }[]).map((held) =>
    held.on === "healthy" || held.on === "used" ? held : { ...held, budget_bytes: held.bytes },
  );
}

it("a size reads as the guard's command says it, in binary units to a tenth", () => {
  assert.deepEqual(
    [143.3 * GIB, 0.9 * GIB, 1.83e12, 512, 0].map(size),
    ["143.3 GiB", "921.6 MiB", "1.7 TiB", "512 B", "0 B"],
    "each size takes the largest unit it fills, to a tenth",
  );
  assert.deepEqual(
    [143.3 * GIB, 0, 0.01 * GIB, 1907.3 * GIB].map(gib),
    ["143.3", "0", "under 0.1", "1,907.3"],
    "a column's figure is GiB alone: nothing as 0, and never a tenth rounded away",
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
  assert.equal(gib(1.25 * GIB), "1.2", "and a column's figure rounds as a size does");
});

it("a measured share keeps its tenth, and a share that was set gains no zero", () => {
  assert.equal(share(659.4, 952.9), "69.2%", "a measured share is to a tenth of a percent");
  assert.equal(setPoint(667.03, 952.9), "70%", "a line set at 70% reads as 70%");
  assert.equal(setPoint(233, 952.9), "24.5%", "a line that isn't a whole percent keeps its tenth");
});

it("a moment is said by the clock today, and with its day before that", () => {
  assert.equal(when(at("2026-12-10T06:32"), NOW), "at 06:32", "today is a bare time");
  assert.equal(
    when(at("2026-12-09T23:40"), NOW),
    "yesterday at 23:40",
    "the day before is yesterday",
  );
  assert.equal(when(at("2026-12-07T06:32"), NOW), "on 7 Dec at 06:32", "an older day is dated");
  assert.equal(
    when(at("2025-12-31T06:32"), NOW),
    "on 31 Dec 2025 at 06:32",
    "another year's day carries its year",
  );
  assert.equal(dayOf("2026-12-08"), "8 Dec", "a day the guard kept is said without its year");
});

it("the sentence says how full the disk is and how many are over", () => {
  assert.deepEqual(
    headline(day()),
    { lead: "69.2% full,", turn: "four over." },
    "the day's disk is 69.2% full with four classes past their lines",
  );
});

it("the sentence says all within once nothing is past its line", () => {
  assert.deepEqual(
    headline(day({ budgets: allWithin() })),
    { lead: "69.2% full,", turn: "all within." },
    "with every class and folder within its line, the turn says so",
  );
});

it("the sentence leads with the disk's own line once the disk is past it", () => {
  const used = 700 * GIB;
  const account = day({ used_bytes: used, free_bytes: 952.9 * GIB - used });
  assert.deepEqual(
    headline(account),
    { lead: "73.5% full,", turn: "past your line." },
    "a disk past Joel's line says that before any class",
  );
  assert.equal(
    lede(account, NOW),
    "The disk holds 700.0 GiB, 33.0 past your 70% line. " +
      "Four classes are past their own too, rest of home furthest, by 79.2 GiB. " +
      "One folder is past its own line too.",
    "the lede should say how far past the line the disk is, then count the classes over",
  );
});

it("the sentence counts folders where only a folder is over", () => {
  const within = (allWithin() as { on: string; bytes: number }[]).map((held) =>
    held.on === "item" ? { ...held, budget_bytes: GIB } : held,
  );
  assert.deepEqual(
    headline(day({ budgets: within })),
    { lead: "69.2% full,", turn: "one folder over." },
    "a folder past what each may hold is over, though its class is within",
  );
});

it("the sentence says a disk not yet counted, and one held to no line", () => {
  const swap = (theDay()["classes"] as { name: string }[]).filter(
    (each) => each.name === "swap files",
  );
  const uncounted = day({ counted_at: null, classes: swap, budgets: [] });
  assert.equal(headline(uncounted).turn, "not yet counted.", "no count, so no class to judge");
  assert.equal(
    lede(uncounted, NOW),
    "The disk holds 659.4 GiB of its 952.9 GiB. " +
      "Its classes aren't counted yet: the guard counts them by night, once its machine declares some.",
    "a Btrfs disk is told when its count comes, and on what",
  );
  const unread = day({ budgets: null, budgets_unread: true });
  assert.equal(headline(unread).turn, "held to no line.", "no budgets read, so no line to hold to");
});

it("a disk off Btrfs is never told its classes will be counted, since the guard counts none", () => {
  const account = offBtrfs();
  assert.deepEqual(
    headline(account),
    { lead: "69.2% full,", turn: "under your line." },
    "it is said against the one line it is held to, and never as not yet counted",
  );
  const said = [lede(account, NOW), stamps(account, NOW)].join(" ");
  assert.equal(
    said,
    "The disk holds 659.4 GiB, 7.6 under your 70% line. " +
      "Its classes aren't counted: the guard counts a Btrfs disk's, and this isn't one. " +
      "Disk read at 14:04 · classes not counted",
    "the lede and the stamps say what is so, with no count promised",
  );
  assert.ok(!PROMISED.test(said), "nothing says a count is to come");
});

it("a disk nearer your line than a tenth can say is at it, never 0 or under 0.1 from it", () => {
  const line = day().line?.may ?? 0;
  for (const used of [line, line - 10 * MIB, line + 10 * MIB]) {
    const account = using(used);
    assert.equal(
      lede(account, NOW).split(". ")[0],
      "The disk holds 667.0 GiB, at your 70% line",
      "within a twentieth of a GiB of the line, to either side, is at it",
    );
    assert.equal(headline(account).turn, "four over.", "and the sentence doesn't call it past");
  }
  assert.ok(
    lede(using(line + 60 * MIB), NOW).startsWith(
      "The disk holds 667.1 GiB, 0.1 past your 70% line.",
    ),
    "a tenth past the line is said as a tenth past",
  );
  assert.ok(
    lede(using(line - 60 * MIB), NOW).startsWith(
      "The disk holds 667.0 GiB, 0.1 under your 70% line.",
    ),
    "and a tenth under as a tenth under",
  );
});

it("the lede says the disk against Joel's line, then the class furthest past its own", () => {
  const said = lede(day(), NOW);
  assert.equal(
    said,
    "The disk holds 659.4 GiB, 7.6 under your 70% line. " +
      "Furthest past its own: rest of home, by 79.2 GiB. One folder is past its own line too.",
    "the day's lede should say the line, the worst class and the folder",
  );
  assert.ok(said.split(" ").length <= 40, "a lede stays under forty words");
});

it("the lede names the one class over where only one is", () => {
  const budgets = (allWithin() as { class: string | null; on: string }[]).map((held) =>
    held.class === "caches" && held.on === "class" ? { ...held, budget_bytes: 10 * GIB } : held,
  );
  assert.equal(
    lede(day({ budgets }), NOW),
    "The disk holds 659.4 GiB, 7.6 under your 70% line. Past its own line: caches, by 9.4 GiB.",
    "one class over is said as the one, not the furthest of several",
  );
});

it("the lede says a row beside the classes past its line by its own name, never as a class", () => {
  // Every class and folder within its line, and what none has counted held to nothing.
  const alone = { budgets: allWithin() };
  assert.equal(
    lede(day({ ...since(5 * GIB), ...alone }), NOW),
    "The disk holds 664.4 GiB, 2.6 under your 70% line. " +
      "Every class is within what it may hold. Past its own line: not yet counted, by 5.0 GiB.",
    "the one row over is no class, so no class is said as over and it is named as itself",
  );
  assert.equal(
    lede(day({ ...since(14 * GIB), ...alone }), NOW),
    "The disk holds 673.4 GiB, 6.4 past your 70% line. " +
      "Every class is within what it may hold. Past its own line too: not yet counted, by 14.0 GiB.",
    "with the disk past its line too, it is still no class",
  );
  assert.equal(headline(day({ ...since(5 * GIB), ...alone })).turn, "one over.", "and it counts");
});

it("the lede counts the classes past their lines apart from the rows beside them", () => {
  // The day's budgets hold what none has counted to 1 GiB, and what classes share to 3.
  const written = day(since(14 * GIB));
  assert.equal(
    lede(written, NOW),
    "The disk holds 673.4 GiB, 6.4 past your 70% line. " +
      "Four classes are past their own too, rest of home furthest, by 79.2 GiB. " +
      "Past its own line too: not yet counted, by 13.0 GiB.",
    "four classes are over and a fifth row that is no class, said after them by its name",
  );
  assert.ok(lede(written, NOW).split(" ").length <= 40, "and the lede stays under forty words");
  assert.equal(
    lede(day(since(5 * GIB)), NOW),
    "The disk holds 664.4 GiB, 2.6 under your 70% line. " +
      "Furthest past its own: rest of home, by 79.2 GiB. " +
      "Past its own line too: not yet counted, by 4.0 GiB.",
    "under your line, the class furthest past is a class, and the row beside them follows",
  );
  assert.equal(headline(day(since(5 * GIB))).turn, "five over.", "the sentence counts all five");
  const both = day({ ...since(14 * GIB), shared_between_classes_bytes: 5 * GIB });
  assert.ok(
    lede(both, NOW).endsWith(
      "Past their own lines too: not yet counted and shared between classes.",
    ),
    "both rows beside the classes are named and no more, the one furthest past first",
  );
  assert.ok(lede(both, NOW).split(" ").length <= 40, "which keeps the lede under forty words");
  const old = day({ ...since(14 * GIB), counted_at: at("2026-12-07T06:32") });
  assert.ok(
    lede(old, NOW).endsWith("Past its own line too: not yet counted, by 13.0 GiB."),
    "it is the one thing more the lede says, before a count's age, which the stamps say too",
  );
});

it("the lede says a count that has missed a night is old, in place of its folders", () => {
  const stale = day({ counted_at: at("2026-12-07T06:32") });
  assert.equal(
    lede(stale, NOW),
    "The disk holds 659.4 GiB, 7.6 under your 70% line. " +
      "Furthest past its own: rest of home, by 79.2 GiB. The count is three nights old.",
    "an old count is the third thing said, and the lede says three at the most",
  );
});

it("the stamps say when the disk was read and when its classes were counted", () => {
  assert.equal(
    stamps(day(), NOW),
    "Disk read at 14:04 · classes counted at 06:32",
    "a morning's count and a reading a minute old are both today's",
  );
  assert.equal(
    stamps(day({ counted_at: at("2026-12-07T06:32") }), NOW),
    "Disk read at 14:04 · classes counted on 7 Dec at 06:32, three nights ago",
    "a count that missed a night says how many",
  );
  assert.equal(
    stamps(day({ counted_at: null, read_at: null }), NOW),
    "Disk read · classes not yet counted",
    "a disk never counted says so, and a reading with no time claims none",
  );
});

it("a row's state is a word with by how much", () => {
  const rows = new Map(day().cargo.map((row) => [row.name, standingSaid(row)]));
  assert.deepEqual(
    ["rest of home", "swap files", "Nix store", "the filesystem's own"].map((name) =>
      rows.get(name),
    ),
    ["over by 79.2", "at its line", "within, 4.3 to spare", "no line set"],
    "over, at its line, within and held to nothing should each be said",
  );
  assert.equal(
    rows.get("the yard's trees"),
    "within, one folder over",
    "a class within its line with a folder past its own says the folder",
  );
  const caches = day({ budgets: allowing("caches", 19) }).cargo.find(
    (row) => row.name === "caches",
  );
  assert.equal(caches && standingSaid(caches), "over by 0.4", "a row newly past its line is over");
});

it("a row nearer its line than a tenth can say is at it, never over or within by under 0.1", () => {
  const holds = holdsOf("caches");
  assert.deepEqual(
    [holds - 10 * MIB, holds + 10 * MIB, holds - 60 * MIB, holds + 60 * MIB].map((may) =>
      standingAt("caches", may),
    ),
    ["at its line", "at its line", "over by 0.1", "within, 0.1 to spare"],
    "within a twentieth of a GiB is at the line, and past that says a tenth",
  );
  const one = day({ budgets: allowing("caches", (holds - 10 * MIB) / GIB) });
  assert.equal(headline(one).turn, "four over.", "and the sentence counts it as over no more");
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
    ["over by 46.0 MiB", "at its line", "within, 34.0 MiB to spare"],
    "a class held to 64 MiB is over, at its line or within it, never by under 0.1",
  );
});

it("a class told with no name says no line is told, whether or not one is set", () => {
  const row = day(nameless(["rest of home"])).cargo.find((each) => !each.named);
  assert.equal(row && standingSaid(row), "no line told", "its budget names no class to match");
});

it("a line passed says since when, as far as the days kept say", () => {
  const { budget } = day();
  assert.equal(
    budget && sinceSaid(budget),
    "Past it on each of the 30 days its use is kept for, the oldest 11 Nov.",
    "a line past on every day kept says how many those are",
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
    last && sinceSaid(last),
    "Last within it on 2 Dec, and past it on each of the 7 days kept since.",
    "a line last kept says the day, and the days kept since",
  );
});

it("a mount the address names is said back whole to 64 characters and cut past them", () => {
  const whole = `/run/media/someone/${"a".repeat(45)}`;
  assert.equal(whole.length, 64, "the mount tried is the longest said whole");
  assert.equal(mountSaid(whole), whole, "a mount of 64 characters was cut");
  assert.equal(mountSaid(`${whole}b`), `${whole}...`, "one of 65 wasn't cut to 64 and stops");
  assert.equal(mountSaid("/home"), "/home", "a short mount was changed");
  // A character past the first plane is two of JavaScript's units, and is cut as one.
  const wide = `/${"\u{1F6A2}".repeat(70)}`;
  assert.equal(mountSaid(wide), `/${"\u{1F6A2}".repeat(63)}...`, "a character was cut in two");
});

it("names are listed as a sentence lists them", () => {
  assert.equal(listed([]), "", "no name said something");
  assert.equal(listed(["/"]), "/", "one name wasn't said alone");
  assert.equal(listed(["/", "/home"]), "/ and /home", "two weren't joined by and");
  assert.equal(listed(["/", "/home", "/nix"]), "/, /home and /nix", "three weren't listed");
});

it("a daemon never heard is said by why: none on this machine, or one that didn't answer", () => {
  const socket = "/run/user/1000/daemons/disk-account.sock doesn't answer";
  assert.equal(
    unheardSaid(`${socket}: No such file or directory (os error 2)`),
    "No disk-account daemon runs on this machine, so there is no account to draw.",
    "a socket that isn't there is a machine that runs no daemon, as systemd holds one's",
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

it("the standing line of a daemon never heard says why, without the socket's path", () => {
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

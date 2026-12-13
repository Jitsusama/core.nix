// The record the disk-account daemon's own suite has it serve, read here as
// it is from the one file both suites read (daemons-record.json, which a
// case in modules/disk-account/src/serve/tests/tells.rs holds to what the
// daemon serves, its key, its kind and when it was read among its fields):
// that the page reads it whole, that each part of the page it feeds
// is drawn from it, that it reads as the same account once trimmed to the
// fields the feed passes, that the loss of any one of those changes what
// is read, and that the day the other tests read is in its
// shape, field for field. So a field the daemon comes to tell another way, or to
// leave out, fails here rather than drawing a page that looks whole. Its
// sizes are a few bytes each, so the page says them in bytes.

import assert from "node:assert/strict";
import { env } from "node:process";
import { test as it } from "node:test";
import { isDeepStrictEqual } from "node:util";
import { caveatOf, outline } from "../draw.ts";
import { holdOf } from "../hold.ts";
import { type Account, accountsOf, type Cargo } from "../model.ts";
import { DRIVE, HOLD, MORE, STORE, WITHIN } from "../outline.ts";
import { holding, read, type Told, theDaemons, theDay } from "./day.ts";
import { NOW, words } from "./drawn.ts";

/**
 * A row as the daemon's record has one, a class's unless `more` says another kind: held
 * to no line, sharing nothing and with no folder counted apart, but for what `more` says.
 */
function row(name: string, holds: number, more: Partial<Cargo> = {}): Cargo {
  return {
    key: `class:${name}`,
    kind: "class",
    name,
    named: true,
    holds,
    may: null,
    over: 0,
    shared: 0,
    madeBy: "",
    whatFor: "",
    folders: [],
    each: null,
    ...more,
  };
}

/** A row that is no class, as the daemon's record has each, against what it may hold. */
function beside(
  kind: Cargo["kind"],
  name: string,
  holds: number,
  more: Partial<Cargo> = {},
): Cargo {
  return row(name, holds, { key: kind, kind, ...more });
}

/**
 * A day named with no clock: «10 Dec» with no UTC after it, as a day the guard kept has,
 * and no time by this machine's clock, as a moment has, its year first where it says one.
 * The first day of a span, «28 Nov to 3 Dec UTC», is said by the clock its last names.
 */
const BARE_DAY =
  /\b\d{1,2} (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\b(?! UTC| to |(?: \d{4})?, \d\d:\d\d)/u;

/**
 * When a disk read and counted on days long before the one they are said on was, as the
 * hold's facts say the daemon's record's moments: each by its day and the clock, the
 * count with its age.
 */
const THEN = String.raw`\d+ \w+ \d{4}, \d\d:\d\d`;
const MOMENTS = new RegExp(`disk read ${THEN} classes counted ${THEN}, [\\d,]+ nights ago`, "u");
/** The one sentence under the outline of a record counted that long before. */
const MISSED = /^Classes counted [\d,]+ nights ago\.$/u;

/**
 * The daemon's record as the page should read it, each figure the one the record says
 * but how far past a line a thing is, which the page works out from what the thing holds
 * and may: the record's own `over_bytes` is read by nothing here, nor is a budget's
 * `oldest_day_kept`, nor what a budget holds but a folder's. Three figures can't be
 * reckoned from the rest as the page reckons where a record doesn't say: what is in use
 * isn't the size less what is free, what is divided isn't the data stored, and what no
 * chunk holds isn't the devices less the chunks. Each kind of chunk has its own three
 * figures. Its budgets are one for each thing the guard holds to one: the disk's use past
 * both its lines, each with its days, of nine kept with a day between that none was; the
 * count's own two classes, one within its line and one past; a class whose largest
 * folder is within what each may hold, and one with a folder past it; and what the
 * classes share and what none has counted. No row within its line holds half of it.
 */
const READ: Account = {
  key: "disk-account:/",
  mount: "/",
  size: 100,
  free: 40,
  used: 58,
  lines: [{ name: "data stored", bytes: 44 }],
  btrfs: true,
  pool: {
    devices: 100,
    unallocated: 37,
    data: { cut: 50, stored: 44, empty: 6 },
    metadata: { cut: 9, stored: 7, empty: 2 },
    system: { cut: 3, stored: 2, empty: 1 },
  },
  divided: 45,
  cargo: [
    row("work trees", 20, {
      shared: 1,
      madeBy: "agents' sessions, one for a piece of work",
      whatFor: "checkouts",
      folders: [12, 8],
      each: { may: 10, past: [12] },
    }),
    beside("own", "the filesystem's own", 13),
    row("caches", 9, {
      madeBy: "go, npm and pnpm",
      whatFor: "what it fetched",
      folders: [5, 4],
      each: { may: 6, past: [] },
    }),
    row("swap files", 8, { may: 24 }),
    row("in no class", 3, { may: 2, over: 1 }),
    beside("uncounted", "not yet counted", 3, { may: 1, over: 2 }),
    beside("between", "shared between classes", 2, { may: 19 }),
  ],
  countedAt: 50,
  readAt: 100,
  cleared: 0,
  notes: 2,
  unnamed: { classes: 0, budgets: 0 },
  line: { may: 47, over: 11, since: { within: "2026-12-07", after: 2 } },
  budget: { may: 36, over: 22, since: { days: 9, oldest: "2026-12-01" } },
  unjudged: false,
  peaks: [{ day: "2026-12-10", used: 4, onDisk: 3, programs: 6 }],
  days: [
    {
      day: "2026-12-10",
      swappedOut: 2,
      drives: [
        {
          name: "nvme0n1",
          written: 11,
          discarded: 1,
          usedPercent: 3,
          writtenInLife: 99,
          hoursOn: 12,
        },
      ],
    },
  ],
  store: {
    at: 60,
    paths: 20,
    bytes: 30,
    keepers: [
      { name: "generations", roots: 4, alone: 10, whatFor: "rollbacks" },
      { name: "running", roots: 2, alone: 1, whatFor: "" },
    ],
    unrootedPaths: 2,
    unrooted: 3,
    shared: 5,
  },
};

/**
 * Each field of `value` that holds no list or object, by its path as the guard's list of
 * its answer's fields spells one (`classes[].items[].own_bytes`), with what it holds
 * there where it holds anything: a number, a word, a yes or no.
 */
function fieldsOf(
  value: unknown,
  at = "",
  into = new Map<string, Set<string>>(),
): Map<string, Set<string>> {
  if (Array.isArray(value)) {
    for (const each of value) {
      fieldsOf(each, `${at}[]`, into);
    }
  } else if (typeof value === "object" && value !== null) {
    for (const [name, held] of Object.entries(value)) {
      fieldsOf(held, at === "" ? name : `${at}.${name}`, into);
    }
  } else {
    const holds = into.get(at) ?? new Set<string>();
    if (value !== null) {
      holds.add(typeof value);
    }
    into.set(at, holds);
  }
  return into;
}

it("the record as the daemon tells it is read whole: nothing unread, and every class a row", () => {
  const record = theDaemons();
  const { accounts, unread } = accountsOf(holding([record]));
  assert.deepEqual(unread, [], "something of the daemon's record was said as unread");
  assert.deepEqual(
    accounts,
    [READ],
    "the daemon's record didn't read as its one disk, each figure where the record says it",
  );
  // The record lists its classes as the count does and the page its rows by size.
  const byName = (one: string, other: string) => one.localeCompare(other);
  const classes = (record["classes"] as { name: string }[]).map((each) => each.name);
  const rows = accounts.flatMap((account) => account.cargo);
  assert.deepEqual(
    rows
      .filter((each) => each.kind === "class")
      .map((each) => each.name)
      .sort(byName),
    classes.sort(byName),
    "each class the daemon tells should be a row, and no other",
  );
  assert.equal(
    rows.reduce((sum, each) => sum + each.holds, 0),
    record["used_bytes"],
    "the rows should sum to what the daemon says the disk has in use",
  );
});

/**
 * The fields the disk's feed passes of a record, as a machine declares the feed
 * (modules/local-sites/disk.nix). The build hands the feed's kinds in as DISK_KINDS, as
 * the live test is handed them, so this is the list the server trims by and no copy of it.
 */
function passedByTheFeed(): readonly string[] {
  const fields: unknown = JSON.parse(env["DISK_KINDS"] ?? "{}")?.["disk-account"]?.fields;
  if (!Array.isArray(fields) || fields.length === 0) {
    throw new Error(
      "the build handed these tests no DISK_KINDS naming the fields the disk's feed passes",
    );
  }
  return fields;
}

/**
 * The daemon's record three ways, so that each field the feed passes says something in one
 * of them that the page can't work out from the rest: as it is served, where what is in
 * use and what is divided are each other than the page reckons where a record doesn't say;
 * with what none has counted other than it reckons; and with the budgets unread. As
 * served, `uncounted_bytes` and `budgets_unread` say what the page would fall back to,
 * so the record alone reads the same without either.
 */
function threeWays(): readonly Told[] {
  const record = theDaemons();
  return [
    record,
    { ...record, uncounted_bytes: 4 },
    { ...record, budgets: null, budgets_unread: true },
  ];
}

/** `record` as a feed passing only `fields` hands it on: those of them it has, and its key. */
function trimmedTo(record: Told, fields: readonly string[]): Told {
  const passed = new Set(fields);
  const trimmed: Told = { key: record.key };
  for (const [field, said] of Object.entries(record)) {
    if (passed.has(field)) {
      trimmed[field] = said;
    }
  }
  return trimmed;
}

/** Whether the page reads `one` and `other` as the same accounts, with the same unread. */
function readAlike(one: Told, other: Told): boolean {
  return isDeepStrictEqual(accountsOf(holding([one])), accountsOf(holding([other])));
}

// The other cases hand the page records whole, and the server hands it only the fields
// the feed names, with the key. So a field the page reads that the feed drops, however the
// page's code spells the read, draws its fallback live with every other case green: here
// it reads as another account.
it("the record trimmed to the fields the feed passes reads as the same account, three ways", () => {
  for (const record of threeWays()) {
    assert.deepEqual(
      accountsOf(holding([trimmedTo(record, passedByTheFeed())])),
      accountsOf(holding([record])),
      "the page reads a field off the daemon's record that its feed doesn't pass: name it " +
        "in fields, in modules/local-sites/disk-fields.nix",
    );
  }
});

// The case above sees a field dropped only where the page reads the record as another
// account without it. So each field the feed passes must be one whose loss alone changes
// what the page reads of one of the three records, or the feed could drop it with that
// case green.
it("each field the feed passes changes what the page reads once it alone is dropped", () => {
  const unproven = passedByTheFeed().filter((field) =>
    threeWays().every((record) => {
      const rest = Object.keys(record).filter((each) => each !== field);
      return readAlike(trimmedTo(record, rest), record);
    }),
  );
  assert.deepEqual(
    unproven,
    [],
    "none of the three records reads as another account without these fields the feed " +
      "passes, so the feed dropping one would show nowhere here: give one of the records a " +
      "value for each that the page can't work out from the rest",
  );
});

// The most swap in use is drawn in the row of the class the guard counts swap files in,
// which the daemon's record has, as it has the one for files under no class's root. Its
// store is no class's, so it is a row of its own. Since when the disk's use has been past
// the guard's budget is read, above, and said under the hold's facts after your line's
// days. How far past a line a row is drawn is the page's own reckoning from what the row holds and
// may, and no figure the record says.
it("every part of the page the daemon's record feeds is drawn from it", () => {
  const account = read(theDaemons());
  const room = { wide: 960, rem: 16 };
  const unfolded = new Set([WITHIN, MORE]);
  const opened = (id: string): string =>
    words(outline(account, { path: [id], unfolded }, { now: NOW, room }));
  const parts: readonly (readonly [string, string, readonly string[]])[] = [
    ["the hold's row", opened(""), ["The hold 58.0% full · 11 B past your line 58 B"]],
    [
      "the row of a class with a folder past what each may hold",
      opened("class:work trees"),
      [
        "work trees one folder is past its own line 20 B",
        "Largest folder of 2, one past its line 12 B",
        "Made by agents' sessions, one for a piece of work",
        "holds checkouts",
        "shares 1 B more that something outside it holds too",
        "each folder may hold 10 B",
      ],
    ],
    [
      "the row of a class whose largest folder is within what each may hold",
      opened("class:caches"),
      ["Largest folder of 2 5 B", "Made by go, npm and pnpm", "each folder may hold 6 B"],
    ],
    [
      "the swap files' row",
      opened("class:swap files"),
      [
        "swap files 16 B to spare 8 B",
        "Under its line by 16 B",
        "Fullest on 10 Dec UTC 4 B",
        "the most written to the disk 3 B, on 10 Dec UTC",
        "programs' memory at its most 6 B, on 10 Dec UTC",
        "may hold 24 B",
      ],
    ],
    [
      "the row of what is in no class",
      opened("class:in no class"),
      ["in no class over by 1 B 3 B", "Past its line by 1 B", "may hold 2 B"],
    ],
    [
      "the row of what none has counted",
      opened("uncounted"),
      ["not yet counted over by 2 B 3 B", "Past its line by 2 B"],
    ],
    [
      "the row of what the classes share",
      opened("between"),
      ["shared between classes 17 B to spare 2 B", "Under its line by 17 B"],
    ],
    [
      "the filesystem's own row",
      opened("own"),
      ["metadata 7 B stored, and 2 B its chunks hold empty", "system 3 B of chunks."],
    ],
    [
      "the hold opened",
      opened(HOLD),
      [
        "Open 40 B",
        "Past your line at 47% by 11 B",
        "As Btrfs counts it data, metadata, and cut but empty 63 B",
        "the guard's budget 36 B, over by 22 B",
        "data stored 44 B",
        "Last within your line on 7 Dec UTC, and past it on each of the 2 days kept since.",
        "Past the guard's budget on each of the 9 days the disk's use is kept for, the oldest 1 Dec UTC.",
        "The count had two notes",
        "open in your machines m",
      ],
    ],
    [
      "the drive",
      opened(DRIVE),
      [
        "The drive 11 B on 10 Dec UTC, the one day kept · 3 in 100 of its life 99 B",
        "Written on 10 Dec UTC, the one day kept 11 B",
        "Rated life used 3 in 100",
        "Swapped out on 10 Dec UTC 2 B",
        "written in all 99 B, in 12 hours on",
      ],
    ],
    [
      "the store",
      opened(STORE),
      [
        "The Nix store 20 paths, unpacked 30 B",
        "No root keeps 2 paths 3 B",
        "Rollbacks 4 roots 10 B",
        "Running 2 roots 1 B",
        "kept by more than one kind 5 B",
      ],
    ],
    [
      "the hull",
      holdOf(account, room),
      [
        'data-key="class:work trees"',
        'data-key="class:caches"',
        'data-key="class:swap files"',
        'data-key="class:in no class"',
        'data-key="between"',
        'data-key="uncounted"',
        'data-key="own"',
      ],
    ],
  ];
  for (const [part, drawn, wanted] of parts) {
    assert.doesNotMatch(
      drawn,
      BARE_DAY,
      `${part} names a day without saying whose clock it is by: ${drawn}`,
    );
    for (const each of wanted) {
      assert.ok(
        drawn.includes(each),
        `${part} should say "${each}" of the daemon's record, and is: ${drawn}`,
      );
    }
  }
  assert.match(
    opened(HOLD),
    MOMENTS,
    "the hold should say when the daemon read the disk and when its classes were counted",
  );
  assert.match(
    caveatOf(account, NOW),
    MISSED,
    "a record whose budgets were read and whose classes are named says only how old its count is",
  );
});

it("the day is in the shape the daemon tells: each field its record has, and no other", () => {
  const day = fieldsOf(theDay());
  const daemons = fieldsOf(theDaemons());
  assert.deepEqual(
    [...day.keys()].filter((field) => !daemons.has(field)),
    [],
    "the day names fields the daemon's record doesn't have, which no daemon tells the page",
  );
  assert.deepEqual(
    [...daemons.keys()].filter((field) => !day.has(field)),
    [],
    "the day misses fields the daemon's record has, so no test of the day reads them",
  );
  // A field said as nothing in one of the two, as a budget's class is, says no shape there.
  const said = (kinds: ReadonlySet<string>): string => [...kinds].join(" or ");
  const shaped = [...daemons].flatMap(([field, tells]) => {
    const holds = day.get(field) ?? new Set<string>();
    const same = holds.size === tells.size && [...holds].every((each) => tells.has(each));
    return holds.size === 0 || tells.size === 0 || same
      ? []
      : [`${field} is ${said(holds)} in the day and ${said(tells)} as the daemon tells it`];
  });
  assert.deepEqual(shaped, [], "the day holds fields in another shape than the daemon tells");
});

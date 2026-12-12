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

/** A row that is no class, as the daemon's record has each: held to no line. */
function beside(kind: Cargo["kind"], name: string, holds: number): Cargo {
  return {
    key: kind,
    kind,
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
  };
}

/**
 * When a disk read and counted on days long before the one they are said on was, as the
 * hold's facts say the daemon's record's moments: each by its day and the clock, the
 * count with its age.
 */
const THEN = String.raw`\d+ \w+ \d{4}, \d\d:\d\d`;
const MOMENTS = new RegExp(`disk read ${THEN} classes counted ${THEN}, [\\d,]+ nights ago`, "u");
/** The one sentence under the outline of a record counted that long before. */
const MISSED = /^Classes counted [\d,]+ nights ago\.$/u;

/** One kind of Btrfs chunk as the daemon's record has all three. */
const CHUNKS = { cut: 9, stored: 7, empty: 2 };

/** The daemon's record as the page should read it, each figure the one the record says. */
const READ: Account = {
  key: "disk-account:/",
  mount: "/",
  size: 100,
  free: 40,
  used: 60,
  lines: [{ name: "data stored", bytes: 7 }],
  btrfs: true,
  pool: { devices: 100, unallocated: 30, data: CHUNKS, metadata: CHUNKS, system: CHUNKS },
  divided: 7,
  cargo: [
    beside("own", "the filesystem's own", 53),
    {
      key: "class:work trees",
      kind: "class",
      name: "work trees",
      named: true,
      holds: 5,
      may: null,
      over: 0,
      shared: 1,
      madeBy: "the work broker",
      whatFor: "checkouts",
      folders: [3, 2],
      each: { may: 2, past: [3] },
    },
    beside("uncounted", "not yet counted", 1),
    beside("between", "shared between classes", 1),
  ],
  countedAt: 50,
  readAt: 100,
  cleared: 0,
  notes: 2,
  unnamed: { classes: 0, budgets: 0 },
  line: null,
  budget: null,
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
  const classes = (record["classes"] as { name: string }[]).map((each) => each.name);
  const rows = accounts.flatMap((account) => account.cargo);
  assert.deepEqual(
    rows.filter((each) => each.kind === "class").map((each) => each.name),
    classes,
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
 * of them that the page can't work out from the rest: as it is served; with what is in use,
 * what is divided and what none has counted each other than the page reckons where a
 * record doesn't say; and with the budgets unread. As served, each of those four says
 * what the page would fall back to, so the record alone reads the same without them.
 */
function threeWays(): readonly Told[] {
  const record = theDaemons();
  return [
    record,
    { ...record, used_bytes: 61, divided_bytes: 8, uncounted_bytes: 3 },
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
// and the daemon's record has no such class, so those days are held as read, above, and
// drawn of the day (inside.test.ts). Its store is no class's either, so it is a row of
// its own.
it("every part of the page the daemon's record feeds is drawn from it", () => {
  const account = read(theDaemons());
  const room = { wide: 960, rem: 16 };
  const unfolded = new Set([WITHIN, MORE]);
  const opened = (id: string): string =>
    words(outline(account, { path: [id], unfolded }, { now: NOW, room }));
  const parts: readonly (readonly [string, string, readonly string[]])[] = [
    ["the hold's row", opened(""), ["The hold 60.0% full · held to no line 60 B"]],
    [
      "the class's row",
      opened("class:work trees"),
      [
        "work trees one folder is past its own line 5 B",
        "Largest folder of 2, one past its line 3 B",
        "Made by the work broker",
        "holds checkouts",
        "shares 1 B more that something outside it holds too",
        "each folder may hold 2 B",
      ],
    ],
    [
      "the filesystem's own row",
      opened("own"),
      ["metadata 7 B stored, and 2 B its chunks hold empty", "system 9 B of chunks."],
    ],
    [
      "the hold opened",
      opened(HOLD),
      [
        "Open 40 B",
        "As Btrfs counts it data, metadata, and cut but empty 70 B",
        "data stored 7 B",
        "The count had two notes",
        "open in your machines m",
      ],
    ],
    [
      "the drive",
      opened(DRIVE),
      [
        "The drive 11 B on 10 Dec, the one day kept · 3 in 100 of its life 99 B",
        "Written on 10 Dec, the one day kept 11 B",
        "Rated life used 3 in 100",
        "Swapped out on 10 Dec 2 B",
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
        'data-key="between"',
        'data-key="uncounted"',
        'data-key="own"',
      ],
    ],
  ];
  for (const [part, drawn, wanted] of parts) {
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

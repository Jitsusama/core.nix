// What the disk's page makes of the disk-account daemon's records, told as
// the daemon tells them: one disk-account:<mount> record a disk. The day
// read here is day.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { accountsOf, overOf, pastALine, wentUnread } from "../model.ts";
import { addressOf, namedBy } from "../words.ts";
import { GIB, holding, laced, nameless, read, STRAY, since, theDay, told } from "./day.ts";

/** A size in MiB, for an amount too small for the page's tenths of a GiB to say. */
const MIB = 2 ** 20;

/** What every row of `account` holds, summed. */
function rowsOf(account: { readonly cargo: readonly { readonly holds: number }[] }): number {
  return account.cargo.reduce((sum, row) => sum + row.holds, 0);
}

/** Bytes as GiB to a tenth, as the day's figures are said. */
function inGib(bytes: number): number {
  return Math.round((bytes / GIB) * 10) / 10;
}

it("a disk reads as its mount, its size, what it has in use and the room left", () => {
  const account = read();
  assert.equal(account.mount, "/", "the mount is what follows disk-account: in its key");
  assert.deepEqual(
    [account.size, account.used, account.free].map(inGib),
    [952.9, 659.4, 293.5],
    "the disk's size, its use and its free room should be the day's",
  );
});

it("every row comes with the one holding most first, the lines beside the classes among them", () => {
  const names = read().cargo.map((row) => row.name);
  assert.deepEqual(
    names.slice(0, 7),
    [
      "the yard's git store",
      "swap files",
      "rest of home",
      "Nix store",
      "the filesystem's own",
      "cargo's builds",
      "quests' scratch",
    ],
    "the rows should run from the largest down, the filesystem's own where its size puts it",
  );
  assert.deepEqual(
    names.slice(-4),
    ["shared between classes", "package stores", "in no class", "not yet counted"],
    "what classes share and what none has counted are rows too, by their size",
  );
});

it("straight after a count the rows sum to what the disk has in use", () => {
  const account = read();
  assert.equal(rowsOf(account), account.used, "every byte in use should be in exactly one row");
  assert.equal(account.cleared, 0, "a count that fits what's stored has nothing gone since");
});

it("what is written by day is not yet counted, and the rows still sum to what is in use", () => {
  const account = read(told(since(14 * GIB)));
  const uncounted = account.cargo.find((row) => row.kind === "uncounted");
  assert.equal(uncounted?.holds, 14 * GIB, "what came since the count is in no class yet");
  assert.equal(rowsOf(account), account.used, "so every byte in use is still in one row");
  assert.equal(account.cleared, 0, "and nothing has gone since the count");
  const own = account.cargo.find((row) => row.kind === "own");
  assert.equal(inGib(own?.holds ?? 0), 51.3, "the filesystem's own is none the larger for it");
});

it("what is cleared by day is said as gone since the count, the rows left as counted", () => {
  const before = read();
  const account = read(told(since(-100 * GIB)));
  assert.equal(account.cleared, 100 * GIB, "the classes hold that much more than is stored");
  assert.equal(
    rowsOf(account),
    account.used + account.cleared,
    "the rows are as counted, so they sum to what is in use and what has gone since",
  );
  assert.deepEqual(
    account.cargo.filter((row) => row.kind === "class"),
    before.cargo.filter((row) => row.kind === "class"),
    "no class is recounted by a reading of the disk",
  );
  const uncounted = account.cargo.find((row) => row.kind === "uncounted");
  assert.equal(uncounted?.holds, 0, "and nothing is left uncounted, never less than nothing");
});

it("a class told with no name is a row all the same, its bytes in the sums and nothing unread", () => {
  const record = told(nameless(["rest of home"]));
  const { accounts, unread } = accountsOf(holding([record]));
  assert.deepEqual(unread, [], "a class that has its sizes was said as unread");
  const [account] = accounts;
  assert.ok(account !== undefined, "the record should read as an account");
  assert.equal(rowsOf(account), account.used, "every byte in use should still be in one row");
  assert.equal(account.cleared, 0, "and nothing has gone since the count");
  const row = account.cargo.find((each) => each.key === "class:#1");
  assert.deepEqual(
    [row?.name, row?.named, inGib(row?.holds ?? 0), row?.may, row?.over],
    ["a class not named", false, 91.2, null, 0],
    "the class is a row by the page's words for it, with its bytes, judged against no line",
  );
  assert.deepEqual(
    overOf(account).map((each) => each.name),
    ["cargo's builds", "the yard's git store", "quests' scratch"],
    "so it is among nothing over, where its own name had it furthest past",
  );
  assert.deepEqual(
    account.unnamed,
    { classes: 1, budgets: 1 },
    "the class and the budget on it, told with no class, are each counted",
  );
  assert.deepEqual(read().unnamed, { classes: 0, budgets: 0 }, "and the day has neither");
});

it("classes told with no name are told apart, and a folder's budget with no class is counted", () => {
  const account = read(told(nameless(["rest of home", "the yard's trees"])));
  assert.deepEqual(
    account.cargo.filter((row) => !row.named).map((row) => [row.key, row.name, inGib(row.holds)]),
    [
      ["class:#1", "a class not named", 91.2],
      ["class:#2", "a class not named, the second", 7.6],
    ],
    "each is a row of its own, by its place among those told with no name",
  );
  assert.equal(rowsOf(account), account.used, "and the rows still sum to what is in use");
  assert.deepEqual(
    account.unnamed,
    { classes: 2, budgets: 3 },
    "a budget on each class and one on a folder of the second come with no class",
  );
  const trees = account.cargo.find((row) => row.key === "class:#2");
  assert.deepEqual(
    [trees?.folders.length, trees?.each, account.cargo.filter(pastALine).length],
    [11, null, 3],
    "its folders keep their sizes, and none is judged against a line that names no class",
  );
});

it("only a class that says no size is unread", () => {
  const classes = (nameless(["rest of home"])["classes"] as { name: string | null }[]).map(
    (each) => (each.name === "caches" ? { ...each, own_bytes: null } : each),
  );
  const { accounts, unread } = accountsOf(holding([told({ classes })]));
  assert.deepEqual(
    unread,
    ["one of disk-account:/'s classes, which says no size"],
    "the one class with no size is said as unread, and the one with no name is not",
  );
  assert.deepEqual(
    [accounts[0]?.cargo.some((row) => row.name === "caches"), accounts[0]?.cargo.length],
    [false, 21],
    "a class with no size is no row, and every other still is",
  );
});

it("a class is held to what its machine says it may hold, and says how far past it is", () => {
  const over = overOf(read()).map((row) => [row.name, inGib(row.over)]);
  assert.deepEqual(
    over,
    [
      ["rest of home", 79.2],
      ["cargo's builds", 33.3],
      ["the yard's git store", 8.3],
      ["quests' scratch", 7.3],
    ],
    "the four classes past their lines should come furthest past first",
  );
  const swap = read().cargo.find((row) => row.name === "swap files");
  assert.deepEqual(
    [swap?.may, swap?.over],
    [128 * GIB, 0],
    "a class holding exactly what it may is at its line, not over it",
  );
});

it("a class or a disk nearer its line than the page's tenths can say is at it, not over", () => {
  const allowing = (name: string, may: number): unknown =>
    (theDay()["budgets"] as { class: string | null; on: string }[]).map((held) =>
      held.class === name && held.on === "class" ? { ...held, budget_bytes: may } : held,
    );
  const holds = read().cargo.find((row) => row.name === "caches")?.holds ?? 0;
  const over = (may: number): number | undefined =>
    read(told({ budgets: allowing("caches", may) })).cargo.find((row) => row.name === "caches")
      ?.over;
  assert.equal(over(holds - 10 * MIB), 0, "ten MiB past a line reads as the line to a tenth");
  assert.equal(over(holds - 60 * MIB), 60 * MIB, "sixty MiB past it reads as 0.1 over, and is");
  const line = read().line?.may ?? 0;
  const disk = (used: number) => read(told({ used_bytes: used })).line?.over;
  assert.equal(disk(line + 10 * MIB), 0, "the disk ten MiB past your line is at it");
  assert.equal(disk(line + 60 * MIB), 60 * MIB, "and sixty MiB past it is past it");
});

it("a class or a folder on a line far under a GiB is at it only within a twentieth of that line", () => {
  const day = theDay();
  // A class held to 64 MiB, and each folder of another to 100 MiB.
  const budgets = (day["budgets"] as { class: string | null; on: string }[]).map((held) => {
    if (held.class === "caches" && held.on === "class") {
      return { ...held, budget_bytes: 64 * MIB };
    }
    return held.on === "item" ? { ...held, budget_bytes: 100 * MIB } : held;
  });
  const dayWith = (own: number, folder: number) =>
    read(
      told({
        classes: (day["classes"] as { name: string }[]).map((each) =>
          each.name === "caches" ? { ...each, own_bytes: own } : each,
        ),
        budgets: budgets.map((held) => (held.on === "item" ? { ...held, bytes: folder } : held)),
      }),
    );
  const over = (own: number): number | undefined =>
    dayWith(own, 0).cargo.find((row) => row.name === "caches")?.over;
  assert.equal(over(110 * MIB), 46 * MIB, "110 MiB on a 64 MiB line is 46 MiB past it, not at it");
  assert.equal(over(68 * MIB), 4 * MIB, "and 4 MiB past it is past it, more than its twentieth");
  assert.equal(over(66 * MIB), 0, "while 2 MiB past it, under a twentieth of the line, is at it");
  assert.equal(over(0), 0, "and what holds nothing is within it");
  const past = (folder: number): readonly number[] | undefined =>
    dayWith(64 * MIB, folder).cargo.find((row) => row.name === "the yard's trees")?.each?.past;
  assert.deepEqual(past(140 * MIB), [140 * MIB], "a folder 40 MiB past 100 MiB is past it");
  assert.deepEqual(past(103 * MIB), [], "and one 3 MiB past it, under its twentieth, is at it");
});

it("a folder past what each of its class may hold is counted by its size, never named", () => {
  const account = read();
  const trees = account.cargo.find((row) => row.name === "the yard's trees");
  assert.deepEqual(
    [inGib(trees?.each?.may ?? 0), trees?.each?.past.map(inGib), trees?.folders.length],
    [1, [1.3], 11],
    "one of the eleven trees is past the 1 GiB each may hold",
  );
  const scratch = account.cargo.find((row) => row.name === "quests' scratch");
  assert.deepEqual(
    [inGib(scratch?.each?.may ?? 0), scratch?.each?.past, inGib(scratch?.folders[0] ?? 0)],
    [4, [], 3.1],
    "none of the quests' folders is past the 4 GiB each may hold, the largest holding 3.1",
  );
  assert.deepEqual(
    account.cargo.filter((row) => row.over === 0 && pastALine(row)).map((row) => row.name),
    ["the yard's trees"],
    "one class within its own line holds a folder past the line its folders are held to",
  );
});

it("Joel's line and the guard's budget are read from what the disk's use is held to", () => {
  const account = read();
  assert.deepEqual(
    [inGib(account.line?.may ?? 0), account.line?.over, account.line?.since],
    [667, 0, null],
    "the line is 70% of the disk, and the disk is under it",
  );
  assert.deepEqual(
    [inGib(account.budget?.may ?? 0), inGib(account.budget?.over ?? 0), account.budget?.since],
    [233, 426.4, { days: 30, oldest: "2026-11-11" }],
    "the guard's budget is past, on each of the thirty days kept",
  );
});

it("a path or a folder's name an older daemon tells is read into no account", () => {
  const stray = told(laced());
  for (const record of [stray, { ...stray, budgets: null }]) {
    const { accounts, unread } = accountsOf(holding([record]));
    assert.equal(accounts.length, 1, "the laced record should still read as an account");
    assert.ok(
      !JSON.stringify({ accounts, unread }).includes("secret"),
      "nothing the account holds should carry a path or a folder's name",
    );
    assert.equal(accounts[0]?.notes, 1, "notes told as sentences are read as how many they are");
  }
});

it("a disk off Btrfs divides all it has in use, with no row of the filesystem's own", () => {
  const day = theDay();
  const account = read(told({ btrfs: null, divided_bytes: day["used_bytes"] }));
  assert.equal(account.pool, null, "a disk off Btrfs has no chunks to say");
  assert.ok(
    !account.cargo.some((row) => row.kind === "own"),
    "with no metadata chunks, nothing is the filesystem's own",
  );
  assert.equal(account.btrfs, false, "and it is known as a disk the guard never counts");
});

it("a disk off Btrfs that was never counted waits for no count", () => {
  const day = theDay();
  const lines = (day["budgets"] as { on: string }[]).filter(
    (held) => held.on === "healthy" || held.on === "used",
  );
  const account = read(
    told({
      btrfs: null,
      divided_bytes: day["used_bytes"],
      counted_at: null,
      classes: [],
      budgets: lines,
      shared_between_classes_bytes: 0,
      uncounted_bytes: day["used_bytes"],
    }),
  );
  assert.deepEqual(
    account.cargo.map((row) => [row.kind, row.name, row.holds]),
    [["uncounted", "not counted", account.used]],
    "all it has in use is one row that promises no count",
  );
});

it("a disk not yet counted keeps its swap files and says the rest as not yet counted", () => {
  const day = theDay();
  const swap = (day["classes"] as { name: string }[]).filter((each) => each.name === "swap files");
  const lines = (day["budgets"] as { on: string }[]).filter((held) => held.on !== "class");
  const account = read(
    told({
      counted_at: null,
      classes: swap,
      budgets: lines.slice(0, 2),
      shared_between_classes_bytes: 0,
      uncounted_bytes: null,
    }),
  );
  assert.equal(account.countedAt, null, "no count was kept");
  const uncounted = account.cargo.find((row) => row.kind === "uncounted");
  assert.equal(uncounted?.name, "not yet counted", "a Btrfs disk's count is still to come");
  assert.equal(
    inGib(uncounted?.holds ?? 0),
    480.1,
    "all the data stored but the swap files is not yet counted",
  );
  assert.ok(
    account.cargo.every((row) => row.may === null),
    "with no class held to a line, none is judged",
  );
});

it("budgets that couldn't be read are known as unread, and nothing is judged", () => {
  const account = read(told({ budgets: null, budgets_unread: true }));
  assert.equal(account.unjudged, true, "the daemon's yes is that they went unread");
  assert.deepEqual(
    [account.line, account.budget, overOf(account)],
    [null, null, []],
    "with no budgets read, there is no line and nothing is over one",
  );
  const why = read(told({ budgets: null, budgets_unread: `${STRAY}: expected a size` }));
  assert.equal(why.unjudged, true, "why, as an older daemon tells it, is read as a yes alone");
  assert.equal(read().unjudged, false, "and the day's no is that they were read");
});

it("budgets that did come are read, whatever is still said of their going unread", () => {
  const account = read(told({ budgets_unread: true }));
  assert.equal(account.unjudged, false, "a yes left from before the config was mended is stale");
  assert.equal(overOf(account).length, 4, "so the classes are judged by the budgets told");
});

it("the count's notes are read as how many they are", () => {
  assert.equal(read().notes, 0, "the day's count had none");
  assert.equal(read(told({ count_notes: 2 })).notes, 2, "the daemon tells how many");
  assert.equal(read(told({ count_notes: "two" })).notes, 0, "and what is no count is none");
});

it("a record that says no size is said as unread while the rest still draw", () => {
  const { accounts, unread } = accountsOf(holding([theDay(), { key: "disk-account:/home" }]));
  assert.deepEqual(
    accounts.map((account) => account.mount),
    ["/"],
    "the whole record should still read",
  );
  assert.deepEqual(
    unread,
    ["disk-account:/home, which names no disk or says no size and room"],
    "the record with no size should be named as unread",
  );
});

it("a record whose mount opens on no slash reads into no account, however whole it is", () => {
  // The page's address names a disk only by a mount from the root, so a place for any
  // other could be offered and never shown: the record is unread, as one with no size is.
  const keys = ["disk-account:tank", "disk-account:", "disk-account: /home", "disk-account:~"];
  const others = keys.map((key) => ({ ...theDay(), key }));
  const { accounts, unread } = accountsOf(holding([theDay(), ...others]));
  assert.deepEqual(
    accounts.map((account) => account.mount),
    ["/"],
    "only the record whose mount opens on a slash is a disk",
  );
  assert.equal(unread.length, keys.length, `${unread.length} records were said as unread`);
  for (const key of keys) {
    assert.ok(
      unread.includes(`${key}, which names no disk or says no size and room`),
      `${key} wasn't said as unread, by its key`,
    );
  }
});

it("a key ending on a slash reads into an account whose own address names another mount", () => {
  // The address drops the slashes a name ends on and a key isn't held to that, so such a
  // record is a place whose press shows the disk at the shorter mount, or none (MOUNTED,
  // model.ts). No daemon tells one, and this holds what the page does until a rule moves.
  const keys = ["disk-account:/home/", "disk-account://"];
  const others = keys.map((key) => ({ ...theDay(), key }));
  const { accounts, unread } = accountsOf(holding([theDay(), ...others]));
  assert.deepEqual(unread, [], "a key ending on a slash was said as unread");
  assert.deepEqual(
    accounts.map((account) => [account.mount, namedBy(addressOf(account.mount))]),
    [
      ["/", "/"],
      ["//", "/"],
      ["/home/", "/home"],
    ],
    "each is a disk by its key's own spelling, which its address names less its last slashes",
  );
});

it("a key whose mount the address refuses reads into an account whose address names none", () => {
  // The address refuses a name for what it holds or for its length and a key isn't held to
  // either, so such a record is a place whose press moves the address and no disk (MOUNTED,
  // model.ts). A daemon can tell the first three: it reads the kernel's `\011` back into a
  // tab, and a joiner of no width and a line separator reach its key as written.
  const mounts = [
    ["/run/media/someone/a\tb", "a tab"],
    ["/run/media/someone/a\u200Db", "a joiner of no width"],
    ["/run/media/someone/a\u2028b", "a line separator"],
    [`/${"m".repeat(4096)}`, "4,097 units"],
  ] as const;
  const others = mounts.map(([mount]) => ({ ...theDay(), key: `disk-account:${mount}` }));
  const { accounts, unread } = accountsOf(holding([theDay(), ...others]));
  assert.deepEqual(unread, [], "a key whose mount the address refuses was said as unread");
  for (const [mount, what] of mounts) {
    const aDisk = accounts.some((account) => account.mount === mount);
    assert.ok(aDisk, `the key holding ${what} isn't a disk by its own spelling`);
    assert.equal(namedBy(addressOf(mount)), undefined, `the address of ${what} named a disk`);
  }
});

it("a disk whose record reads into no account is told from one no record names", () => {
  const classes = [{ name: "caches" }];
  const { unread } = accountsOf(
    holding([theDay(), { key: "disk-account:/home" }, told({ key: "disk-account:/srv", classes })]),
  );
  assert.equal(wentUnread(unread, "/home"), true, "the daemon told of /home, and it didn't read");
  assert.equal(wentUnread(unread, "/nix"), false, "no record names /nix");
  assert.equal(wentUnread(unread, "/"), false, "the root's record read whole");
  assert.equal(wentUnread(unread, "/srv"), false, "a class unread leaves its disk an account");
  assert.equal(wentUnread(unread, "/ho"), false, "a mount another opens with is not that disk");
});

it("a record is known by its kind and is read whole with no schema word", () => {
  assert.equal("schema" in theDay(), false, "the daemon's record says no schema");
  const { accounts, unread } = accountsOf(holding([theDay()]));
  assert.equal(accounts.length, 1, "the record should draw");
  assert.deepEqual(unread, [], "a record with no schema word was said as unread");
});

it("two disks come with / first", () => {
  const { accounts } = accountsOf(holding([{ ...theDay(), key: "disk-account:/home" }, theDay()]));
  assert.deepEqual(
    accounts.map((account) => account.mount),
    ["/", "/home"],
    "the root's disk leads, whatever order the daemon told them in",
  );
});

it("the drives' days come oldest first, with what each drive last said of its wear", () => {
  const { days } = read();
  assert.deepEqual(
    [days.length, days[0]?.day, days.at(-1)?.day],
    [10, "2026-12-01", "2026-12-10"],
    "the ten days kept should run from the oldest to the newest",
  );
  const [drive] = days.at(-1)?.drives ?? [];
  assert.deepEqual(
    [drive?.name, drive?.usedPercent, drive?.hoursOn],
    ["nvme0n1", 11, 1161],
    "the newest day holds what the drive last said of itself, under the kernel's name for it",
  );
});

it("a drive told with no name is kept on no day, since nothing says which it is on the next", () => {
  const written = (theDay()["written"] as { disks: object[] }[]).map((each) => ({
    ...each,
    disks: [...each.disks, { written_bytes: 1 }],
  }));
  const drives = read(told({ written })).days.map((day) => day.drives.map((drive) => drive.name));
  assert.ok(
    drives.every((names) => names.length === 1 && names[0] === "nvme0n1"),
    "only the named drive should be kept",
  );
});

it("what keeps the store comes with the kind keeping most alone first, and none where none was read", () => {
  const { store } = read();
  assert.deepEqual(
    store?.keepers.map((keeper) => [keeper.roots, inGib(keeper.alone)]).slice(0, 3),
    [
      [12, 21.6],
      [44, 17.2],
      [31, 8.3],
    ],
    "the kinds should run from the one keeping most alone",
  );
  assert.equal(read(told({ store: null })).store, null, "a store the guard never read is none");
});

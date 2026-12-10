// What the disk's page makes of the disk-account daemon's records, told as
// the daemon tells them: one disk-account:<mount> record a disk. The day
// read here is day.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { accountsOf, foldersPast, judged, overOf } from "../model.ts";
import { GIB, holding, read, since, theDay, told } from "./day.ts";

/** A path, as an older daemon might tell one where the record now has none. */
const STRAY = "/home/someone/secret";

/** A size in MiB, for an amount too small for the page's tenths of a GiB to say. */
const MIB = 2 ** 20;

/** What every row of `account` holds, summed. */
function rowsOf(account: { readonly cargo: readonly { readonly holds: number }[] }): number {
  return account.cargo.reduce((sum, row) => sum + row.holds, 0);
}

/** Every key named `name` anywhere in `value`, by the path to it. */
function keysNamed(value: unknown, name: string, at = ""): string[] {
  if (Array.isArray(value)) {
    return value.flatMap((each, index) => keysNamed(each, name, `${at}[${index}]`));
  }
  if (typeof value !== "object" || value === null) {
    return [];
  }
  return Object.entries(value).flatMap(([key, held]) => [
    ...(key === name ? [`${at}.${key}`] : []),
    ...keysNamed(held, name, `${at}.${key}`),
  ]);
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
  assert.equal(foldersPast(account), 1, "one folder in all is past its own line");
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

it("the day is in the shape the daemon tells: no path, and no name of a folder or a root", () => {
  const day = theDay();
  assert.deepEqual(keysNamed(day, "path"), [], "the daemon tells no path, at any depth");
  assert.deepEqual(keysNamed(day["classes"], "roots"), [], "nor where a class's roots are");
  assert.deepEqual(keysNamed(day["budgets"], "item"), [], "nor which folder is past its line");
  assert.deepEqual(keysNamed(day["store"], "store"), [], "nor where the store is");
  const named = (list: unknown): string[] => keysNamed(list, "name");
  const classes = day["classes"] as { items: object[] }[];
  assert.deepEqual(named(classes.map((each) => each.items)), [], "no folder of a class is named");
  const store = day["store"] as { other_roots: object[]; kinds: object[] };
  assert.deepEqual(named(store.other_roots), [], "no root is named by its link");
  assert.ok(store.other_roots.length > 0, "though the roots no kind names are still told");
  assert.deepEqual(named(day["swap_files"]), [], "a swap file is told by its sizes alone");
  assert.deepEqual(
    [typeof day["count_notes"], typeof day["budgets_unread"], day["kind"]],
    ["number", "boolean", "disk-account"],
    "the count's notes come as how many, unread budgets as a yes or no, with the record's kind",
  );
  // What it does keep: the names a machine declares, and the kernel's for a drive.
  assert.equal(named(classes).length, classes.length, "each class keeps its own name");
  assert.equal(named(store.kinds).length, store.kinds.length, "each kind of root keeps its name");
  const written = day["written"] as { disks: object[] }[];
  assert.equal(named(written).length, written.length, "each day's drive keeps its name");
});

it("a path or a folder's name an older daemon tells is read into no account", () => {
  const day = theDay();
  const laced = {
    ...day,
    path: STRAY,
    swap_files: [{ path: STRAY, bytes: 1, used_bytes: 1 }],
    classes: (day["classes"] as { items: object[] }[]).map((each) => ({
      ...each,
      roots: [STRAY],
      items: each.items.map((item) => ({ ...item, name: STRAY })),
    })),
    count_notes: [`${STRAY} is reached through a link, so nothing is counted as it`],
    budgets: (day["budgets"] as object[]).map((held) => ({ ...held, item: STRAY })),
    budgets_unread: `${STRAY}: expected a size at line 3`,
    store: {
      ...(day["store"] as object),
      store: STRAY,
      other_roots: [{ name: STRAY, roots: 1, alone_bytes: 1, shared_bytes: 1 }],
    },
  };
  for (const record of [laced, { ...laced, budgets: null }]) {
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
  assert.ok(!judged(account), "with no class held to a line, none is judged");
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
  const { accounts, unread } = accountsOf(
    holding([theDay(), { key: "disk-account:/home", schema: "disk-guard.account/2" }]),
  );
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

it("an account in another shape is said, and still read as far as it goes", () => {
  const { accounts, unread } = accountsOf(holding([told({ schema: "disk-guard.account/3" })]));
  assert.equal(accounts.length, 1, "what the page can still read of it is drawn");
  assert.deepEqual(
    unread,
    [
      "disk-account:/, an account as disk-guard.account/3 where this page reads disk-guard.account/2",
    ],
    "the shape the page doesn't know should be said",
  );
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

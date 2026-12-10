// What the disk's page makes of the disk-account daemon's records, told as
// the daemon tells them: one disk-account:<mount> record a disk. The day
// read here is day.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { accountsOf, foldersPast, judged, overOf } from "../model.ts";
import { GIB, holding, read, theDay, told } from "./day.ts";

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

it("the rows sum to what the disk has in use, so no gigabyte goes unsaid", () => {
  const account = read();
  const rows = account.cargo.reduce((sum, row) => sum + row.holds, 0);
  assert.equal(rows, account.used, "every byte in use should be in exactly one row");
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

it("the page reads no path, and no name of a folder, a root or a kind of root", () => {
  const day = theDay();
  const secret = "/home/someone/secret";
  const laced = {
    ...day,
    path: secret,
    swap_files: [{ path: secret, bytes: 1, used_bytes: 1 }],
    classes: (day["classes"] as { items: object[] }[]).map((each) => ({
      ...each,
      roots: [secret],
      items: each.items.map((item) => ({ ...item, name: secret })),
    })),
    budgets: (day["budgets"] as object[]).map((held) => ({ ...held, item: secret })),
    store: {
      ...(day["store"] as { kinds: object[] }),
      store: secret,
      other_roots: [{ name: secret, roots: 1, alone_bytes: 1, shared_bytes: 1 }],
      kinds: (day["store"] as { kinds: object[] }).kinds.map((kind) => ({ ...kind, name: secret })),
    },
    written: (day["written"] as { disks: object[] }[]).map((each) => ({
      ...each,
      disks: each.disks.map((disk) => ({ ...disk, name: secret })),
    })),
  };
  const { accounts, unread } = accountsOf(holding([laced]));
  assert.equal(accounts.length, 1, "the laced record should still read as an account");
  assert.ok(
    !JSON.stringify({ accounts, unread }).includes("secret"),
    "nothing the account holds should carry a path or a folder's name",
  );
});

it("a disk off Btrfs divides all it has in use, with no row of the filesystem's own", () => {
  const day = theDay();
  const account = read(told({ btrfs: null, divided_bytes: day["used_bytes"] }));
  assert.equal(account.pool, null, "a disk off Btrfs has no chunks to say");
  assert.ok(
    !account.cargo.some((row) => row.kind === "own"),
    "with no metadata chunks, nothing is the filesystem's own",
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
  assert.equal(
    inGib(uncounted?.holds ?? 0),
    480.1,
    "all the data stored but the swap files is not yet counted",
  );
  assert.ok(!judged(account), "with no class held to a line, none is judged");
});

it("budgets that couldn't be read are said with why, and nothing is judged", () => {
  const why = "/etc/disk-guard/config.json: expected a size at line 3";
  const account = read(told({ budgets: null, budgets_unread: why }));
  assert.equal(account.unjudged, why, "why the budgets went unread is kept as the daemon said it");
  assert.deepEqual(
    [account.line, account.budget, overOf(account)],
    [null, null, []],
    "with no budgets read, there is no line and nothing is over one",
  );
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
    [drive?.usedPercent, drive?.hoursOn],
    [11, 1161],
    "the newest day holds what the drive last said of itself",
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

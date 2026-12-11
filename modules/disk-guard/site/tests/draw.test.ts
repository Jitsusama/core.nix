// The disk's page under its hold, as the markup it draws: the manifest's
// rows, the sum under them, the disk's own lines, and what stands over the
// rows or under the folds of a disk not judged, not counted or with notes,
// for the day in day.ts and for what a disk may lack. The log and the
// stores are log.test.ts's, and what may never reach the page
// strays.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { caveatOf, linesOf, notesOf, rowOf, sumOf } from "../draw.ts";
import { at, GIB, nameless, read, since, theDay, told } from "./day.ts";
import { MIB, NOW, row, words } from "./drawn.ts";

/** Words that would promise a disk a count to come. */
const PROMISED = /yet|by night|until/u;

it("a row says its name, what it holds, what it may hold and how it stands", () => {
  const account = read();
  assert.ok(
    words(rowOf(row(account, "rest of home"), account, false)).startsWith(
      "rest of home 91.2 GiB may hold 12.0 over by 79.2",
    ),
    "a row past its line should say by how much, in words",
  );
  assert.ok(
    words(rowOf(row(account, "Nix store"), account, false)).startsWith(
      "Nix store 67.7 GiB may hold 72.0 within, 4.3 to spare",
    ),
    "a row within its line should say what it has to spare",
  );
  assert.ok(
    words(rowOf(row(account, "the filesystem's own"), account, false)).startsWith(
      "the filesystem's own 51.3 GiB no line set",
    ),
    "a row held to nothing should say so, with no gauge",
  );
});

it("a row's state is its mark's shape and its gauge as well as its words", () => {
  const account = read();
  const over = rowOf(row(account, "rest of home"), account, false);
  assert.ok(over.includes("mk-over"), "a row past its line hangs the mark that stands through it");
  assert.ok(over.includes('class="break"'), "a gauge run far past its line is cut with a break");
  const within = rowOf(row(account, "Nix store"), account, false);
  assert.ok(within.includes("mk-within"), "a row within its line hangs the mark under it");
  assert.ok(!within.includes('class="past"'), "a row within its line draws nothing past it");
  const unheld = rowOf(row(account, "the filesystem's own"), account, false);
  assert.ok(!unheld.includes("its-line"), "a row held to nothing draws no line");
});

it("a row opens on what its class is for, who makes it, what it shares and how its folders stand", () => {
  const account = read();
  const trees = words(rowOf(row(account, "the yard's trees"), account, true));
  for (const said of [
    "For A checkout of the yard cut from its git store.",
    "Made by The yard's sessions, a tree for a piece of work.",
    "Shares 3.9 GiB more that something outside it holds too, counted as no class's own.",
    "Folders 11 counted apart. The five largest hold 1.3 · 0.9 · 0.9 · 0.8 · 0.8 GiB.",
    "Each may hold 1.0 GiB: one is past it, at 1.3 GiB.",
  ]) {
    assert.ok(trees.includes(said), `the trees' row should say "${said}", not ${trees}`);
  }
  assert.ok(
    rowOf(row(account, "the yard's trees"), account, true).includes("<details open>"),
    "a row drawn again keeps its fold open",
  );
});

it("the swap files' row says the most swap in use over the days kept", () => {
  const account = read();
  const swap = words(rowOf(row(account, "swap files"), account, true));
  assert.ok(
    swap.includes(
      "Fullest Over the 7 days kept, the most in use was 71.4 GiB (8 Dec) and the most written to the disk 26.3 GiB (8 Dec).",
    ),
    `the swap files' row should say swap's most, not ${swap}`,
  );
});

it("the filesystem's own row says what its chunks store and hold empty", () => {
  const account = read();
  const own = words(rowOf(row(account, "the filesystem's own"), account, true));
  assert.ok(
    own.includes("Metadata 27.4 GiB stored, and 23.9 GiB its chunks hold empty"),
    `the filesystem's row should say its metadata, not ${own}`,
  );
  assert.ok(own.includes("System 32.0 MiB of chunks."), "and its system chunks");
});

it("the sum says what's in the hold and what's open make the disk", () => {
  assert.equal(
    words(sumOf(read(), NOW)),
    "659.4 GiB in the hold and 293.5 GiB open make the disk's 952.9 GiB.",
    "the manifest should close on the disk's own sum",
  );
  assert.equal(
    words(sumOf(read(told(since(14 * GIB))), NOW)),
    "673.4 GiB in the hold and 279.5 GiB open make the disk's 952.9 GiB.",
    "what was written since the count is a row of its own, so the sum needs no more words",
  );
});

it("the sum says what has gone since the count, once the rows hold more than the disk does", () => {
  const counted = { counted_at: at("2026-12-10T06:32") };
  const cleared = read(told({ ...since(-100 * GIB), ...counted }));
  assert.equal(
    words(sumOf(cleared, NOW)),
    "559.4 GiB in the hold and 393.5 GiB open make the disk's 952.9 GiB. " +
      "The classes were counted at 06:32, and 100.0 GiB has gone since: " +
      "the rows above still hold it, until the next count.",
    "the sum should say why the rows over it come to more than is in the hold",
  );
  assert.ok(
    words(sumOf(cleared, NOW + 86_400)).includes("were counted yesterday at 06:32"),
    "the count's moment is said against now, so a day on it is yesterday's",
  );
  const dust = read(told({ ...since(-10 * MIB), ...counted }));
  assert.ok(
    !sumOf(dust, NOW).includes("gone since"),
    "ten MiB gone is under what the page's tenths can say, so nothing is said of it",
  );
});

it("a line's share is its share of what the lines sum to, as the command has it", () => {
  const lines = [
    { name: "data stored", bytes: 300 * GIB },
    { name: "unallocated", bytes: 100 * GIB },
  ];
  const said = words(linesOf(read(told({ lines }))));
  assert.ok(
    said.includes("data stored 300.0 GiB 75.0%") && said.includes("unallocated 100.0 GiB 25.0%"),
    `lines that sum to less than the disk's size should still share a hundred, not ${said}`,
  );
});

it("a line the disk's use is at, to a tenth, is said as at it", () => {
  const line = read().line?.may ?? 0;
  const said = words(linesOf(read(told({ used_bytes: line + 10 * MIB }))));
  assert.ok(
    said.includes("Your line 667.0 GiB, 70% of the disk. The disk is at it."),
    `ten MiB past the line should read as at it, not ${said}`,
  );
});

it("the disk's own lines are listed with their shares, then the two lines its use is held to", () => {
  const said = words(linesOf(read()));
  assert.ok(
    said.includes("data stored 608.1 GiB 63.8%"),
    `the first line should be the data, not ${said}`,
  );
  assert.ok(
    said.includes("Your line 667.0 GiB, 70% of the disk. The disk is under it by 7.6 GiB."),
    "Joel's line should say how far under it the disk is",
  );
  assert.ok(
    said.includes(
      "The guard's budget 233.0 GiB, 24.5% of the disk. The disk is past it by 426.4 GiB. " +
        "Past it on each of the 30 days its use is kept for, the oldest 11 Nov.",
    ),
    "the guard's budget should say how far past it the disk is, and since when",
  );
});

it("what stands over the rows says a disk not judged or not counted, and nothing otherwise", () => {
  assert.equal(caveatOf(read()), "", "a disk counted and judged needs no word over its rows");
  assert.equal(
    caveatOf(read(told({ counted_at: null }))),
    "The guard hasn't counted this disk's classes yet. " +
      "It counts a Btrfs disk by night, once its machine declares classes.",
    "a Btrfs disk never counted says so, and when it will be",
  );
  assert.equal(
    words(caveatOf(read(told({ budgets: null, budgets_unread: true })))),
    "What this machine holds the disk to couldn't be read, so nothing here is judged against it. " +
      "disk-guard account in a terminal says why.",
    "budgets that went unread say so in one sentence, and where why is said",
  );
});

it("classes told with no name are said once over the rows, with the budgets told with no class", () => {
  const one = read(told(nameless(["rest of home"])));
  assert.equal(
    words(caveatOf(one)),
    "One class is told with no name, because its name holds a slash, and one budget with it, " +
      "so it is judged against no line. disk-guard account in a terminal names it.",
    "a class told with no name is said so, with the budget on it and where its name is said",
  );
  assert.ok(
    words(rowOf(row(one, "a class not named"), one, false)).startsWith(
      "a class not named 91.2 GiB no line told",
    ),
    "and its row says what it holds, and that no line is told for it",
  );
  assert.equal(
    words(caveatOf(read(told(nameless(["rest of home", "the yard's trees"]))))),
    "Two classes are told with no name, because their names hold a slash, and three budgets " +
      "with them, so they are judged against no line. disk-guard account in a terminal names them.",
    "two are counted, with the budget on each and the one on a folder of the second",
  );
  const unheld = { ...nameless(["rest of home"]), budgets: null, budgets_unread: true };
  assert.equal(
    words(caveatOf(read(told(unheld)))),
    "What this machine holds the disk to couldn't be read, so nothing here is judged against it. " +
      "disk-guard account in a terminal says why. One class is told with no name, because its " +
      "name holds a slash. disk-guard account in a terminal names it.",
    "with no budget told it says the class alone, after what stands over every row",
  );
  const classes = (nameless(["rest of home"])["classes"] as { name: string | null }[]).map(
    (each) => (each.name === null ? { ...each, own_bytes: null } : each),
  );
  assert.equal(
    words(caveatOf(read(told({ ...nameless(["rest of home"]), classes })))),
    "One budget is told with no class, because the class's name holds a slash. " +
      "disk-guard account in a terminal names it.",
    "a budget whose class is no row, having no size, is still said",
  );
});

it("a disk off Btrfs is told no count is to come, over its rows and in its one row", () => {
  const day = theDay();
  const account = read(
    told({
      btrfs: null,
      divided_bytes: day["used_bytes"],
      counted_at: null,
      classes: [],
      shared_between_classes_bytes: 0,
      uncounted_bytes: day["used_bytes"],
    }),
  );
  const said = [
    caveatOf(account),
    ...account.cargo.map((each) => words(rowOf(each, account, true))),
  ].join(" ");
  assert.ok(
    said.startsWith(
      "The guard counts the classes of a Btrfs disk, and this disk isn't one, " +
        "so its use isn't divided by class. not counted 659.4 GiB",
    ),
    `a disk off Btrfs should say why it has no classes, not ${said}`,
  );
  assert.ok(!PROMISED.test(said), "and promise no count");
});

it("the count's notes are said as how many they are, and where they are said", () => {
  assert.equal(notesOf(read()), "", "a count with no notes says nothing of them");
  assert.equal(
    words(notesOf(read(told({ count_notes: 1 })))),
    "The count had one note on what this machine declares. disk-guard account in a terminal says it.",
    "one note is said as one",
  );
  assert.equal(
    words(notesOf(read(told({ count_notes: 3 })))),
    "The count had three notes on what this machine declares. disk-guard account in a terminal says them.",
    "and three as three",
  );
});

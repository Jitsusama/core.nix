// The disk's page under its hold, as the markup it draws: the manifest's
// rows, the sum and the disk's own lines, the log and the stores, for the
// day in day.ts and for what a disk may lack.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { caveatOf, linesOf, logOf, notesOf, rowOf, storesOf, sumOf } from "../draw.ts";
import type { Account, Cargo } from "../model.ts";
import { at, GIB, read, theDay, told } from "./day.ts";

/** The afternoon of the day the account was read on, on this machine's clock. */
const NOW = at("2026-12-10T14:05");

/** Markup a record's hostile words would make, were they drawn as markup. */
const MARKUP = /<b>|<img|onmouseover='x'/u;

/** The row named `name` in `account`, which the day holds. */
function row(account: Account, name: string): Cargo {
  const found = account.cargo.find((each) => each.name === name);
  if (found === undefined) {
    throw new Error(`the account has no row named ${name}`);
  }
  return found;
}

/** `markup` as the words a reader sees, its tags and the space between them left out. */
function words(markup: string): string {
  return markup
    .replace(/<[^>]*>/gu, " ")
    .replace(/&#39;/gu, "'")
    .replace(/\s+/gu, " ")
    .replace(/ ([.,:])/gu, "$1")
    .trim();
}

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

it("every word a record gave is drawn as words, never as markup", () => {
  const hostile = "Mend the <b>Hull</b> & \"oars\" ' onmouseover='x' <img src=x>";
  const day = theDay();
  const classes = (day["classes"] as { name: string }[]).map((each) =>
    each.name === "caches" ? { ...each, name: hostile, for: hostile, made_by: hostile } : each,
  );
  const store = day["store"] as { kinds: object[] };
  const kinds = store.kinds.map((kind) => ({ ...kind, for: hostile, made_by: hostile }));
  const account = read(
    told({
      classes,
      count_notes: [hostile],
      store: { ...store, kinds },
      lines: [{ name: hostile, bytes: GIB }],
    }),
  );
  const drawn = [
    rowOf(row(account, hostile), account, true),
    notesOf(account),
    storesOf(account.store, NOW),
    linesOf(account),
    caveatOf(read(told({ budgets: null, budgets_unread: hostile }))),
  ].join("");
  assert.ok(!MARKUP.test(drawn), "no word of a record should be drawn as markup");
  assert.ok(
    drawn.includes("Mend the &lt;b&gt;Hull&lt;/b&gt;"),
    "the words themselves should still be said",
  );
});

it("the sum says what's in the hold and what's open make the disk", () => {
  assert.equal(
    words(sumOf(read())),
    "659.4 GiB in the hold and 293.5 GiB open make the disk's 952.9 GiB.",
    "the manifest should close on the disk's own sum",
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

it("the log says what the drive was written a day, at the most, and how worn it is", () => {
  const said = words(logOf(read()));
  assert.ok(
    said.includes(
      "1.7 TiB a day written to the drive over the nine days kept before the newest, and 2.2 TiB at the most, on 8 Dec.",
    ),
    `the log should open on the drive's writes a day, not ${said}`,
  );
  assert.ok(
    said.includes(
      "On 10 Dec, the newest day kept, 661.2 GiB, of which 111.8 GiB was memory swapped out.",
    ),
    "the newest day should be said apart, with what of it was swapped out",
  );
  assert.ok(
    said.includes(
      "11 in a hundred of the drive's rated life is used, after 63.3 TiB written in 1,161 hours powered on.",
    ),
    "the drive's wear should be said as it last said it",
  );
});

it("the log says each drive apart where there are two, and waits where no day is kept", () => {
  const day = theDay();
  const two = (day["written"] as { disks: object[] }[]).map((each) => ({
    ...each,
    disks: [...each.disks, { written_bytes: 1e9 }],
  }));
  const said = words(logOf(read(told({ written: two }))));
  assert.ok(
    said.includes("written to the first drive"),
    "the first drive should be named as the first",
  );
  assert.ok(said.includes("written to the second drive"), "and the second as the second");
  assert.equal(
    words(logOf(read(told({ written: [] })))),
    "The guard keeps each day's writes here once it has run a day.",
    "with no day kept, the log says what will fill it",
  );
});

it("the stores say what the store holds, what no root keeps, and each kind by what it's for", () => {
  const { store } = read(
    told({ store: { ...(theDay()["store"] as object), at: at("2026-12-10T06:41") } }),
  );
  const said = words(storesOf(store, NOW));
  assert.ok(
    said.startsWith(
      "121.3 GiB unpacked in 81,204 paths of the Nix store. No root keeps 9.8 GiB of it, in 6,512 paths: " +
        "the most a collection would take. As the guard read it at 06:41.",
    ),
    `the stores should open on the store's totals, not ${said}`,
  );
  assert.ok(
    said.includes(
      "Systems to boot back into made by each switch 12 roots 21.6 GiB alone · 14.9 with others",
    ),
    "each kind should be said by what it's for, who makes it and what it keeps",
  );
  assert.ok(
    said.endsWith(
      "More than one kind keeps 15.2 GiB. Six more roots that no kind names keep 921.6 MiB alone.",
    ),
    "what kinds share and the roots no kind names close the stores",
  );
  assert.ok(
    storesOf(store, NOW).includes("<code>nix profile</code>"),
    "what a declaration sets between backticks is drawn as code",
  );
});

it("the stores wait where the guard has read none", () => {
  assert.equal(
    words(storesOf(null, NOW)),
    "The guard reads what keeps the Nix store with the night's count, and has read none yet.",
    "with no store read, the stores say what will fill them",
  );
});

it("what stands over the rows says a disk not judged or not counted, and nothing otherwise", () => {
  assert.equal(caveatOf(read()), "", "a disk counted and judged needs no word over its rows");
  assert.ok(
    caveatOf(read(told({ counted_at: null }))).startsWith(
      "The guard hasn't counted this disk's classes yet.",
    ),
    "a disk never counted says so",
  );
  assert.ok(
    caveatOf(read(told({ budgets: null, budgets_unread: "its config wouldn't read" }))).endsWith(
      "nothing here is judged against it: its config wouldn&#39;t read",
    ),
    "budgets that went unread say why, as the daemon said it",
  );
});

// What a record may never put on the disk's page, tried over everything
// the page draws of an account, every fold open: words as markup, something
// that is no size reckoned with as one, and a path or a folder's name, which
// the daemon leaves out and an older one might tell.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { caveatOf, linesOf, logOf, notesOf, rowOf, storesOf, sumOf } from "../draw.ts";
import { holdOf } from "../hold.ts";
import type { Account } from "../model.ts";
import { headline, lede, stamps } from "../words.ts";
import { GIB, read, theDay, told } from "./day.ts";
import { NOW, row, withDrive, written } from "./drawn.ts";

/** Markup a record's hostile words would make, were they drawn as markup. */
const MARKUP = /<b>|<img|onmouseover='x'/u;

/** Words that are markup, and a quote that would break out of an attribute. */
const HOSTILE = "Mend the <b>Hull</b> & \"oars\" ' onmouseover='x' <img src=x>";

/** A path, as an older daemon might tell one where the record now has none. */
const STRAY = "/home/someone/secret";

/** Everything the page draws of `account`, every fold's words among it. */
function everything(account: Account): string {
  return [
    ...account.cargo.map((each) => rowOf(each, account, true)),
    sumOf(account, NOW),
    linesOf(account),
    caveatOf(account),
    notesOf(account),
    logOf(account, NOW),
    storesOf(account.store, NOW),
    holdOf(account, 960, null),
    holdOf(account, 358, null),
    JSON.stringify(headline(account)),
    lede(account, NOW),
    stamps(account, NOW),
  ].join("\n");
}

/** The day's record laced with what an older daemon told and this one leaves out. */
function laced(): { readonly [field: string]: unknown } {
  const day = theDay();
  return {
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
}

it("every word a record gave is drawn as words, never as markup", () => {
  const day = theDay();
  const classes = (day["classes"] as { name: string }[]).map((each) =>
    each.name === "caches" ? { ...each, name: HOSTILE, for: HOSTILE, made_by: HOSTILE } : each,
  );
  const budgets = (day["budgets"] as { class: string | null }[]).map((held) =>
    held.class === "caches" ? { ...held, class: HOSTILE, budget_bytes: GIB } : held,
  );
  const store = day["store"] as { kinds: object[] };
  const kinds = [
    ...store.kinds.map((kind) => ({ ...kind, for: HOSTILE, made_by: HOSTILE })),
    { name: HOSTILE, roots: 1, alone_bytes: 1, shared_bytes: 1 },
  ];
  // A second drive, so each is said by its name, and a day that is no date.
  const days = withDrive(HOSTILE, GIB);
  days.push({ day: HOSTILE, swapped_out_bytes: GIB, disks: [{ name: HOSTILE, written_bytes: 1 }] });
  const peaks = (day["swap_peaks"] as object[]).map((peak) => ({ ...peak, day: HOSTILE }));
  const account = read(
    told({
      classes,
      budgets,
      written: days,
      swap_peaks: peaks,
      store: { ...store, kinds },
      lines: [{ name: HOSTILE, bytes: GIB }],
    }),
  );
  assert.equal(row(account, HOSTILE).over > 0, true, "the hostile class should be over, and led");
  assert.ok(!MARKUP.test(everything(account)), "no word of a record should be drawn as markup");
  for (const [where, said] of [
    ["its row", rowOf(row(account, HOSTILE), account, true)],
    ["the lines", linesOf(account)],
    ["the log", logOf(account, NOW)],
    ["the stores", storesOf(account.store, NOW)],
    ["the swap files' row", rowOf(row(account, "swap files"), account, true)],
  ] as const) {
    assert.ok(
      said.includes("Mend the &lt;b&gt;Hull&lt;/b&gt;"),
      `the words themselves should still be said in ${where}`,
    );
  }
});

it("a size that is no number is never drawn, as words or as markup", () => {
  const day = theDay();
  const classes = (day["classes"] as { name: string; own_bytes: number; items: object[] }[]).map(
    (each) => ({
      ...each,
      own_bytes: each.name === "caches" ? HOSTILE : each.own_bytes,
      shared_bytes: HOSTILE,
      items: each.items.map(() => ({ own_bytes: HOSTILE, shared_bytes: HOSTILE })),
    }),
  );
  const days = written().map((each) => ({
    ...each,
    swapped_out_bytes: HOSTILE,
    disks: each.disks.map((disk) => ({ ...disk, hours_on: HOSTILE, used_percent: HOSTILE })),
  }));
  const store = { ...(day["store"] as object), unrooted_bytes: HOSTILE, shared_bytes: HOSTILE };
  const account = read(
    told({
      classes,
      written: days,
      store,
      count_notes: HOSTILE,
      uncounted_bytes: HOSTILE,
      shared_between_classes_bytes: HOSTILE,
      read_at: HOSTILE,
      counted_at: HOSTILE,
      lines: [{ name: "data stored", bytes: HOSTILE }],
    }),
  );
  const drawn = everything(account);
  assert.ok(!drawn.includes("Hull"), "what stood where a size belongs should be drawn nowhere");
  assert.ok(!drawn.includes("NaN"), "nor reckoned with, as if it were a size");
});

it("a path or a folder's name an older daemon tells is drawn nowhere", () => {
  for (const record of [laced(), { ...laced(), budgets: null }]) {
    const account = read(told(record));
    assert.ok(
      !everything(account).includes("secret"),
      "no path and no folder's name should be drawn, whichever fold is open",
    );
    assert.ok(
      notesOf(account).startsWith("The count had one note"),
      "the notes should still be said, as how many they are",
    );
  }
  assert.ok(
    caveatOf(read(told({ ...laced(), budgets: null }))).startsWith(
      "What this machine holds the disk to couldn't be read",
    ),
    "and budgets that went unread should still be said so",
  );
});

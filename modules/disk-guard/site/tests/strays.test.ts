// What a record may never put on the disk's page, tried over everything
// the page draws of an account, every fold unfolded and each row opened in
// turn: words as markup, a word every object answers to read as one of the
// page's own, something that is no size reckoned with as one, a scale with
// nothing to divide by, and a path or a folder's name, which the daemon
// leaves out and an older one might tell. What site.ts writes of its
// own, the disks' row and what stands for a disk not told, is the live
// test's to hold, with a hostile mount among the disks.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { caveatOf, outline } from "../draw.ts";
import { holdOf } from "../hold.ts";
import type { Account } from "../model.ts";
import { RESTS } from "../outline.ts";
import { GIB, laced, read, theDay, told } from "./day.ts";
import { NOW, withDrive, written } from "./drawn.ts";

/**
 * Markup a record's hostile words would make, were they drawn as markup: a tag, or an
 * attribute of their own once their double quote had closed the one they were written
 * in. Every attribute the page writes a record's word into is double-quoted, a row's
 * data-id and a crate's data-key among them, so that is the quote that would break out
 * of one.
 */
const MARKUP = /<b>|<img|onmouseover="x"/u;

/** Words that are markup, and a quote that would break out of an attribute. */
const HOSTILE = 'Mend the <b>Hull</b> & "oars" onmouseover="x" \' <img src=x>';

/** The room a desk's window gives the hull, and a phone's. */
const ROOMS = [
  { wide: 575, rem: 16 },
  { wide: 254, rem: 15 },
];

/** Every fold there is, and the second fold of each: unfolded, no row stands behind one. */
const UNFOLDED = new Set([...RESTS.keys(), ...RESTS.values()]);

/** Everything the page draws of `account`: each row opened in turn, at both widths. */
function everything(account: Account): string {
  const rows = account.cargo.map((row) => row.key);
  const all = ROOMS.flatMap((room) =>
    ["hold", "store", "drive", ...rows].map((id) => {
      const drawn = outline(account, { path: [id], unfolded: UNFOLDED }, { now: NOW, room });
      // A row behind a fold left shut would be drawn nowhere, and so hold nothing to find.
      assert.ok(!rows.includes(id) || drawn.includes('role="group"'), `${id} wasn't drawn open`);
      return drawn;
    }),
  );
  return [...all, caveatOf(account, NOW)].join("\n");
}

/** What the row keyed `id` opens on, in `account`'s outline. */
function inside(account: Account, id: string): string {
  const [room] = ROOMS;
  const drawn = outline(
    account,
    { path: [id], unfolded: UNFOLDED },
    { now: NOW, room: room ?? { wide: 0, rem: 0 } },
  );
  const from = drawn.indexOf('<div class="in" role="group">');
  return drawn.slice(from, drawn.indexOf('<div class="node', from));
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
  const hostile = account.cargo.find((each) => each.name === HOSTILE);
  assert.equal((hostile?.over ?? 0) > 0, true, "the hostile class should be over");
  assert.ok(
    holdOf(account, { wide: 4000, rem: 16 }).includes(
      'data-key="class:Mend the &lt;b&gt;Hull&lt;/b&gt; &amp; ',
    ),
    "and a crate, which keeps its name in an attribute, where its quote comes next",
  );
  assert.ok(!MARKUP.test(everything(account)), "no word of a record should be drawn as markup");
  for (const [where, said] of [
    ["its row", inside(account, hostile?.key ?? "")],
    ["the hold's lines", inside(account, "hold")],
    ["the drive", inside(account, "drive")],
    ["the store", inside(account, "class:Nix store")],
    ["the swap files' row", inside(account, "class:swap files")],
  ] as const) {
    assert.ok(
      said.includes("Mend the &lt;b&gt;Hull&lt;/b&gt;"),
      `the words themselves should still be said in ${where}`,
    );
  }
});

it("a kind of root said to be for a word every object answers to is drawn as any other kind", () => {
  const store = theDay()["store"] as { kinds: object[] };
  const inherited = ["constructor", "toString", "valueOf", "hasOwnProperty", "__proto__"];
  const kinds = inherited.map((word) => ({
    name: "a kind",
    for: word,
    roots: 1,
    alone_bytes: GIB,
  }));
  const account = read(told({ store: { ...store, kinds } }));
  const said = inside(account, "class:Nix store");
  for (const word of ["Constructor", "ToString", "ValueOf", "HasOwnProperty", "__proto__"]) {
    assert.ok(
      said.includes(`<span class="what">${word}</span>`),
      `a kind for ${word} should be said by that word, as its machine says it`,
    );
  }
  assert.ok(!MARKUP.test(everything(account)), "and nothing of it is drawn as markup");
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

it("a record that divides nothing while its classes are counted draws no NaN", () => {
  // No ordinary disk says so: nothing stored to divide, told outright or as the data its
  // Btrfs lines say is stored, under classes that were counted holding something.
  const pool = theDay()["btrfs"] as { data: object };
  const nothing = { ...pool, data: { ...pool.data, stored_bytes: 0 } };
  for (const record of [{ divided_bytes: 0 }, { divided_bytes: undefined, btrfs: nothing }]) {
    const account = read(told(record));
    assert.equal(account.divided, 0, "the disk should divide nothing");
    assert.ok(account.cleared > 0, "while its classes are counted as holding something");
    const drawn = everything(account);
    assert.ok(!drawn.includes("NaN"), "nothing should be drawn at no number");
    assert.ok(
      !holdOf(account, { wide: 960, rem: 16 }).includes('data-key="class:'),
      "and no class's crate stowed to a scale that has nothing to divide by",
    );
  }
});

it("a path or a folder's name an older daemon tells is drawn nowhere", () => {
  for (const record of [laced(), { ...laced(), budgets: null }]) {
    const account = read(told(record));
    assert.ok(
      !everything(account).includes("secret"),
      "no path and no folder's name should be drawn, whichever fold is open",
    );
    assert.ok(
      inside(account, "hold").includes("The count had one note"),
      "the notes should still be said, as how many they are",
    );
  }
  assert.ok(
    caveatOf(read(told({ ...laced(), budgets: null })), NOW).startsWith(
      "What this machine holds the disk to couldn't be read",
    ),
    "and budgets that went unread should still be said so",
  );
});

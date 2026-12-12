// The outline as markup: the hold first, the rows past a line, the fold
// and the drive last; a row's drawing, name, phrase and figure, what is
// past a line in gold after its diamond; the fold opened to rows at the
// same level and the second fold after nine; the classes held to no line
// apart from those within theirs, behind a fold that says so or as rows;
// one row opened under itself with nothing in the markup of where the
// cursor is; what stands under the outline of a disk not judged, not
// counted, or with classes told no name; and the disks as places to go,
// each mount isolated.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { caveatOf, outline, placesOf } from "../draw.ts";
import type { Account } from "../model.ts";
import { DRIVE, HOLD, MORE, STORE, UNHELD, UNHELD_MORE, WITHIN } from "../outline.ts";
import { nameless, read, theDay, told } from "./day.ts";
import { NOW, words } from "./drawn.ts";

const CONTEXT = { now: NOW, room: { wide: 575, rem: 16 } };

/** What a row's markup opens with, up to the end of its first tag. */
const OPENING_TAG = /^[^>]*>/u;
/** The hold's line: its drawing, its name, its phrase and its figure, in that order. */
const HOLD_LINE =
  /<span class="sap"><svg class="drawn"[^>]*>.*?<\/svg><\/span><span class="name">The hold<\/span><span class="says">69\.2% full · 7\.6 GiB under your line<\/span><span class="when">659\.4 GiB<\/span>/u;
/** A row's own tag. */
const ROW_TAG = /<div class="node [^>]*>/gu;
/** How a row's tag ends: its level, whether it is open, and no cursor. */
const UNMARKED = / aria-level="1" aria-expanded="(true|false)" aria-selected="false">$/u;
/** The row of rest of home, open deepest, with what it holds under its line. */
const OPENED =
  /<div class="node cargo open deepest" role="treeitem" data-id="class:rest of home"[^>]*aria-expanded="true"[^>]*><button .*?<\/button><div class="in" role="group"><p class="kid worth">/u;

/** The outline of `account` with `path` opened and `unfolded` unfolded. */
function drawn(
  account: Account,
  path: readonly string[] = [],
  unfolded: readonly string[] = [],
): string {
  return outline(account, { path, unfolded: new Set(unfolded) }, CONTEXT);
}

/** Each row of `markup`, in order: the id it's named by, and its classes. */
function rows(markup: string): readonly (readonly [id: string, classes: string])[] {
  return [...markup.matchAll(/<div class="node ([^"]*)" role="treeitem" data-id="([^"]*)"/gu)].map(
    ([, classes = "", id = ""]) => [id, classes],
  );
}

/** The line of the row named `id` in `markup`, as the words a reader sees. */
function lineOf(markup: string, id: string): string {
  const from = markup.indexOf(`data-id="${id}"`);
  return words(markup.slice(from, markup.indexOf("</button>", from)).replace(OPENING_TAG, ""));
}

it("the outline is the hold, then each row past a line, then the fold, and the drive last", () => {
  assert.deepEqual(
    rows(drawn(read())).map(([id]) => id),
    [
      HOLD,
      "class:rest of home",
      "class:cargo&#39;s builds",
      "class:the yard&#39;s git store",
      "class:quests&#39; scratch",
      "class:the yard&#39;s trees",
      WITHIN,
      DRIVE,
    ],
  );
});

it("a row is its drawing, its name, one phrase and one figure", () => {
  const markup = drawn(read());
  assert.equal(lineOf(markup, HOLD), "The hold 69.2% full · 7.6 GiB under your line 659.4 GiB");
  assert.equal(lineOf(markup, "class:rest of home"), "rest of home over by 79.2 91.2 GiB");
  assert.equal(
    lineOf(markup, "class:the yard&#39;s trees"),
    "the yard's trees one folder is past its own line 7.6 GiB",
  );
  assert.equal(
    lineOf(markup, WITHIN),
    "Within their lines 14 classes, the largest swap files 344.7 GiB",
  );
  assert.equal(lineOf(markup, DRIVE), "The drive 1.7 TiB a day · 11 in 100 of its life 63.3 TiB");
  assert.match(markup, HOLD_LINE, "in that order, the drawing first");
});

it("what is past a line is gold after its diamond, and nothing else is", () => {
  const markup = drawn(read(), [], [WITHIN]);
  const gold = [...markup.matchAll(/<span class="asks"><svg class="dia".*?<\/svg>(.*?)<\/span>/gu)];
  assert.deepEqual(
    gold.map(([, said]) => said),
    [
      "over by 79.2",
      "over by 33.3",
      "over by 8.3",
      "over by 7.3",
      "one folder is past its own line",
    ],
    "the five rows past a line, and no row inside its own",
  );
});

it("every row is pressed whole, by a button that draws nothing of where the cursor is", () => {
  const markup = drawn(read(), [HOLD]);
  for (const row of markup.match(ROW_TAG) ?? []) {
    assert.match(row, UNMARKED);
  }
  assert.equal(
    [...markup.matchAll(/<button type="button" class="line" tabindex="-1">/gu)].length,
    rows(markup).length,
  );
  assert.ok(!markup.includes("here"), "the cursor is the page's to mark");
});

it("the fold opens to rows at the same level, nine listed and the rest behind a second fold", () => {
  const shut = rows(drawn(read()));
  const open = rows(drawn(read(), [], [WITHIN]));
  assert.equal(open.length, shut.length + 10, "nine rows and the second fold");
  const inside = open.slice(7, 17);
  assert.deepEqual(
    inside.map(([, classes]) => classes),
    [...Array.from({ length: 9 }, () => "cargo resting"), "fold more resting"],
    "each a size smaller, at the fold's own level",
  );
  assert.equal(open[6]?.[1], "fold group open", "and the fold says it is open");
  assert.equal(open.at(-1)?.[0], DRIVE, "the drive is still last");
  const markup = drawn(read(), [], [WITHIN]);
  assert.equal(lineOf(markup, "class:swap files"), "swap files at its line 128.0 GiB");
  assert.equal(lineOf(markup, "class:Nix store"), "Nix store 4.3 to spare 67.7 GiB");
  assert.equal(lineOf(markup, "own"), "the filesystem's own no line set 51.3 GiB");
  assert.equal(lineOf(markup, MORE), "and 8 more, each under 4 GiB");
  const all = rows(drawn(read(), [], [WITHIN, MORE]));
  assert.equal(all.length, shut.length + 17, "the second fold gives way to the rows it stood for");
  assert.ok(!all.some(([id]) => id === MORE));
});

it("lines beside the classes held to a line stand before the fold of classes held to none", () => {
  // No class is held to a line, so no fold of those within theirs is drawn; what classes
  // share and what none has counted still are, and are no rows of the fold of those that aren't.
  const beside = (theDay()["budgets"] as { on: string }[]).filter((held) => held.on !== "class");
  const open = drawn(read(told({ budgets: beside })), [], [UNHELD]);
  const ids = rows(open).map(([id]) => id);
  const fold = ids.indexOf(UNHELD);
  assert.ok(lineOf(open, UNHELD).startsWith("Held to no line 18 classes"), "lines that read");
  for (const id of ["between", "uncounted"]) {
    const at = ids.indexOf(id);
    assert.ok(
      at > 0 && at < fold,
      `${id}, held to a line, stood after the open fold as if the fold had opened to it`,
    );
  }
  assert.deepEqual(
    ids.slice(-2),
    [UNHELD_MORE, DRIVE],
    "nothing but the drive follows the fold's own rows",
  );
});

it("classes whose lines couldn't be read stand behind a fold that says not judged, and no row says within", () => {
  const account = read(told({ budgets: null, budgets_unread: true }));
  const shut = drawn(account);
  assert.deepEqual(
    rows(shut).map(([id, classes]) => [id, classes]),
    [
      [HOLD, "hold"],
      [UNHELD, "fold group"],
      [DRIVE, "drive"],
    ],
    "nothing is past a line and nothing within one, where none could be read",
  );
  assert.equal(
    lineOf(shut, UNHELD),
    "Not judged 19 classes, the largest the yard's git store 659.4 GiB",
    "they are held to lines the page couldn't read, so it says none is set for none of them",
  );
  const open = drawn(account, [], [UNHELD]);
  assert.equal(rows(open).length, 3 + 9 + 1, "nine rows and a second fold of its own");
  assert.equal(
    lineOf(open, "class:the yard&#39;s git store"),
    "the yard's git store not judged 143.3 GiB",
  );
  const judged = rows(open).filter(([id]) => id.startsWith("class:"));
  assert.ok(judged.length > 0, "the fold lists classes");
  for (const [id] of judged) {
    assert.ok(lineOf(open, id).includes(" not judged "), `${id} was said to have no line set`);
  }
  assert.equal(lineOf(open, UNHELD_MORE), "and 13 more, each under 19 GiB");
  assert.equal(rows(drawn(account, [], [UNHELD, UNHELD_MORE])).length, 3 + 22);
  for (const markup of [shut, open]) {
    assert.ok(!markup.includes("Within their lines"), "no row is said as within a line");
    assert.ok(!markup.includes('class="asks"'), "and none is gold");
  }
});

it("more than a few classes truly held to no line stand behind a fold that says so", () => {
  const none = new Set(["caches", "checkouts", "logs and journal", "the yard's tools"]);
  const budgets = (theDay()["budgets"] as { class: string | null }[]).filter(
    (held) => held.class === null || !none.has(held.class),
  );
  const account = read(told({ budgets }));
  assert.ok(
    lineOf(drawn(account), UNHELD).startsWith("Held to no line 4 classes, the largest "),
    "the budgets read, so a class with none has none",
  );
  assert.equal(lineOf(drawn(account, [], [UNHELD]), "class:caches"), "caches no line set 19.4 GiB");
});

it("a few classes held to no line stand as rows of their own, before the fold of those within", () => {
  const budgets = (theDay()["budgets"] as { class: string | null }[]).filter(
    (held) => held.class !== "caches" && held.class !== "checkouts",
  );
  const markup = drawn(read(told({ budgets })));
  assert.deepEqual(
    rows(markup).slice(-4),
    [
      ["class:caches", "cargo resting"],
      ["class:checkouts", "cargo resting"],
      [WITHIN, "fold group"],
      [DRIVE, "drive"],
    ],
    "over the fold, so neither reads as a row it has opened to",
  );
  assert.equal(
    lineOf(markup, WITHIN),
    "Within their lines 12 classes, the largest swap files 306.4 GiB",
  );
  assert.equal(lineOf(markup, "class:caches"), "caches no line set 19.4 GiB");
  const open = rows(drawn(read(told({ budgets })), [], [WITHIN])).map(([id]) => id);
  assert.deepEqual(
    [open.indexOf("class:checkouts") + 1, open.length - open.indexOf(WITHIN)],
    [open.indexOf(WITHIN), 1 + 9 + 1 + 1],
    "and open, the fold's own rows are all that stand between it and the drive",
  );
});

it("a row on the open path holds what it opens on under itself, and is the one open deepest", () => {
  const markup = drawn(read(), ["class:rest of home"]);
  assert.match(markup, OPENED);
  assert.equal([...markup.matchAll(/role="group"/gu)].length, 1, "one row is open at a time");
  assert.ok(drawn(read(), [HOLD]).includes('<div class="plate">'), "the hold opens on the hull");
  assert.ok(drawn(read(), [DRIVE]).includes("Written a day"), "and the drive on its days");
  assert.ok(
    drawn(read(), ["class:Nix store"], [WITHIN]).includes("No root keeps"),
    "and the Nix store, inside the fold, on what keeps it",
  );
});

it("a class's name is drawn as words wherever it is written", () => {
  const hostile = 'Mend the <b>Hull</b> & "oars"';
  const classes = (theDay()["classes"] as { name: string }[]).map((each) =>
    each.name === "rest of home" ? { ...each, name: hostile } : each,
  );
  const budgets = (theDay()["budgets"] as { class: string | null }[]).map((held) =>
    held.class === "rest of home" ? { ...held, class: hostile } : held,
  );
  const markup = drawn(read(told({ classes, budgets })));
  assert.ok(
    markup.includes('data-id="class:Mend the &lt;b&gt;Hull&lt;/b&gt; &amp; &quot;oars&quot;"'),
    "its id closes no attribute",
  );
  assert.ok(
    markup.includes(
      '<span translate="no">Mend the &lt;b&gt;Hull&lt;/b&gt; &amp; &quot;oars&quot;</span>',
    ),
  );
  assert.ok(!markup.includes("<b>"));
});

it("a disk with no day of its drive's writes has no row for the drive, and says why under the outline", () => {
  const account = read(told({ written: [] }));
  assert.ok(!rows(drawn(account)).some(([id]) => id === DRIVE));
  assert.equal(
    caveatOf(account, NOW),
    "The guard keeps each day's writes here once it has run a day.",
  );
  assert.equal(caveatOf(read(), NOW), "", "the day, counted, judged and named, has nothing to add");
});

it("a count that missed a night says how old it is under the outline, and a fresh one doesn't", () => {
  const nights = (ago: number): Account => read(told({ counted_at: NOW - ago * 86_400 }));
  assert.equal(caveatOf(nights(3), NOW), "Classes counted three nights ago.");
  assert.equal(
    caveatOf(nights(1.5), NOW),
    "",
    "a count a day and a half old has missed no night yet",
  );
  assert.equal(
    caveatOf(nights(1.5 + 1 / 86_400), NOW),
    "Classes counted one night ago.",
    "a second past a day and a half is a night missed",
  );
  assert.equal(
    caveatOf(
      read(told({ counted_at: NOW - 3 * 86_400, budgets: null, budgets_unread: true })),
      NOW,
    ),
    "What this machine holds the disk to couldn't be read, so nothing here is judged against it. <code>disk-guard account</code> in a terminal says why. Classes counted three nights ago.",
    "an old count is said after what can't be judged, each its own sentence",
  );
});

it("what keeps the Nix store is a row of its own where no class opens on it", () => {
  const classes = (theDay()["classes"] as { name: string }[]).filter(
    (each) => each.name !== "Nix store",
  );
  const markup = drawn(read(told({ classes })), [STORE]);
  assert.deepEqual(
    rows(markup)
      .map(([id]) => id)
      .slice(-2),
    [STORE, DRIVE],
    "after the fold and before the drive",
  );
  assert.equal(lineOf(markup, STORE), "The Nix store 81,204 paths, unpacked 121.3 GiB");
  assert.ok(markup.includes("No root keeps"));
});

it("a disk not yet counted stands as its rows, behind no fold, with the caveat under them", () => {
  // The guard reads what keeps the store with its count, so a disk never counted has none.
  const account = read(told({ classes: [], budgets: [], counted_at: null, store: null }));
  assert.deepEqual(
    rows(drawn(account)).map(([id, classes]) => [id, classes]),
    [
      [HOLD, "hold"],
      ["own", "cargo resting"],
      ["between", "cargo resting"],
      ["uncounted", "cargo resting"],
      [DRIVE, "drive"],
    ],
  );
  assert.equal(
    caveatOf(account, NOW),
    "The guard hasn't counted this disk's classes yet. It counts a Btrfs disk by night, once its machine declares classes.",
  );
  const off = read(
    told({
      btrfs: null,
      divided_bytes: theDay()["used_bytes"],
      classes: [],
      budgets: [],
      counted_at: null,
      shared_between_classes_bytes: 0,
      uncounted_bytes: theDay()["used_bytes"],
    }),
  );
  assert.equal(
    caveatOf(off, NOW),
    "The guard counts the classes of a Btrfs disk, and this disk isn't one, so its use isn't divided by class.",
    "a disk off Btrfs is promised no count",
  );
  assert.equal(lineOf(drawn(off), "uncounted"), "not counted no line set 659.4 GiB");
});

it("a disk whose budgets went unread, or with classes told no name, says so once under the outline", () => {
  assert.equal(
    caveatOf(read(told({ budgets: null, budgets_unread: true })), NOW),
    "What this machine holds the disk to couldn't be read, so nothing here is judged against it. <code>disk-guard account</code> in a terminal says why.",
  );
  const unnamed = read(told(nameless(["rest of home", "the yard's trees"])));
  assert.equal(
    caveatOf(unnamed, NOW),
    "Two classes are told with no name, because their names hold a slash, and three budgets with them, so they are judged against no line. <code>disk-guard account</code> in a terminal names them.",
  );
  const markup = drawn(unnamed, [], [WITHIN]);
  assert.equal(lineOf(markup, "class:#1"), "a class not named no line told 91.2 GiB");
});

it("the disks are places to go: each mount isolated, how full it is, and its digit after", () => {
  const root = read();
  const home = read(
    told({ key: "disk-account:/home", used_bytes: 1, free_bytes: 3, size_bytes: 4 }),
  );
  assert.equal(
    placesOf([root, home], home),
    '<a href="#disk=%2F"><bdi><code>/</code></bdi> <span class="figure">69.2%</span> <kbd>1</kbd></a>' +
      '<a href="#disk=%2Fhome" aria-current="page"><bdi><code>/home</code></bdi> <span class="figure">25.0%</span> <kbd>2</kbd></a>',
    "the one shown is marked as where the reader is, and no other",
  );
  assert.ok(!placesOf([root, home], undefined).includes("aria-current"), "none shown, none marked");
  // A mount is its owner's words: a volume's label may hold markup, or letters that run
  // the other way, so each is escaped and isolated where it is said.
  const label = read(told({ key: 'disk-account:/run/media/<b>"\u05D0' }));
  const place = placesOf([label], label);
  assert.ok(place.includes("<bdi><code>/run/media/&lt;b&gt;&quot;\u05D0</code></bdi>"));
  assert.ok(
    place.includes('href="#disk=%2Frun%2Fmedia%2F%3Cb%3E%22%D7%90"'),
    "its address is encoded",
  );
});

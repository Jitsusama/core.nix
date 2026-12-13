// What each row opens on: the hold on the whole disk, what is open, where
// your line is and how Btrfs counts it; a class on how far past its line
// it is as a meter, its folders as bars with no name, who makes it and its
// facts; the Nix store on each kind of root, with what no root keeps first;
// the swap files on their fullest days; and the drive on what it was
// written each day as bars, its rated life as a meter and what was swapped.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { logOf } from "../drive.ts";
import {
  BARS_MOST,
  classInside,
  driveInside,
  holdInside,
  keeperSaid,
  SHORTER,
  storeInside,
} from "../inside.ts";
import type { Account } from "../model.ts";
import { at, GIB, read, since, theDay, told } from "./day.ts";
import { NOW, row, withDrive, words } from "./drawn.ts";

const ROOM = { wide: 575, rem: 16 };

/** What a line says where it draws a share. */
const A_SHARE = /^<svg class="meter"/u;
/** The hold's line of a disk past your line: the diamond, where the line is set, and by how much. */
const PAST_YOUR_LINE =
  /<p class="kid worth"><span class="g"><svg class="dia".*?<span class="what">Past your line<\/span><span class="says">at 70%<\/span><span class="num">by 33\.0 GiB<\/span>/u;
/** What a line says where it draws a load past its line. */
const A_LOAD_PAST = /^<svg class="meter load".*class="over"/u;
/** A class's folders as the line worth a look. */
const FOLDERS_WORTH = /<p class="kid worth"><span class="g"><svg class="dia".*?Largest folder/u;
/** How far a share's meter is filled. */
const FILLED = /class="held" x="0" y="1" width="([\d.]+)"/u;
/** A share's meter filled to 11 parts in 100 of its 60. */
const A_TENTH = /class="held" x="0" y="1" width="6\.6"/u;

/** The day's record, read and counted at moments on this machine's clock. */
function day(more: { readonly [field: string]: unknown } = {}): Account {
  return read(told({ read_at: NOW - 60, counted_at: at("2026-12-09T23:32"), ...more }));
}

/** What the row `name` of `account` opens on, as the words a reader sees. */
function opened(account: Account, name: string): string {
  return words(classInside(row(account, name), account, NOW));
}

/** Each line inside an opened row, by its label: what it says and its figure. */
function lines(markup: string): Map<string, readonly [says: string, figure: string]> {
  const found = markup.matchAll(
    /<p class="kid[^"]*"><span class="g">.*?<\/span><span class="what">(.*?)<\/span><span class="says">(.*?)<\/span><span class="num">(.*?)<\/span><\/p>/gu,
  );
  return new Map([...found].map(([, what = "", says = "", figure = ""]) => [what, [says, figure]]));
}

/** Each label and its value among `markup`'s facts. */
function pairs(markup: string): readonly (readonly [string, string])[] {
  return [...markup.matchAll(/<dt>(.*?)<\/dt><dd>(.*?)<\/dd>/gu)].map(
    ([, label = "", value = ""]) => [label, words(value)],
  );
}

it("the hold opens on the hull, what is open, your line and how Btrfs counts it", () => {
  const drawn = holdInside(day(), true, { now: NOW, room: ROOM });
  assert.ok(drawn.startsWith('<div class="plate">'), "the hull comes first");
  const said = lines(drawn);
  assert.deepEqual([...said.keys()], ["Open", "To your line", "As Btrfs counts it"]);
  assert.equal(said.get("Open")?.[1], "293.5 GiB");
  assert.match(said.get("Open")?.[0] ?? "", A_SHARE, "what is open is drawn");
  assert.deepEqual(said.get("To your line"), ["at 70%", "7.6 GiB"]);
  assert.deepEqual(said.get("As Btrfs counts it"), [
    "data, metadata, and cut but empty",
    "671.7 GiB",
  ]);
  assert.deepEqual(pairs(drawn).slice(0, 4), [
    ["disk read", "14:04"],
    ["classes counted", "yesterday, 23:32"],
    ["the disk", "952.9 GiB"],
    ["the guard's budget", "233.0 GiB, over by 426.4 GiB"],
  ]);
  assert.ok(
    drawn.includes('233.0 GiB, <span class="past">over by 426.4 GiB</span>'),
    "what the disk is past the guard's budget by is gold, as anything past a line is",
  );
  assert.equal(pairs(drawn)[4]?.[0], "data stored");
  assert.equal(pairs(drawn).length, 10, "then each of the disk's own six lines");
  assert.ok(
    drawn.endsWith(
      '<p class="ways"><i>open in</i> <a href="../system/" data-way="m">your machines <kbd>m</kbd></a></p>',
    ),
    "and last the way out, wearing its key",
  );
  assert.ok(
    !holdInside(day(), false, { now: NOW, room: ROOM }).includes("ways"),
    "which only the row open deepest draws",
  );
});

it("a disk past your line says by how much in gold, and since when under its facts", () => {
  const used = 700 * GIB;
  const past = (theDay()["budgets"] as { on: string }[]).map((held) =>
    held.on === "healthy" ? { ...held, last_within: "2026-12-02", days_past_since: 7 } : held,
  );
  const account = day({ used_bytes: used, free_bytes: 952.9 * GIB - used, budgets: past });
  const drawn = holdInside(account, false, { now: NOW, room: ROOM });
  assert.match(drawn, PAST_YOUR_LINE);
  assert.ok(
    drawn.includes(
      '<p class="fact">Last within your line on 2 Dec UTC, and past it on each of the 7 days kept since.</p>',
    ),
  );
  const near = 667.03 * GIB;
  const atIt = day({ used_bytes: near, free_bytes: 952.9 * GIB - near });
  assert.deepEqual(
    lines(holdInside(atIt, false, { now: NOW, room: ROOM })).get("At your line"),
    ["at 70%", ""],
    "a disk at its line says so, with no figure of nothing",
  );
});

it("a disk off Btrfs has no row of how Btrfs counts it, and is promised no count", () => {
  const lines_ = (theDay()["budgets"] as { on: string }[]).filter(
    (each) => each.on === "healthy" || each.on === "used",
  );
  const account = day({
    btrfs: null,
    divided_bytes: theDay()["used_bytes"],
    counted_at: null,
    classes: [],
    budgets: lines_,
    shared_between_classes_bytes: 0,
    uncounted_bytes: theDay()["used_bytes"],
    lines: [{ name: "used", bytes: 1 }],
  });
  const drawn = holdInside(account, false, { now: NOW, room: ROOM });
  assert.deepEqual([...lines(drawn).keys()], ["Open", "To your line"]);
  assert.deepEqual(pairs(drawn), [
    ["disk read", "14:04"],
    ["classes", "not counted"],
    ["the disk", "952.9 GiB"],
    ["the guard's budget", "233.0 GiB, over by 426.4 GiB"],
  ]);
  const roomy = (theDay()["budgets"] as { on: string; budget_bytes: number }[]).map((held) =>
    held.on === "used" ? { ...held, budget_bytes: 700 * GIB } : held,
  );
  const within = holdInside(day({ budgets: roomy }), false, { now: NOW, room: ROOM });
  assert.deepEqual(
    pairs(within)[3],
    ["the guard's budget", "700.0 GiB"],
    "a disk within the guard's budget says the budget alone",
  );
  assert.ok(!within.includes('class="past"'), "and plain");
  assert.deepEqual(
    pairs(holdInside(day({ counted_at: null }), false, { now: NOW, room: ROOM }))[1],
    ["classes", "not yet counted"],
    "while a Btrfs disk's count is still to come",
  );
});

it("what has gone since the count is a row of the hold, and the count's notes a sentence", () => {
  const cleared = day(since(-40 * GIB));
  const said = lines(holdInside(cleared, false, { now: NOW, room: ROOM }));
  assert.deepEqual(said.get("Gone since the count"), [
    "the rows still hold it, until the next count",
    "40.0 GiB",
  ]);
  assert.ok(!lines(holdInside(day(), false, { now: NOW, room: ROOM })).has("Gone since the count"));
  const noted = holdInside(day({ count_notes: 2 }), false, { now: NOW, room: ROOM });
  assert.ok(
    noted.includes(
      '<p class="fact">The count had two notes on what this machine declares. <code>disk-guard account</code> in a terminal says them.</p>',
    ),
  );
});

it("a class past its line opens on how far past as a meter, who makes it, and its facts", () => {
  const account = day();
  const drawn = classInside(row(account, "rest of home"), account, NOW);
  const said = lines(drawn);
  assert.deepEqual([...said.keys()], ["Past its line", "Made by"]);
  assert.match(said.get("Past its line")?.[0] ?? "", A_LOAD_PAST);
  assert.equal(said.get("Past its line")?.[1], "by 79.2 GiB");
  assert.ok(drawn.startsWith('<p class="kid worth">'), "it is the one worth a look, in gold");
  assert.deepEqual(said.get("Made by"), ["the accounts", ""]);
  assert.deepEqual(pairs(drawn), [
    ["holds", "everything in a home that no other class names"],
    ["shares", "2.1 GiB more that something outside it holds too, counted as no class's own"],
    ["may hold", "12.0 GiB"],
    ["counted", "yesterday, 23:32"],
  ]);
});

it("a class's folders are bars to one scale and a size, never a name", () => {
  const account = day();
  const quests = classInside(row(account, "quests' scratch"), account, NOW);
  const [says, figure] = lines(quests).get("Largest folder") ?? ["", ""];
  assert.equal(figure, "3.1 GiB", "the largest folder's size is the row's figure");
  assert.equal([...says.matchAll(/<rect class="plain"/gu)].length, 14, "a bar a folder");
  assert.ok(says.endsWith('<span class="quiet">of 14</span>'), "and how many, said aside");
  assert.ok(!says.includes('class="gold"'), "none is past the 4 GiB each may hold");
  assert.deepEqual(pairs(quests).at(-2), ["each folder may hold", "4.0 GiB"]);

  const trees = classInside(row(account, "the yard's trees"), account, NOW);
  const [past, largest] = lines(trees).get("Largest folder") ?? ["", ""];
  assert.equal(
    [...past.matchAll(/<rect class="gold"/gu)].length,
    1,
    "the one past its line is gold",
  );
  assert.ok(past.endsWith('<span class="quiet">of 11, one past its line</span>'));
  assert.equal(largest, "1.3 GiB");
  assert.match(trees, FOLDERS_WORTH);
  assert.deepEqual(lines(trees).get("Under its line")?.[1], "by 409.6 MiB");
  assert.ok(
    !lines(opened(account, "rest of home")).has("Largest folder"),
    "a class of none has no such row",
  );
  // A second folder past the line each is held to, as the guard tells one: a budget on it.
  const budgets = theDay()["budgets"] as { on: string; class: string | null }[];
  const one = budgets.find((held) => held.on === "item" && held.class === "the yard's trees");
  const two = day({ budgets: [...budgets, { ...one, bytes: 1.2 * GIB }] });
  const [both] = lines(classInside(row(two, "the yard's trees"), two, NOW)).get(
    "Largest folder",
  ) ?? [""];
  assert.equal([...both.matchAll(/<rect class="gold"/gu)].length, 2, "each past it is gold");
  assert.ok(both.endsWith('<span class="quiet">of 11, two past their line</span>'));
});

it("a class of many folders draws its largest as bars, and says the rest by count and size", () => {
  const folders = Array.from({ length: 300 }, (_, nth) => ({ own_bytes: (300 - nth) * 2 ** 20 }));
  const classes = (theDay()["classes"] as { name: string }[]).map((each) =>
    each.name === "checkouts" ? { ...each, items: folders } : each,
  );
  const account = day({ classes });
  const [says, figure] = lines(classInside(row(account, "checkouts"), account, NOW)).get(
    "Largest folder",
  ) ?? ["", ""];
  assert.equal(figure, "300.0 MiB", "the largest folder's size is still the row's figure");
  assert.equal(BARS_MOST, 30, "a strip is no wider than the drive's thirty days");
  assert.equal(
    [...says.matchAll(/<rect class="plain"/gu)].length,
    BARS_MOST,
    "the largest are drawn, and no more however many the record tells",
  );
  // The 270 not drawn hold 270 + 269 + ... + 1 MiB, which is 36,585 MiB.
  assert.ok(
    says.endsWith(
      '<span class="quiet">the 30 largest of 300, and 270 more holding 35.7 GiB</span>',
    ),
    `the rest are said by how many and how much, not ${says.slice(-120)}`,
  );
  const few = Array.from({ length: 30 }, () => ({ own_bytes: 2 ** 20 }));
  const fits = day({
    classes: classes.map((each) => (each.name === "checkouts" ? { ...each, items: few } : each)),
  });
  assert.ok(
    classInside(row(fits, "checkouts"), fits, NOW).includes('<span class="quiet">of 30</span>'),
    "a class of no more than a strip holds is said as before",
  );
});

it("the Nix store opens on what keeps it: what no root keeps first, then each kind of root", () => {
  // Read at a moment on this machine's clock, as the count is.
  const store = { ...(theDay()["store"] as object), at: at("2026-12-09T23:41") };
  const account = day({ store });
  const drawn = classInside(row(account, "Nix store"), account, NOW);
  const said = lines(drawn);
  assert.deepEqual(
    [...said.keys()],
    [
      "No root keeps",
      "Systems to boot into",
      "Folders' shells",
      "Homes to go back to",
      "Builds still linked",
      "Other roots",
      "Running programs",
      "The system running",
      "Installed by hand",
      "Accounts' homes",
    ].map((name) => name.replace("'", "&#39;")),
    "the kinds by fewer words, the one keeping most alone first",
  );
  assert.ok(
    drawn.startsWith('<p class="kid"><span class="g"><svg class="mk"'),
    "what no root keeps is plain: it is kept a day on purpose, and no line is told for it",
  );
  assert.ok(!drawn.includes("worth"), "and nothing the store opens on is gold");
  assert.equal(said.get("No root keeps")?.[1], "9.8 GiB");
  assert.ok(said.get("No root keeps")?.[0].endsWith('<span class="quiet">6,512 paths</span>'));
  assert.equal(said.get("Systems to boot into")?.[1], "21.6 GiB");
  assert.ok(said.get("Accounts&#39; homes")?.[0].endsWith('<span class="quiet">1 root</span>'));
  // One scale for every row: the kind keeping most fills its meter, and the rest stand to it.
  const filled = (name: string): number => Number(FILLED.exec(said.get(name)?.[0] ?? "")?.[1]);
  assert.equal(filled("Systems to boot into"), 60);
  assert.equal(filled("No root keeps"), 27.2);
  assert.deepEqual(pairs(drawn), [
    ["unpacked", "121.3 GiB"],
    ["paths", "81,204"],
    ["a collection frees", "9.8 GiB at most"],
    ["kept by more than one kind", "55.7 GiB"],
    ["read", "yesterday, 23:41"],
  ]);
});

it("the Nix store past its line opens on how far past, as any class does, then on what keeps it", () => {
  const budgets = (
    theDay()["budgets"] as { on: string; class: string | null; budget_bytes: number }[]
  ).map((held) =>
    held.on === "class" && held.class === "Nix store" ? { ...held, budget_bytes: 60 * GIB } : held,
  );
  const account = day({ budgets });
  const drawn = classInside(row(account, "Nix store"), account, NOW);
  const said = lines(drawn);
  assert.deepEqual(
    [...said.keys()].slice(0, 3),
    ["Past its line", "No root keeps", "Systems to boot into"],
    "its line first, then what keeps the store",
  );
  assert.match(said.get("Past its line")?.[0] ?? "", A_LOAD_PAST, "the meter, its line ticked");
  assert.equal(said.get("Past its line")?.[1], "by 7.7 GiB");
  assert.ok(drawn.startsWith('<p class="kid worth">'), "it is the one worth a look, in gold");
  assert.equal([...drawn.matchAll(/class="kid worth"/gu)].length, 1, "and nothing else is");
  assert.deepEqual(
    pairs(drawn).slice(0, 2),
    [
      ["may hold", "60.0 GiB"],
      ["unpacked", "121.3 GiB"],
    ],
    "what it may hold is said before the store's own figures",
  );
  assert.equal([...drawn.matchAll(/<dl class="facts">/gu)].length, 1, "in the one list of them");
});

it("a kind of root is said by fewer words where the page has them, else as its machine says", () => {
  assert.equal(
    keeperSaid("systems to boot back into", "system generations"),
    "Systems to boot into",
  );
  assert.equal(keeperSaid("homes to go back to", "home generations"), "Homes to go back to");
  assert.equal(keeperSaid("", "running programs"), "Running programs");
  assert.equal(keeperSaid("", ""), "Roots their machine says nothing of");
  // A word every object answers to names no kind the page has fewer words for.
  assert.deepEqual(
    ["constructor", "toString", "__proto__", "hasOwnProperty"].map((whatFor) =>
      keeperSaid(whatFor, "a kind"),
    ),
    ["Constructor", "ToString", "__proto__", "HasOwnProperty"],
  );
});

it("each kind the page has fewer words for is one the day's machine declares, by that sentence", () => {
  // The day says each kind for what the machine's module declares it for, which a check
  // holds (disk-day-says-what-the-machine-declares), so a sentence reworded there fails
  // that check, and one the page still names by its old words fails here.
  const kinds = (theDay()["store"] as { kinds: { for?: string }[] }).kinds;
  const declared = new Set(kinds.map((kind) => kind.for));
  assert.ok(SHORTER.size > 0, "the page has fewer words for some kinds");
  for (const whatFor of SHORTER.keys()) {
    assert.ok(declared.has(whatFor), `no kind of the day's is for "${whatFor}"`);
  }
});

it("a store no root of which is unkept says nought of it, and one never read says so", () => {
  const store = { ...(theDay()["store"] as object), unrooted_bytes: 0, unrooted_paths: 0 };
  const kept = read(told({ store })).store;
  assert.ok(kept, "the store is read");
  const drawn = storeInside(kept, NOW);
  assert.equal(lines(drawn).get("No root keeps")?.[1], "0 B");
  const unread = day({ store: null });
  assert.ok(
    opened(unread, "Nix store").endsWith(
      "The guard reads what keeps the Nix store with the night's count, and has read none yet.",
    ),
    "its class then opens as any class does, with that said under its facts",
  );
});

it("the swap files open on their fullest days as bars, and what was written and held at the most", () => {
  const account = day();
  const drawn = classInside(row(account, "swap files"), account, NOW);
  const [says, figure] = lines(drawn).get("Fullest") ?? ["", ""];
  assert.equal(figure, "71.4 GiB");
  assert.equal([...says.matchAll(/<rect class="plain"/gu)].length, 7, "a bar a day kept");
  assert.ok(says.endsWith('<span class="quiet">on 8 Dec UTC</span>'));
  assert.deepEqual(lines(drawn).get("At its line")?.[1], "");
  assert.deepEqual(pairs(drawn).slice(0, 2), [
    ["the most written to the disk", "26.3 GiB, on 8 Dec UTC"],
    [
      "programs' memory at its most",
      "78.2 GiB, on 8 Dec UTC, which a hibernation has the swap file hold",
    ],
  ]);
});

it("a row that is no class says what it is", () => {
  const account = day();
  assert.equal(
    opened(account, "the filesystem's own"),
    "what it is What Btrfs keeps for itself. No file's size shows it, and no delete gives it back. " +
      "metadata 27.4 GiB stored, and 23.9 GiB its chunks hold empty, which only a balance hands back. " +
      "system 32.0 MiB of chunks.",
  );
  assert.ok(
    opened(account, "shared between classes").includes(
      "What more than one class holds, counted once.",
    ),
  );
  assert.ok(
    opened(account, "in no class").includes("What the count found of files under no class's root."),
  );
  const bare = (theDay()["classes"] as { name: string }[]).map((each) =>
    each.name === "caches" ? { name: each.name, own_bytes: GIB } : each,
  );
  assert.ok(
    opened(day({ classes: bare }), "caches").includes("A class its machine says nothing more of."),
  );
});

it("the drive opens on what it was written each day as bars, its rated life, and what was swapped", () => {
  const log = logOf(day().days, NOW);
  assert.ok(log, "the day keeps ten days of one drive");
  const drawn = driveInside(log);
  const said = lines(drawn);
  assert.deepEqual([...said.keys()], ["Written a day", "Rated life used", "Swapped out"]);
  const [written, aDay] = said.get("Written a day") ?? ["", ""];
  assert.equal(aDay, "1.7 TiB");
  assert.equal([...written.matchAll(/<rect class="plain"/gu)].length, 9, "a bar a day");
  assert.equal(
    [...written.matchAll(/<rect class="hollow"/gu)].length,
    1,
    "the newest, still open, hollow",
  );
  assert.ok(written.indexOf("hollow") > written.lastIndexOf("plain"), "and it is the last");
  assert.ok(written.endsWith('<span class="quiet">1 to 10 Dec UTC</span>'));
  assert.equal(said.get("Rated life used")?.[1], "11 in 100");
  assert.match(said.get("Rated life used")?.[0] ?? "", A_TENTH);
  assert.deepEqual(said.get("Swapped out"), ["on 10 Dec UTC", "111.8 GiB"]);
  assert.deepEqual(pairs(drawn), [
    ["written in all", "63.3 TiB, in 1,161 hours on"],
    ["the most in a day", "2.2 TiB, on 8 Dec UTC"],
    ["as the drive said", "10 Dec UTC"],
  ]);
});

it("a drive whose one day is still being written draws it hollow and says no mean", () => {
  const today = (theDay()["written"] as object[]).slice(-1);
  const log = logOf(day({ written: today }).days, NOW);
  assert.ok(log, "the first day the guard runs is a day of the log");
  const drawn = driveInside(log);
  const said = lines(drawn);
  assert.deepEqual([...said.keys()], ["Written", "Rated life used", "Swapped out"]);
  const [bar, figure] = said.get("Written") ?? ["", ""];
  assert.equal(figure, "661.2 GiB", "what it has been written that day");
  assert.deepEqual(
    [
      [...bar.matchAll(/<rect class="hollow"/gu)].length,
      [...bar.matchAll(/<rect class="plain"/gu)].length,
    ],
    [1, 0],
    "the day is still open, so its bar is hollow",
  );
  assert.ok(bar.endsWith('<span class="quiet">on 10 Dec UTC, the one day kept</span>'));
  assert.deepEqual(
    pairs(drawn).map(([label]) => label),
    ["written in all", "as the drive said"],
    "and no day is said as the most it was written in one",
  );
  const card = logOf(day({ written: withDrive("sda", 3 * GIB, ["2026-12-10"]) }).days, NOW);
  assert.ok(card, "a drive first seen today is a drive of the log");
  assert.ok(
    driveInside(card).includes(
      '<span class="quiet">written on 10 Dec UTC, the one day kept that held it</span>',
    ),
    "beside a drive kept longer, it is said by its name and its one day",
  );
});

it("two drives are each said by name, and what was swapped still once", () => {
  const log = logOf(day({ written: withDrive("sda", 10 * GIB) }).days, NOW);
  assert.ok(log, "a second drive on every day is a drive of the log");
  const drawn = driveInside(log);
  assert.equal([...drawn.matchAll(/<span class="code" translate="no">sda<\/span>/gu)].length, 1);
  assert.equal(
    [...drawn.matchAll(/<span class="code" translate="no">nvme0n1<\/span>/gu)].length,
    2,
  );
  assert.equal([...drawn.matchAll(/Swapped out/gu)].length, 1, "it is no one drive's");
  assert.deepEqual(
    pairs(drawn).map(([label]) => label),
    [
      "nvme0n1, written in all",
      "nvme0n1, the most in a day",
      "nvme0n1, as the drive said",
      "sda, the most in a day",
    ],
  );
});

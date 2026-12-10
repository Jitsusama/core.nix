// The hold as the disk's page draws it: each row stowed as a crate whose
// area is its share of the disk, and the drawing made of them, wide and
// narrow. The day drawn here is day.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { frameFor, HOLD, holdOf, stowed } from "../hold.ts";
import { GIB, read, since, theDay, told } from "./day.ts";

/** A hold as wide and as tall as the wide drawing's. */
const WIDE = 624;
const TALL = HOLD.tall;

/** The day's disk with `used` bytes in use. */
function using(used: number) {
  return read(told({ used_bytes: used, free_bytes: 952.9 * GIB - used }));
}

/** The load line's path, as the drawing writes it across a hold. */
const LOAD_LINE = /class="load-line" d="M[\d.]+ ([\d.]+)H/u;
/** The top of each crate's box, as the drawing writes it. */
const BOX_TOP = /<rect class="box" x="[\d.]+" y="([\d.]+)"/gu;

/** Where the load line is drawn across a wide hold, from its path. */
function lineAt(drawn: string): number {
  return Number(LOAD_LINE.exec(drawn)?.[1]);
}

/** Where the lower of the two lines of `name`'s label stands in a drawing, from its figure. */
function labelAt(drawn: string, name: string): number {
  const label = new RegExp(
    `y="([\\d.]+)">${name}</text><text class="note"[^>]* y="([\\d.]+)"`,
    "u",
  );
  return Number(label.exec(drawn)?.[2]);
}

/** Whether two measures agree to within a hundredth of a pixel. */
function near(one: number, other: number): boolean {
  return Math.abs(one - other) < 0.01;
}

it("each crate's area is its share of the disk, so the cargo is to scale", () => {
  const account = read();
  const crates = stowed(account, WIDE, TALL);
  const perByte = (WIDE * TALL) / account.size;
  const astray = crates.filter((crate) => !near(crate.wide * crate.tall, crate.holds * perByte));
  assert.deepEqual(astray, [], "every crate's area should be its bytes at the hold's scale");
  assert.equal(
    crates.length,
    account.cargo.filter((row) => row.holds > 0).length,
    "every row that holds anything should be a crate",
  );
});

it("the cargo stands from the keel up to where the disk's use is, inside the hold", () => {
  const account = read();
  const crates = stowed(account, WIDE, TALL);
  const top = Math.min(...crates.map((crate) => crate.y));
  assert.ok(
    near(top, TALL * (1 - account.used / account.size)),
    `the cargo's top should stand where the disk's use is, not at ${top}`,
  );
  const outside = crates.filter(
    (crate) =>
      crate.x < -0.01 || crate.x + crate.wide > WIDE + 0.01 || crate.y + crate.tall > TALL + 0.01,
  );
  assert.deepEqual(outside, [], "no crate should stand outside the hold");
});

it("once more has gone than the count knows, the cargo stands at the water and never over it", () => {
  const account = read(told(since(-100 * GIB)));
  const water = TALL * (1 - account.used / account.size);
  const crates = stowed(account, WIDE, TALL);
  const top = Math.min(...crates.map((crate) => crate.y));
  assert.ok(near(top, water), `the cargo's top should stand at the water, ${water}, not at ${top}`);
  const perByte = (WIDE * TALL) / account.size;
  const whole = crates.reduce((sum, crate) => sum + crate.wide * crate.tall, 0);
  assert.ok(
    near(whole, account.used * perByte),
    "the crates together should fill what the disk has in use, and no more",
  );
  const drawn = holdOf(account, 960, null);
  const tops = [...drawn.matchAll(BOX_TOP)].map((box) => Number(box[1]));
  const level = HOLD.over + water;
  assert.ok(
    tops.length === 20 && tops.every((y) => y >= level - 0.01),
    `no crate should be drawn over the water at ${level}, as one at ${Math.min(...tops)} is`,
  );
  assert.ok(
    drawn.includes('>100.0 GiB <tspan class="name">gone since the count</tspan>'),
    "the hold should say what has gone since the count",
  );
  assert.ok(
    !holdOf(read(), 960, null).includes("gone since"),
    "and say nothing of it while the count fits",
  );
});

it("the filesystem's own lies across the keel, and the largest class lowest over it", () => {
  const account = read();
  const [ballast, lowest] = stowed(account, WIDE, TALL);
  assert.deepEqual(
    [ballast?.ballast, ballast?.x, ballast && near(ballast.wide, WIDE)],
    [true, 0, true],
    "the ballast should span the hold at its foot",
  );
  assert.ok(
    ballast !== undefined && near(ballast.y + ballast.tall, TALL),
    "the ballast should rest on the keel",
  );
  assert.deepEqual(
    [lowest?.name, lowest && ballast && near(lowest.y + lowest.tall, ballast.y)],
    ["the yard's git store", true],
    "the class holding most should stand lowest, on the ballast",
  );
});

it("a crate says how much of it is past its own line, from nothing to all", () => {
  const account = read();
  const past = new Map(stowed(account, WIDE, TALL).map((crate) => [crate.name, crate.past]));
  assert.ok(near(past.get("rest of home") ?? 0, 79.2 / 91.2), "most of the rest of home is past");
  assert.equal(past.get("Nix store"), 0, "a class within its line has nothing past it");
  assert.equal(past.get("the filesystem's own"), 0, "what's held to no line has nothing past it");
});

it("the wide drawing says what's in the hold, what's open and Joel's line beside the hull", () => {
  const drawn = holdOf(read(), 960, null);
  for (const words of ["in the hold", "659.4 GiB", "293.5 GiB", "your line", "667.0 GiB · 70%"]) {
    assert.ok(drawn.includes(words), `the wide drawing should say ${words}`);
  }
  assert.ok(drawn.includes("the guard&#39;s budget"), "the guard's budget is said, quietly");
  assert.ok(drawn.includes('class="load-line"'), "Joel's line should be drawn across the hold");
  assert.equal(
    frameFor(960).narrow,
    false,
    "960 pixels is wide enough for figures beside the hull",
  );
});

it("the narrow drawing keeps Joel's line inside the hull and lets the other figures go", () => {
  const drawn = holdOf(read(), 358, null);
  assert.ok(drawn.includes("your line"), "the line keeps its name inside the open hold");
  assert.ok(
    !drawn.includes("in the hold"),
    "there's no room beside a narrow hull for the water's figure",
  );
  assert.ok(
    !drawn.includes("the guard&#39;s budget"),
    "the older mark keeps its tick and loses its words",
  );
  assert.ok(drawn.includes('class="old-line"'), "the older mark is still drawn");
  const frame = frameFor(358);
  assert.ok(
    frame.x - HOLD.skin >= 0 && frame.x + frame.wide + HOLD.skin <= 358,
    "the hull should stand inside the drawing at a phone's width",
  );
});

it("a crate's name is drawn only where it fits, and always as words", () => {
  const hostile = '<b onmouseover="x">Hull</b> & "oars"';
  const day = theDay();
  const classes = (day["classes"] as { name: string }[]).map((each) =>
    each.name === "swap files" ? { ...each, name: hostile } : each,
  );
  const drawn = holdOf(read(told({ classes })), 960, null);
  assert.ok(!drawn.includes("<b"), "a class's name should never be drawn as markup");
  assert.ok(drawn.includes("the yard&#39;s git store"), "a name that fits its crate is drawn");
  assert.ok(!drawn.includes(">package stores<"), "a crate too small for its name has none");
});

it("the crate of the row the keys are on is marked, and only it", () => {
  const drawn = holdOf(read(), 960, "class:Nix store");
  assert.equal(drawn.match(/class="crate on"/gu)?.length, 1, "one crate should be marked");
  assert.ok(
    drawn.includes('<g class="crate on" data-key="class:Nix store">'),
    "the marked crate should be the cursor's",
  );
});

it("a disk held to no line is drawn with none", () => {
  const unheld = holdOf(read(told({ budgets: null, budgets_unread: true })), 960, null);
  assert.ok(!unheld.includes("load-line"), "with no line read, none is drawn");
});

it("the line's figure stands over the line, and under it where the water would cross it there", () => {
  const under = holdOf(read(), 960, null);
  assert.ok(
    labelAt(under, "your line") < lineAt(under),
    "with the water under the line, its figure stands over it",
  );
  // At 700 GiB the water stands some eight pixels over the line, where its waves would
  // run through a figure set over the line.
  const just = holdOf(using(700 * GIB), 960, null);
  assert.ok(
    labelAt(just, "your line") - 16 > lineAt(just),
    `a disk just past its line should have both lines of the figure under the line at ${lineAt(just)}`,
  );
  const well = holdOf(using(900 * GIB), 960, null);
  assert.ok(
    labelAt(well, "your line") < lineAt(well),
    "with the water well over the line, its figure stands over the line again",
  );
});

it("the guard's budget gives its words up to the water's where they would meet", () => {
  assert.ok(
    holdOf(read(), 960, null).includes("the guard&#39;s budget"),
    "far from the water, the older mark is named",
  );
  // The guard's budget is 233 GiB, so at 240 GiB the water's own figure stands where
  // the mark's words would.
  const close = holdOf(using(240 * GIB), 960, null);
  assert.ok(!close.includes("the guard&#39;s budget"), "near the water, its words give way");
  assert.ok(close.includes('class="old-line"'), "while its mark is still drawn");
});

it("what's open is said in the open hold only while the hold has room for the words", () => {
  assert.ok(holdOf(using(800 * GIB), 960, null).includes(">open<"), "an open hold says so");
  assert.ok(
    !holdOf(using(940 * GIB), 960, null).includes(">open<"),
    "a hold with three pixels open has no room for the words",
  );
  assert.ok(
    !holdOf(using(800 * GIB), 358, null).includes(">open<"),
    "nor has a narrow hold, where the words stand under the deck, with thirty-seven",
  );
});

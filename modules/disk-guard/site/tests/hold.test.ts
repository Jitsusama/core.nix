// The hold as the disk's page draws it: each row stowed as a crate whose
// area is its share of the disk, and the drawing made of them, wide and
// narrow. The day drawn here is day.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { frameFor, HOLD, holdOf, stowed } from "../hold.ts";
import { GIB, read, theDay, told } from "./day.ts";

/** A hold as wide and as tall as the wide drawing's. */
const WIDE = 624;
const TALL = HOLD.tall;

/** Whether two measures agree to within a hundredth of a pixel. */
function near(one: number, other: number): boolean {
  return Math.abs(one - other) < 0.01;
}

it("each crate's area is its share of the disk, so the cargo is to scale", () => {
  const account = read();
  const crates = stowed(account.cargo, account.size, WIDE, TALL);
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
  const crates = stowed(account.cargo, account.size, WIDE, TALL);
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

it("the filesystem's own lies across the keel, and the largest class lowest over it", () => {
  const account = read();
  const [ballast, lowest] = stowed(account.cargo, account.size, WIDE, TALL);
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
  const past = new Map(
    stowed(account.cargo, account.size, WIDE, TALL).map((crate) => [crate.name, crate.past]),
  );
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

it("a disk held to no line is drawn with none, and one past its line keeps its figure clear", () => {
  const unheld = holdOf(read(told({ budgets: null, budgets_unread: "unread" })), 960, null);
  assert.ok(!unheld.includes("load-line"), "with no line read, none is drawn");
  const used = 700 * GIB;
  const past = holdOf(read(told({ used_bytes: used, free_bytes: 952.9 * GIB - used })), 960, null);
  assert.ok(past.includes("your line"), "a disk past its line still names the line");
});

// The marks: a class as its crate, its size what the class holds, a tick
// at its line and gold for what is past it; the hull as full as the disk
// is, with the ring where Joel's line is; the small crate of a row inside
// its line; the drive's slots; and the meters and bars a row opened draws
// its figures as. Gold is only ever what is past a line.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { bars, CRATE, crate, driveMark, hullMark, load, shareOf, small } from "../marks.ts";
import { largestOf } from "../outline.ts";
import { GIB, read, told } from "./day.ts";
import { row } from "./drawn.ts";

/** The hull's water standing 69.2% of the way from keel to rail. */
const WATER_AT_69 = /<path class="lit" d="M[\d.]+ 14\.0H/u;
/** The ring of your line, 70% of the way up. */
const RING_AT_70 = /<circle class="wall" cx="[\d.]+" cy="13\.7"/u;
/** A strip four places wide. */
const FOUR_WIDE = /viewBox="0 0 19\.2 18"/u;

/** Each `<tag class="kind" ...>` of `markup`, as its attributes by name. */
function shapes(markup: string, kind: string): readonly { readonly [name: string]: number }[] {
  const found = [
    ...markup.matchAll(new RegExp(`<(?:rect|path|circle) class="${kind}"([^>]*)/>`, "gu")),
  ];
  return found.map(([, attributes = ""]) =>
    Object.fromEntries(
      [...attributes.matchAll(/ (\w+)="([\d.-]+)"/gu)].map(([, name, value]) => [
        name,
        Number(value),
      ]),
    ),
  );
}

it("a crate is as large as what its class holds, against the most any row holds", () => {
  const account = read();
  const largest = largestOf(account);
  const side = (name: string): number | undefined =>
    shapes(crate(row(account, name), largest), "wall")[0]?.["width"];
  assert.equal(
    side("the yard's git store"),
    CRATE.most,
    "the row holding most is the largest crate",
  );
  assert.equal(side("rest of home"), 30.3, "its side is by the root of its share, so its area is");
  assert.equal(side("the yard's trees"), CRATE.least, "and none is drawn smaller than the least");
  const [box] = shapes(crate(row(account, "rest of home"), largest), "wall");
  assert.deepEqual([box?.["width"], box?.["height"]], [30.3, 30.3], "a crate is square");
});

it("a crate past its line is gold over a tick at that line, and cream under it", () => {
  const account = read();
  const drawn = crate(row(account, "rest of home"), largestOf(account));
  const [wall] = shapes(drawn, "wall");
  const [over] = shapes(drawn, "over");
  const [lit] = shapes(drawn, "lit");
  assert.ok(wall && over && lit, "it has its box, what is past its line and what is within it");
  // It holds 91.2 GiB and may hold 12: the line is 12 parts of 91.2 up the crate.
  const line = (30.3 * 12) / 91.2;
  assert.ok(Math.abs((lit["height"] ?? 0) - line) < 0.1, "cream reaches as far as the line");
  assert.ok(Math.abs((over["height"] ?? 0) - (30.3 - line)) < 0.1, "and gold is all over it");
  assert.equal(over["y"], wall["y"], "the gold stands at the crate's top");
  // The tick each side stands where the cream ends: at the line.
  const tick = lit["y"]?.toFixed(1);
  assert.match(drawn, new RegExp(`M[\\d.]+ ${tick}h4M[\\d.]+ ${tick}h4`, "u"));
});

it("a crate within its line has no gold, is filled as far as it holds, and ticks its line over that", () => {
  const account = read();
  const trees = row(account, "the yard's trees");
  const drawn = crate(trees, largestOf(account));
  assert.deepEqual(shapes(drawn, "over"), [], "a folder past its line is no gold on its class");
  const [wall] = shapes(drawn, "wall");
  const [lit] = shapes(drawn, "lit");
  assert.ok((lit?.["height"] ?? 0) < (wall?.["height"] ?? 0), "it holds less than it may");
  assert.match(
    drawn,
    new RegExp(`M[\\d.]+ ${wall?.["y"]?.toFixed(1)}h4`, "u"),
    "its line is its top",
  );
  const unheld = crate({ ...trees, may: null, over: 0 }, largestOf(account));
  assert.ok(!unheld.includes("h4"), "a class held to no line ticks none");
});

it("the hull stands as full as the disk is, its ring at your line, gold only once past it", () => {
  const within = hullMark(read());
  assert.deepEqual(shapes(within, "over"), [], "a disk under its line shows no gold");
  // 69.2% full: the water stands that far up the 39 units from keel to rail.
  assert.match(within, WATER_AT_69);
  assert.match(within, RING_AT_70, "the ring is at 70%");
  const used = 800 * GIB;
  const past = hullMark(read(told({ used_bytes: used, free_bytes: 952.9 * GIB - used })));
  assert.equal(shapes(past, "over").length, 1, "what stands over the line is gold");
  const unheld = hullMark(read(told({ budgets: [] })));
  assert.ok(!unheld.includes("<circle"), "a disk held to no line carries no ring");
});

it("the small crate of a row inside its line is filled as far as its line, its box the line", () => {
  const account = read();
  const [held] = shapes(small(row(account, "Nix store")), "held");
  // 67.7 of the 72 GiB it may hold, of a box 11 tall.
  assert.equal(held?.["height"], 10.3);
  assert.ok(small(row(account, "Nix store")).includes('class="edge"'));
  const own = small(row(account, "the filesystem's own"));
  assert.equal(shapes(own, "held")[0]?.["height"], 11, "a row held to no line is its cargo, whole");
  assert.ok(!own.includes("edge"), "with no box round it: the box is a line, and it has none");
});

it("the drive lights as many of its slots as its rated life is used, one at the least", () => {
  const lit = (percent: number | null): number =>
    [...driveMark(percent).matchAll(/class="lit busy"/gu)].length;
  assert.deepEqual([null, 0, 1, 11, 50, 100, 140].map(lit), [0, 0, 1, 1, 5, 9, 9]);
});

it("a load is cream as far as its line, ticked there, and gold past it", () => {
  const past = load(91.2, 12);
  const [over] = shapes(past, "over");
  const [held] = shapes(past, "held");
  assert.ok(over && held, "past its line it has both");
  assert.equal(over["x"], held["width"], "the gold starts where the cream ends, at the line");
  assert.match(
    past,
    new RegExp(`<path class="tick" d="M${held["width"]?.toFixed(1)} 0v10"/>`, "u"),
  );
  assert.deepEqual(shapes(load(4, 12), "over"), [], "within its line there is no gold");
  assert.deepEqual(shapes(load(12, 12), "over"), [], "nor at it");
});

it("a share fills its meter that far, and never past it", () => {
  const filled = (part: number, whole: number): number | undefined =>
    shapes(shareOf(part, whole), "held")[0]?.["width"];
  assert.deepEqual([filled(1, 4), filled(9, 4), filled(1, 0)], [15, 60, 0]);
});

it("bars stand to one scale, a missing one keeping its place, the odd one gold or hollow", () => {
  const strip = bars([
    { size: 4 },
    { size: undefined },
    { size: 2, drawn: "gold" },
    { size: 1, drawn: "hollow" },
  ]);
  assert.deepEqual(
    shapes(strip, "plain").map((bar) => [bar["x"], bar["height"]]),
    [[0.7, 18]],
    "the largest takes the strip's height",
  );
  assert.deepEqual(
    [shapes(strip, "gold")[0]?.["x"], shapes(strip, "gold")[0]?.["height"]],
    [10.3, 9],
    "the third stands in the third place, half as tall",
  );
  assert.equal(shapes(strip, "hollow")[0]?.["height"], 4.5);
  assert.match(strip, FOUR_WIDE, "four places wide, whichever are filled");
  assert.ok(shapes(bars([{ size: 1000 }, { size: 1 }]), "plain")[1]?.["height"] === 1.2);
});

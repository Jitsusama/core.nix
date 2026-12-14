// What a hair is held to: the leader from a mark to a name stood off it is
// short, and crosses nothing that is said. On a real fleet at 1024 by 700
// hairs of 350 to 450 px ran from marks at the web's edge across the whole
// web, through the words of other names and over each other, since only a
// name's box was ever judged and never its hair.
// Each rule is held here on a small ground made for it, through the same
// doors the page places names by (said.ts), and judged by plain geometry
// (ground.ts); fleet-names.test.ts holds them all on a fleet.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Run } from "../lines.ts";
import { cursorClear, givingWay, type Named, place, placedCuts } from "../said.ts";
import { offOrder, shapeOf } from "../spots.ts";
import {
  among,
  between,
  farFrom,
  HAIR_MOST,
  hairFaults,
  longOf,
  naming,
  PHONE,
  pierces,
} from "./ground.ts";

/** Heavy lines down the window from `left` to `right` across, 40 px apart, between `top` and `foot`. */
const lines = (left: number, right: number, top = 200, foot = 800): Run[] =>
  Array.from({ length: (right - left) / 40 + 1 }, (_, at): Run => {
    const x = left + at * 40;
    return [x, top, x, foot];
  });

/** A knot of lines round a mark at (700, 500): no spot by the mark is clear, and one 80 px off is. */
const knot = lines(620, 780);
/** A middle between 400 and 600 down only: the nearest clear ground is over it and under it. */
const band = lines(500, 900, 400, 600);
/** The same middle down to the window's foot: the only clear ground near is over it. */
const shelf = lines(500, 900, 400, 900);

/** A name that needs him, 100 px wide, for the mark in the knot. */
const needing = naming("A", [700, 500], { ringed: true });

/** A name that stands, as the placing answers one: its box, and its hair where `lead` gives one. */
const standing = (id: string, box: Named["box"], lead?: Named["lead"]): Named =>
  lead === undefined
    ? { id, x: box.x0, y: box.y1 - 4, box, spot: 0 }
    : { id, x: box.x0, y: box.y1 - 4, box, spot: 24, lead };

/** How far the mark at (`x`, `y`) is from `box` at its nearest. */
const farOf = ([x, y]: readonly [number, number], box: Named["box"]): number =>
  Math.hypot(Math.max(box.x0 - x, 0, x - box.x1), Math.max(box.y0 - y, 0, y - box.y1));

it("gives no hair past the longest a hair runs, and lays a name by its mark where the nearest clear place is further", () => {
  const named = place(needing, among({ lines: knot }), []);
  assert.ok(named?.lead, "a clear place 80 px off its mark is taken, on a hair");
  assert.ok(longOf(named.lead) <= HAIR_MOST, `its hair runs ${longOf(named.lead)} px`);
  const far = farOf(needing.at, named.box);
  assert.ok(far <= HAIR_MOST, `its name stands ${far} px from its mark's middle`);
  // The same knot two lines wider each side: the nearest clear place is 122 px off.
  const wider = place(needing, among({ lines: lines(580, 820) }), []);
  assert.deepEqual(
    [wider?.lead, (wider?.spot ?? 24) < 24],
    [undefined, true],
    "a place past a hair's reach is not taken: one that needs him is laid by its mark",
  );
  const quiet = place({ ...needing, ringed: false }, among({ lines: lines(580, 820) }), []);
  assert.equal(quiet, undefined, "and a quiet name is not said");
  const own = cursorClear({ ...needing, here: true }, among({ lines: lines(580, 820) }), []);
  assert.equal(own.beside, undefined, "nor by the name the keys are on");
});

it("lays no name's box over a hair already placed", () => {
  // A hair straight down the open ground right of a mark, where that mark's name would start.
  const hair: Named["lead"] = [
    [650, 470],
    [650, 530],
  ];
  const placed = [standing("P", { x0: 640, y0: 540, x1: 740, y1: 559 }, hair)];
  const named = place(naming("B", [590, 500]), among(), placed);
  assert.ok(named, "a quiet name beside it is still said");
  assert.deepEqual(hairFaults([...placed, named]), [], "clear of the hair");
  assert.notEqual(
    named.spot,
    0,
    "so not at the first spot, right of its mark, where the hair runs",
  );
  const mine = cursorClear(naming("B", [590, 500], { here: true }), among(), placed);
  assert.ok(mine.beside, "the keys' own name finds a place beside it too");
  assert.deepEqual(hairFaults([...placed, mine.beside]), [], "clear of the hair");
});

it("runs no hair through a name already placed", () => {
  // The only clear ground near is straight up; a name stands in the way, from well left of
  // the mark to a line's room short of 6 px past its middle, so a hair must lean right to pass.
  const placed = [standing("C", { x0: 587, y0: 440, x1: 687, y1: 459 })];
  const named = place(needing, among({ lines: shelf }), placed);
  assert.ok(named?.lead, "it is said, on a hair");
  assert.ok(named.box.y1 < 400, "over the middle");
  assert.deepEqual(hairFaults([...placed, named]), [], "that runs through neither name");
});

it("lets no two hairs cross or touch", () => {
  // A hair lies across the way up from the mark and another across the way down, each
  // ending just right of the mark's middle.
  const placed = [
    standing("P", { x0: 763, y0: 440, x1: 863, y1: 459 }, [
      [692, 450],
      [760, 450],
    ]),
    standing("Q", { x0: 763, y0: 541, x1: 863, y1: 560 }, [
      [692, 550],
      [760, 550],
    ]),
  ];
  const named = place(needing, among({ lines: band }), placed);
  assert.ok(named?.lead, "it is said, on a hair");
  for (const other of placed) {
    const near = between(named.lead, other.lead ?? named.lead);
    assert.ok(near >= 4, `its hair comes ${near} px from the hair to ${other.id}`);
  }
  assert.deepEqual(hairFaults([...placed, named]), []);
});

it("passes a hair over no mark but its own", () => {
  // A mark stands in the knot either side of the name's own, on the straight way out.
  const marks = [
    { at: [700, 500] as const, r: 5 },
    { at: [660, 500] as const, r: 4 },
    { at: [740, 500] as const, r: 4 },
  ];
  const named = place(needing, among({ lines: knot, marks }), []);
  assert.ok(named?.lead, "it is said, on a hair");
  for (const { at, r } of marks.slice(1)) {
    const off = farFrom(at, named.lead);
    assert.ok(off > r + 5, `its hair passes ${off} px from the middle of a mark of ${r} px`);
  }
});

it("runs no hair through the corner the head keeps, nor through an opened cell's outline", () => {
  // The only clear ground left of the knot lies past an outline 20 px wide, and right of it
  // past a corner of the head's.
  const room = { x0: 590, y0: 300, x1: 610, y1: 700 };
  const head = [{ x0: -120, y0: -120, x1: 800, y1: 480 }];
  const named = place(needing, among({ lines: knot, room, head }), []);
  for (const shut of [room, head[0]]) {
    const through =
      named?.lead !== undefined && shut !== undefined && pierces(named.lead, shut) === true;
    assert.equal(through, false, `its hair runs through ${JSON.stringify(shut)}`);
  }
  const mine = cursorClear({ ...needing, here: true }, among({ lines: knot, room }), []);
  const crossed = mine.beside?.lead !== undefined && pierces(mine.beside.lead, room);
  assert.equal(crossed, false, "nor the hair to the name the keys are on");
});

it("takes a shorter cut by the mark before a longer one on a hair", () => {
  // A line 60 px left of the mark and one 90 px right: the long cut fits by the mark
  // nowhere and stands clear 94 px off; the short one fits right beside the mark.
  const two: Run[] = [
    [640, 300, 640, 700],
    [790, 300, 790, 700],
  ];
  const long = naming("A", [700, 500], { ringed: true, width: 200 });
  const short = { ...long, width: 60 };
  assert.ok(place(long, among({ lines: two }), [])?.lead, "alone, the long cut takes a hair");
  const [named] = placedCuts([[long, short]], among({ lines: two }));
  assert.ok(named, "it is said");
  assert.deepEqual([named.cut, named.lead, named.spot], [1, undefined, 0], "short, by its mark");
});

it("gives a quiet name no hair, though it kept a place off its mark, but one that came closer with him, nor any name on a phone", () => {
  const named = place(needing, among({ lines: knot }), []);
  assert.ok(named?.lead && named.spot >= 24, "one that needs him stands off its mark");
  // It is answered and is one of the busiest still: asked for quietly, with the place it kept.
  const quiet = place({ ...needing, ringed: false }, among({ lines: knot }), [], named.spot);
  assert.equal(quiet, undefined, "a quiet name with no clear spot by its mark is not said");
  // One that stood as he came closer, or any at the closest view, may stand off its mark.
  const led = place({ ...needing, ringed: false, led: true }, among({ lines: knot }), []);
  assert.ok(led?.lead, "a quiet name that is led stands on a hair, as one that needs him does");
  assert.ok(longOf(led.lead) <= HAIR_MOST, `its hair runs ${longOf(led.lead)} px`);
  assert.equal(
    place({ ...needing, ringed: false, led: true }, among({ lines: lines(580, 820) }), []),
    undefined,
    "and where no hair reaches a clear place it is left out, being none that must be said",
  );
  const must = { ...needing, ringed: false, led: true, must: true };
  const kept = place(must, among({ lines: lines(580, 820) }), []);
  assert.deepEqual(
    [kept?.lead, (kept?.spot ?? 24) < 24],
    [undefined, true],
    "one that stood as he came closer is laid by its mark sooner than go",
  );
  const small = lines(100, 300, 300, 700);
  const phone = place(
    naming("A", [195, 500], { ringed: true }),
    among({ lines: small, frame: PHONE }),
    [],
  );
  assert.deepEqual(
    [phone?.lead, (phone?.spot ?? 24) < 24],
    [undefined, true],
    "a phone stands no name off its mark: one that needs him is laid by it",
  );
  const own = cursorClear(
    naming("A", [195, 500], { here: true }),
    among({ lines: small, frame: PHONE }),
    [],
  );
  assert.equal(own.beside, undefined, "nor the name the keys are on");
});

it("keeps a place off its mark only while no spot by the mark is clear, and then comes home", () => {
  const first = place(needing, among({ lines: knot }), []);
  assert.ok(first?.lead);
  // The next nearest clear place, taken while a name stands in the nearest.
  const second = place(needing, among({ lines: knot }), [first]);
  assert.ok(second?.lead && second.spot !== first.spot, "a second clear place off the mark");
  const kept = place(needing, among({ lines: knot }), [], second.spot);
  assert.equal(kept?.spot, second.spot, "the place it kept is taken again, though one is nearer");
  const home = place(needing, among(), [], second.spot);
  assert.ok(home, "with the knot gone it is said");
  assert.deepEqual([home.lead, home.spot], [undefined, 0], "by its mark, its hair let go");
});

it("stands the cursor's name clear of the hairs that stand, and has a name it would cross give way", () => {
  // A name stands up and to the right, on a hair that runs through where the cursor's name
  // would start, right of its mark.
  const led = standing("P", { x0: 820, y0: 452, x1: 920, y1: 471 }, [
    [715, 496],
    [817, 468],
  ]);
  const own = naming("A", [700, 500], { here: true });
  const { beside, over } = cursorClear(own, among(), [led]);
  assert.ok(beside && over);
  assert.deepEqual(hairFaults([led, beside]), [], "beside it, its box is on no hair");
  assert.deepEqual(hairFaults([led, over]).length > 0, true, "the nearest clear of the web is");
  assert.deepEqual([...givingWay(over, [led], "A")], ["P"], "so that name gives way to it");
  assert.deepEqual([...givingWay(beside, [led], "A")], [], "and stands where it is beside it");
});

it("tries a few hundred places off a mark at the most, and holds no more than a few dozen orders of them", () => {
  // The widest box a name takes: the cursor's whole, with its sprig and its line of facts.
  const widest = shapeOf(naming("A", [0, 0], { here: true, width: 730, sub: 300 }), false);
  const places = offOrder(widest).length;
  assert.ok(places > 0 && places <= 600, `the widest name is tried at ${places} places`);
  const typical = offOrder(shapeOf(naming("A", [0, 0], { ringed: true, width: 280 }), false));
  assert.ok(typical.length <= 300, `a name at rest is tried at ${typical.length} places`);
  assert.equal(
    offOrder(shapeOf(naming("A", [0, 0], { ringed: true, width: 280 }), false)),
    typical,
    "an order just made is held",
  );
  // Sixty more sizes of box are asked for, thirty widths round a small mark and a large.
  for (let size = 0; size < 60; size += 1) {
    const sized = { ringed: true, width: 40 + (size % 30) * 24, r: size < 30 ? 5 : 20 };
    offOrder(shapeOf(naming("A", [0, 0], sized), false));
  }
  const again = offOrder(shapeOf(naming("A", [0, 0], { ringed: true, width: 280 }), false));
  assert.notEqual(again, typical, "an order asked for long ago was let go");
  assert.deepEqual(again, typical, "and is the same order made again");
});

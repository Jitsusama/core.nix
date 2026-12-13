// The rooms a name keeps, and the names that come closer with him: a line's
// room from every other name, across and down, so two never read as one
// name's two lines nor as one line; its start by no mark but its own,
// since a name is read as the mark's it starts beside; and
// a quiet name that stood as he came closer kept while its mark is in
// view, though the view's share no longer reaches it.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Run } from "../lines.ts";
import { chosen, cursorClear, type Named, place, placedCuts } from "../said.ts";
import type { Naming } from "../spots.ts";
import { webOf } from "../web.ts";
import { among, DESK, naming } from "./ground.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** Each of `namings` placed in open ground at a desk, as names of one cut each. */
const placedAll = (namings: readonly Naming[]) =>
  placedCuts(
    namings.map((each) => [each]),
    among({ frame: DESK }),
  );

/** A line's room, in px: as tall as a name stands, and how far two names keep apart. */
const LINE = 19;

/** Whether two boxes stand a line's room apart, across or down. */
const apart = (one: Named["box"], other: Named["box"]): boolean =>
  one.x1 + LINE <= other.x0 ||
  other.x1 + LINE <= one.x0 ||
  one.y1 + LINE <= other.y0 ||
  other.y1 + LINE <= one.y0;

// The share is of the marks in view, which are fewer the closer the view: a name that stood
// two steps in was not among the next view's share, and went as he came closer to read it.
it("keeps a quiet name that came closer with him while its mark is in view, in its place among the busiest", () => {
  const within = new Set([...web.marks.keys()].filter((_, at) => at % 3 === 0));
  const plain = chosen(web, false, null, { z: 2.25, within });
  const quiet = [...within].filter(
    (id) => web.marks.get(id)?.cell && !plain.urgent.includes(id) && !plain.minor.includes(id),
  );
  const [came, gone] = [quiet[0], [...web.marks.keys()].find((id) => !within.has(id))];
  assert.ok(came !== undefined && gone !== undefined);
  const kept = chosen(web, false, null, {
    z: 2.25,
    within,
    came: [came, gone, plain.urgent[0] ?? ""],
  });
  assert.deepEqual(kept.urgent, plain.urgent, "one that needs him is named once, as it was");
  assert.deepEqual(
    kept.minor.filter((id) => !plain.minor.includes(id)),
    [came],
    "the one in view is named still, and the one out of it is not",
  );
  const degrees = kept.minor.map((id) => web.marks.get(id)?.degree ?? 0);
  assert.deepEqual(
    degrees,
    [...degrees].sort((one, other) => other - one),
    "the busiest first, so it is placed after those that talk with more",
  );
});

// On his fleet a name stood 12 px right of a mark that was not its own, and ended at the
// one that was: it read as the first mark's. The keys' own, on a hair, stood under another's.
it("starts no name by a mark that is not its own, though its box lies clear of that mark", () => {
  const own = { at: [700, 500], r: 5 } as const;
  // Over where a name right of its mark starts, 6 px clear of its box: by its first letters.
  const by = { at: [716, 478], r: 4 } as const;
  const lone = place(naming("A", own.at), among({ marks: [own] }), []);
  assert.equal(lone?.spot, 0, "alone, a name stands right of its mark");
  const named = place(naming("A", own.at), among({ marks: [own, by] }), []);
  assert.ok(named, "it is still said");
  assert.notEqual(named.spot, 0, "but not where it would start by the other mark");
  const from = Math.hypot(
    Math.max(named.box.x0 - by.at[0], 0, by.at[0] - (named.box.x0 + 16)),
    Math.max(named.box.y0 - by.at[1], 0, by.at[1] - named.box.y1),
  );
  assert.ok(from - by.r >= 16, `its start stands ${from - by.r} px from the other mark`);
  const far = { at: [800, 478], r: 4 } as const;
  assert.equal(
    place(naming("A", own.at), among({ marks: [own, far] }), [])?.spot,
    0,
    "a mark over its end is none of its start's",
  );
  // The keys' own starts where its sprig does, and by no mark that talks; by a faint one it
  // may, as it may lie over one, open ground being where a long name finds room.
  const beside = { at: [712, 480], r: 3 } as const;
  const keys = naming("A", own.at, { here: true });
  assert.equal(cursorClear(keys, among({ marks: [own] }), []).over?.spot, 0);
  const mine = cursorClear(keys, among({ marks: [own, beside] }), []).over;
  assert.ok(mine && mine.spot !== 0, "the keys' own starts by no other mark that talks");
  assert.equal(
    cursorClear(keys, among({ marks: [own], faint: [beside] }), []).over?.spot,
    0,
    "and may start by a faint one",
  );
});

// Two names of his fleet stood one under the other, 3 px apart, and read as one name on two
// lines under the upper mark; two in a row, 6 px apart, read as one line.
it("keeps a line's room between two names, across and down, or says one of them elsewhere", () => {
  const stacked = placedAll([naming("A", [700, 500]), naming("B", [700, 524])]);
  assert.equal(stacked.length, 2, "two marks 24 px apart, one over the other, are both named");
  const [upper, lower] = stacked;
  assert.ok(upper && lower && apart(upper.box, lower.box), "a line's room apart");
  assert.notEqual(lower.spot, 0, "so the lower is not right of its mark, under the upper's name");
  // Two marks in a row, the second 18 px past the first's name: its own would follow in line.
  const row = placedAll([naming("A", [700, 500]), naming("B", [818, 500])]);
  const [first, second] = row;
  assert.ok(first && second && apart(first.box, second.box), "a line's room apart in a row too");
  // Hemmed in, with no place a line's room off the first: the second goes.
  const walls: Run[] = [
    [560, 520, 1100, 520],
    [560, 478, 1100, 478],
  ];
  const hemmed = placedCuts(
    [[naming("A", [700, 500])], [naming("B", [800, 500])]],
    among({ lines: walls }),
  );
  assert.deepEqual(
    hemmed.map((each) => each.id),
    ["A"],
    "between two lines, where it would stand 6 px after the first at the furthest, it is not said",
  );
});

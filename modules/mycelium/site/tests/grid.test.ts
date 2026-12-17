// The grid a name's places ask of what lies near them: whatever a box would
// find by asking every mark and every line, it finds by asking the grid.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { type Corners, CELL, type Near, type Round, roundsNear, runsNear } from "../grid.ts";
import { type Run, stretchIn } from "../lines.ts";

/** A sequence of numbers the same at every run, so a failure reads the same again. */
const seeded = (seed: number): (() => number) => {
  let at = seed;
  return () => {
    at = (at * 1_103_515_245 + 12_345) % 2_147_483_648;
    return at / 2_147_483_648;
  };
};

const next = seeded(17);
const marks: Round[] = Array.from({ length: 400 }, () => ({
  at: [next() * 1400, next() * 900] as const,
  r: 2 + next() * 20,
}));
const lines: Run[] = Array.from(
  { length: 400 },
  (): Run => [next() * 1400, next() * 900, next() * 1400, next() * 900],
);
const boxes: Corners[] = Array.from({ length: 300 }, () => {
  const [x, y] = [next() * 1400, next() * 900];
  return { x0: x, y0: y, x1: x + next() * 200, y1: y + 14 + next() * 10 };
});

/** Everything `near` gives for `box`, in the order of `all`, each as many times as given. */
const given = <T>(near: Near<T>, all: readonly T[], box: Corners, pad: number): T[] => {
  const found: T[] = [];
  near(box, pad, (item) => {
    found.push(item);
    return false;
  });
  return found.sort((one, other) => all.indexOf(one) - all.indexOf(other));
};

/** Whether a round thing reaches within `pad` of `box`. */
const reaches = ({ at: [x, y], r }: Round, box: Corners, pad: number): boolean =>
  x + r + pad > box.x0 && x - r - pad < box.x1 && y + r + pad > box.y0 && y - r - pad < box.y1;

/** Whether a run passes within `pad` of `box`. */
const passes = (run: Run, box: Corners, pad: number): boolean =>
  stretchIn(run, [box.x0 - pad, box.y0 - pad, box.x1 + pad, box.y1 + pad]) !== undefined;

it("gives each mark that reaches a box, as asking every mark would", () => {
  const near = roundsNear(marks);
  for (const box of boxes) {
    const found = given(near, marks, box, 9);
    const whole = marks.filter((mark) => reaches(mark, box, 9));
    assert.deepEqual(
      found.filter((mark) => reaches(mark, box, 9)),
      whole,
      "every mark reaching the box should be given, once",
    );
  }
});

it("gives each line that passes a box, as asking every line would", () => {
  const near = runsNear(lines);
  for (const box of boxes) {
    const found = given(near, lines, box, 2);
    const whole = lines.filter((run) => passes(run, box, 2));
    assert.deepEqual(
      found.filter((run) => passes(run, box, 2)),
      whole,
      "every line passing the box should be given, once",
    );
  }
});

it("gives a level line, an upright one and a point of one where they lie", () => {
  const plain: Run[] = [
    [0, 100, 1000, 100],
    [500, 0, 500, 800],
    [300, 300, 300, 300],
  ];
  const near = runsNear(plain);
  const at = (x0: number, y0: number, x1: number, y1: number): Run[] =>
    given(near, plain, { x0, y0, x1, y1 }, 0);
  assert.deepEqual(at(900, 95, 950, 105), [plain[0]], "the level one");
  assert.deepEqual(at(495, 700, 505, 710), [plain[1]], "the upright one");
  assert.deepEqual(at(299, 299, 301, 301), [plain[2]], "the point");
});

it("stops at the first thing that answers", () => {
  let asked = 0;
  const stopped = roundsNear(marks)({ x0: 0, y0: 0, x1: 1400, y1: 900 }, 0, () => {
    asked += 1;
    return true;
  });
  assert.ok(stopped, "one that answers should be said");
  assert.equal(asked, 1, "none past it should be asked");
});

it("gives a name's box few of a busy map's short lines", () => {
  // Ties run mostly between neighbours, so most lines are short.
  const short = Array.from({ length: 2000 }, (): Run => {
    const [x, y] = [next() * 1400, next() * 900];
    return [x, y, x + (next() - 0.5) * 160, y + (next() - 0.5) * 160];
  });
  const found = given(runsNear(short), short, { x0: 600, y0: 400, x1: 600 + CELL * 4, y1: 418 }, 2);
  assert.ok(found.length < short.length / 20, `a box should ask few lines, asked ${found.length}`);
});

it("lays one grid for a list asked again, and another for a list drawn again", () => {
  assert.equal(roundsNear(marks), roundsNear(marks), "the same list should be given its grid");
  assert.notEqual(roundsNear(marks), roundsNear([...marks]), "a new list should be laid anew");
});

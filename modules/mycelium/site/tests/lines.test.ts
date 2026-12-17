// The geometry of the map's lines: a making's bend, a line knocked out
// round a name, and the lines as the page says them to whoever checks it.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  bowed,
  type Box,
  coarse,
  holeClips,
  KNOCK_PX,
  knockedOut,
  type Line,
  LINE_STEPS,
  lineSteps,
  overlap,
  quadAt,
  type Run,
  saidLines,
  steadied,
  straight,
  stretchIn,
} from "../lines.ts";

/** A straight line along y = `y` from x = 0 to x = `to`. */
const across = (y: number, to = 100): Line => straight([0, y], [to, y]);

it("finds a bowed line's points along it", () => {
  const line: Line = [
    [0, 0],
    [50, 100],
    [100, 0],
  ];
  assert.deepEqual(quadAt(line, 0), [0, 0], "a line should start at its start");
  assert.deepEqual(quadAt(line, 1), [100, 0], "a line should end at its end");
  assert.deepEqual(quadAt(line, 0.5), [50, 50], "a line should bow halfway to its control");
});

it("draws talk straight, and bends a making off the straight either way", () => {
  assert.deepEqual(straight([0, 0], [100, 20])[1], [50, 10], "talk's control lies midway");
  assert.deepEqual(bowed([0, 0], [100, 0], 0.16)[1], [50, -16], "a making bends by its share");
  assert.deepEqual(bowed([0, 0], [100, 0], -0.16)[1], [50, 16], "and the other way for the next");
});

it("knocks a line out round a name, with room to spare", () => {
  const plate: Box = [10, 10, 20, 10];
  assert.ok(knockedOut(plate, 15, 15), "a point on the plate should be knocked out");
  assert.ok(knockedOut(plate, 10 - KNOCK_PX + 1, 15), "a point in the room should be too");
  assert.ok(!knockedOut(plate, 10 - KNOCK_PX - 1, 15), "a point past the room should not");
});

it("puts overlapping holes in clips of their own, and apart ones together", () => {
  const clips = holeClips([
    [0, 0, 10, 10],
    [5, 5, 10, 10],
    [100, 100, 10, 10],
  ]);
  assert.equal(clips.length, 2, `holes went in ${clips.length} clips`);
  assert.deepEqual(
    clips[0],
    [
      [-KNOCK_PX, -KNOCK_PX, 10 + 2 * KNOCK_PX, 10 + 2 * KNOCK_PX],
      [100 - KNOCK_PX, 100 - KNOCK_PX, 10 + 2 * KNOCK_PX, 10 + 2 * KNOCK_PX],
    ],
    "holes overlapping none should share the first clip, each with its room",
  );
  for (const clip of clips) {
    const crossing = clip.some((a, i) => clip.slice(i + 1).some((b) => overlap(a, b)));
    assert.ok(!crossing, "no clip should hold two holes that overlap");
  }
});

it("says a line in more points the longer it runs, never fewer than its least", () => {
  assert.equal(lineSteps(across(0, 6)), LINE_STEPS, "a short line should take the fewest");
  assert.equal(lineSteps(across(0, 300)), 100, "a long line should step at most 3 px");
});

it("says each line on the canvas, split where a name knocks it out", () => {
  assert.deepEqual(saidLines([across(-50)], 100, 100, []), [], "a line off the canvas is not said");
  const [whole] = saidLines([across(50)], 100, 100, []);
  assert.equal(whole?.length, LINE_STEPS + 1, "a line with no names on it takes the fewest points");
  const far = saidLines([across(50)], 100, 100, [[40, 80, 20, 10]]);
  assert.equal(far[0]?.length, LINE_STEPS + 1, "a name the line never reaches costs it no points");
  const split = saidLines([across(50)], 100, 100, [[40, 45, 20, 10]]);
  assert.equal(split.length, 2, `a knocked-out line was said as ${split.length}`);
  const [left, right] = split;
  const ends = [left?.at(-1)?.[0] ?? 0, right?.[0]?.[0] ?? 0];
  assert.ok(ends[0] < 40 - KNOCK_PX && ends[1] > 60 + KNOCK_PX, `the halves end at ${ends}`);
});

it("says the stretch of a straight run inside a box, and none where it passes it by", () => {
  const box: Run = [100, 100, 200, 120];
  assert.deepEqual(stretchIn([0, 110, 400, 110], box), [0.25, 0.5], "a quarter to a half along");
  assert.deepEqual(stretchIn([150, 105, 160, 115], box), [0, 1], "one wholly inside is all in it");
  assert.equal(stretchIn([0, 0, 400, 90], box), undefined, "one that runs over it is not");
  assert.equal(
    stretchIn([0, 130, 90, 0], box),
    undefined,
    "nor one that cuts a corner off outside",
  );
  const clipped = stretchIn([90, 112, 108, 124], box);
  assert.ok(clipped && clipped[1] - clipped[0] < 0.3, "one that clips its corner is in it briefly");
  assert.deepEqual(
    stretchIn([150, 0, 150, 400], box),
    [0.25, 0.3],
    "one straight down, where it crosses",
  );
});

it("reads a ground coarsely: a box over a cell a run touches is taken, one well off it is not", () => {
  const taken = coarse({ width: 400, height: 300 }, [[0, 150, 400, 150]], 2);
  assert.equal(taken(100, 140, 200, 160), true, "across the run");
  assert.equal(taken(100, 100, 200, 119), false, "well over it");
  assert.equal(taken(100, 160, 200, 180), false, "well under it");
  assert.equal(taken(100, 100, 200, 149), true, "within the run's room: refused, and not judged");
  assert.equal(taken(-500, -500, 900, 900), true, "one past the ground's edges is read to them");
  const none = coarse({ width: 400, height: 300 }, [], 2);
  assert.equal(none(0, 0, 400, 300), false, "a ground of no runs has nothing taken");
  const off = coarse({ width: 400, height: 300 }, [[-900, -50, -100, -20]], 2);
  assert.equal(off(0, 0, 400, 300), false, "nor has one whose runs lie off it");
});

// The map draws again at each move of the pointer, with its heavy lines in a list made anew
// each time: the ground was read again at each, 109,000 cells of it at 1728 by 1000.
it("reads a ground once while its window and its runs are the same, however they are handed over", () => {
  const runs: Run[] = [
    [0, 150, 400, 150],
    [200, 0, 200, 300],
  ];
  const first = coarse({ width: 400, height: 300 }, runs, 2);
  const again = coarse(
    { width: 400, height: 300 },
    runs.map(([x0, y0, x1, y1]): Run => [x0, y0, x1, y1]),
    2,
  );
  assert.equal(again, first, "the same runs in a list made anew are the reading already held");
  const moved = coarse({ width: 400, height: 300 }, [[0, 160, 400, 160]], 2);
  assert.notEqual(moved, first, "a run that moved is read again");
  assert.equal(moved(100, 140, 200, 150), false, "as it now lies");
  const wider = coarse({ width: 800, height: 300 }, runs, 2);
  assert.notEqual(wider, first, "and a window resized reads its own ground");
  assert.equal(wider(100, 140, 200, 160), true, "where the same runs lie");
});

it("gives back the heavy lines given before while a drawing's are the same", () => {
  const runs: Run[] = [
    [0, 0, 100, 100],
    [50, 0, 50, 300],
  ];
  const first = steadied(runs);
  const again = steadied(runs.map(([x0, y0, x1, y1]): Run => [x0, y0, x1, y1]));
  assert.equal(again, first, "the same runs in a list made anew are the list given before");
  const moved: Run[] = [
    [0, 0, 100, 100],
    [50, 0, 60, 300],
  ];
  assert.equal(steadied(moved), moved, "a run that moved gives its own list");
  assert.equal(
    steadied(runs.slice(1)),
    steadied(runs.slice(1)),
    "and one run fewer, held from then",
  );
});

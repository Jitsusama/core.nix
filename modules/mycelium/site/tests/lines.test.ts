// The geometry of the map's lines: a making's bend, a line knocked out
// round a name, and the lines as the page says them to whoever checks it.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  type Box,
  bowed,
  holeClips,
  KNOCK_PX,
  knockedOut,
  type Line,
  LINE_STEPS,
  lineSteps,
  overlap,
  quadAt,
  saidLines,
  straight,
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

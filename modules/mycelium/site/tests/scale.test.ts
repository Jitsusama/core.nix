// The scale of the view's steps: which views a step by key comes to, which
// of them a view is at, and what it says of that to a screen reader. What
// the scale hears, a press and the slider's keys, is the live test's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { about, CLOSEST, STEP } from "../zoom.ts";
import { WHOLE } from "../view.ts";

// The scale is new to the page: where there is none, each case here says so.
const scale = await import("../scale.ts").catch(() => undefined);

it("holds a stop for each view a step by key comes to, from the whole web to the closest", () => {
  assert.ok(scale, "the page has no scale of the view's steps");
  assert.deepEqual(scale.STOPS, [1, 1.5, 2.25, 3.375, 5.0625, 6]);
  // As plus goes from the whole web, about any point: the same views, and no further.
  const frame = {
    width: 1440,
    height: 900,
    phone: false,
    words: { left: 24, right: 520, bottom: 165 },
  };
  const span = { x0: 130, y0: 110, x1: 1350, y1: 830 };
  let view = WHOLE;
  const walked = [view.z];
  for (const _ of [...scale.STOPS, CLOSEST]) {
    view = about({ view, frame, span }, { x: 700, y: 450 }, STEP);
    walked.push(view.z);
  }
  assert.deepEqual(
    walked,
    [...scale.STOPS, CLOSEST, CLOSEST],
    "a step past the closest moves nothing",
  );
});

it("says which stop a view is at: the nearest, as steps go, wherever the wheel left it", () => {
  assert.ok(scale, "the page has no scale of the view's steps");
  assert.deepEqual(scale.STOPS.map(scale.stepOf), [1, 2, 3, 4, 5, 6], "a stop is its own step");
  assert.equal(scale.stepOf(1.2), 1, "a little in is the whole web's still");
  assert.equal(scale.stepOf(1.3), 2, "past half a step, as steps go, the next");
  assert.equal(scale.stepOf(4.2), 5);
  assert.equal(scale.stepOf(5.6), 6);
});

// Minus from the closest view went to four times in, which no step in comes to: the steps
// out retrace the steps in.
it("steps to the next stop either way, wherever the wheel left the view, and nowhere past its ends", () => {
  assert.ok(scale, "the page has no scale of the view's steps");
  const { STOPS, stepBy } = scale;
  const walked = (from: number, closer: boolean): number[] => {
    const views = [from];
    for (let step = 0; step < STOPS.length; step += 1) {
      views.push((views.at(-1) ?? 1) * stepBy(views.at(-1) ?? 1, closer));
    }
    return views.map((z) => Math.round(z * 1000) / 1000);
  };
  assert.deepEqual(walked(1, true), [1, 1.5, 2.25, 3.375, 5.063, 6, 6], "in, a stop a step");
  assert.deepEqual(walked(6, false), [6, 5.063, 3.375, 2.25, 1.5, 1, 1], "and back by the same");
  // From where a wheel left the view, to the stop nearest a step's one and a half times.
  assert.deepEqual(walked(4, false).slice(0, 3), [4, 2.25, 1.5], "a step out of four times in");
  assert.deepEqual(walked(4.5, true).slice(0, 2), [4.5, 6], "and a step closer than that");
  assert.deepEqual(walked(1.2, true).slice(0, 3), [1.2, 1.5, 2.25]);
  assert.equal(stepBy(6, true), 1, "the closest goes no closer");
  assert.equal(stepBy(1, false), 1, "nor the whole web further out");
});

it("says the step in words a screen reader reads after the scale's name", () => {
  assert.ok(scale, "the page has no scale of the view's steps");
  assert.equal(scale.stepWords(1), "step 1 of 6");
  assert.equal(scale.stepWords(scale.stepOf(2.25)), "step 3 of 6");
});

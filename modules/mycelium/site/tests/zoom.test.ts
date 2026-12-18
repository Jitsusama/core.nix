// How near the web is seen: a view moved about a point by a factor and held
// in its bounds, from the whole web to six times in, never so far off that
// less than a third of the window holds part of the web; what a wheel's
// turn asks for; and the ground cleared under the head once closer.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Frame } from "../layout.ts";
import { keepOf } from "../layout.ts";
import { onScreen, type View, WHOLE } from "../view.ts";
import {
  about,
  CLOSEST,
  clearedAt,
  type Ground,
  held,
  middleOf,
  moved,
  nearness,
  STEP,
  spanOf,
  turned,
} from "../zoom.ts";

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 520, bottom: 165 },
};
/** The box a web's marks span in that window, as one laid out there does. */
const SPAN = { x0: 130, y0: 110, x1: 1350, y1: 830 };

/** The web in `view` at a desk. */
const ground = (view: View = WHOLE): Ground => ({ view, frame: DESK, span: SPAN });

it("spans the web's marks by the box that holds them all", () => {
  const places = [
    { x: 300, y: 400 },
    { x: 130, y: 830 },
    { x: 1350, y: 110 },
  ];
  assert.deepEqual(spanOf(places), SPAN);
  assert.deepEqual(spanOf([]), { x0: 0, y0: 0, x1: 0, y1: 0 }, "a web of no marks spans nothing");
});

it("goes closer about a point, which stays where it was on screen", () => {
  const at = { x: 900, y: 300 };
  const closer = about(ground(), at, STEP);
  assert.equal(closer.z, 1.5);
  assert.deepEqual(onScreen(at, closer), at, "the place under the point is still under it");
  const again = about(ground(closer), { x: 200, y: 700 }, 2);
  assert.equal(again.z, 3);
  // The place that was under the second point before the step is under it after.
  const under = { x: (200 - closer.dx) / closer.z, y: (700 - closer.dy) / closer.z };
  const now = onScreen(under, again);
  assert.ok(Math.abs(now.x - 200) < 1e-9 && Math.abs(now.y - 700) < 1e-9, `it fell at ${now.x}`);
});

it("goes no closer than six times and no further out than the whole web", () => {
  assert.equal(about(ground(), middleOf(DESK), 100).z, CLOSEST);
  assert.equal(CLOSEST, 6);
  const out = about(ground({ z: 2, dx: -700, dy: -400 }), { x: 10, y: 10 }, 0.01);
  assert.equal(out, WHOLE, "the whole web is the one view of it, wherever going out began");
});

// Plus at the closest view set the map gliding for a quarter of a second to where it was:
// the view worked out again about the keys' mark differed in its thirteenth place.
it("leaves the closest view as it is, to its last place, at a step closer about any point", () => {
  const closest = about(ground(), middleOf(DESK), 100);
  for (const at of [
    { x: 700.4, y: 333.3 },
    { x: 1001.1, y: 200.2 },
    { x: 123.4, y: 777.7 },
  ]) {
    const again = about(ground(closest), at, STEP);
    assert.deepEqual(again, closest, `a step closer about ${at.x}, ${at.y} moved the view`);
  }
  assert.equal(about(ground(), { x: 700.4, y: 333.3 }, 1 / STEP), WHOLE, "nor the whole web out");
});

it("comes back to the whole web by as many steps out as went in", () => {
  const at = { x: 1100, y: 640 };
  let view: View = WHOLE;
  for (const by of [STEP, STEP, STEP]) {
    view = about(ground(view), at, by);
  }
  assert.equal(Number(view.z.toFixed(3)), 3.375);
  for (const by of [1 / STEP, 1 / STEP]) {
    view = about(ground(view), at, by);
  }
  assert.notEqual(view, WHOLE, "two steps out of three leave it closer");
  assert.equal(about(ground(view), at, 1 / STEP), WHOLE);
});

it("moves the web by as much as it is dragged, once closer", () => {
  const closer = about(ground(), middleOf(DESK), 2);
  const dragged = moved(ground(closer), { x: 60, y: -45 });
  assert.deepEqual(dragged, { z: 2, dx: closer.dx + 60, dy: closer.dy - 45 });
  assert.equal(moved(ground(), { x: 60, y: -45 }), WHOLE, "the whole web has nowhere to go");
});

it("never moves the web so far off that less than a third of the window holds part of it", () => {
  const closer = about(ground(), middleOf(DESK), 3);
  const right = moved(ground(closer), { x: 1e6, y: 0 });
  assert.equal(SPAN.x0 * 3 + right.dx, 960, "its left edge two thirds of the way across");
  const left = moved(ground(closer), { x: -1e6, y: 0 });
  assert.equal(SPAN.x1 * 3 + left.dx, 480, "its right edge a third of the way across");
  const down = moved(ground(closer), { x: 0, y: 1e6 });
  assert.equal(SPAN.y0 * 3 + down.dy, 600, "its top two thirds of the way down");
  const up = moved(ground(closer), { x: 0, y: -1e6 });
  assert.equal(SPAN.y1 * 3 + up.dy, 300, "its foot a third of the way down");
});

it("lets the web less far off the nearer the whole, so going out ends where it was laid", () => {
  // Dragged as far right as each view allows, and then a hair out of the whole web.
  const far = (z: number): number => moved(ground({ z, dx: 0, dy: 0 }), { x: 1e6, y: 0 }).dx;
  assert.ok(far(1.01) < 20, `at a hundredth in it moved ${far(1.01)} px off`);
  assert.ok(far(1.01) < far(1.1) && far(1.1) < far(1.25) && far(1.25) < far(1.5));
  assert.equal(far(1.5), 960 - SPAN.x0 * 1.5, "by a step in, the third's rule is the only one");
  assert.equal(held(ground({ z: 1, dx: 300, dy: -200 })), WHOLE);
  assert.equal(held(ground({ z: 1.0004, dx: 3, dy: 0 })), WHOLE, "a hair in is the whole web");
});

it("holds a view kept through a resize inside the window as it now is", () => {
  const narrow: Ground = {
    view: { z: 3, dx: -3000, dy: -1500 },
    frame: { ...DESK, width: 1100, height: 700 },
    span: { x0: 110, y0: 100, x1: 1020, y1: 640 },
  };
  const kept = held(narrow);
  assert.equal(kept.z, 3);
  const edge = 1020 * 3 + kept.dx;
  assert.ok(Math.abs(edge - 1100 / 3) < 1e-9, `its right edge is ${edge} px across, not a third`);
  assert.equal(kept.dy, -1500, "and what was inside its bounds stays");
});

it("turns a wheel's notch into the same step whichever way the browser counts it", () => {
  const notch = turned(-100, 0, false);
  assert.ok(notch > 1.2 && notch < 1.5, `a notch toward the web goes ${notch} times closer`);
  assert.ok(Math.abs(turned(100, 0, false) * notch - 1) < 1e-12, "and a notch back undoes it");
  assert.ok(Math.abs(turned(-3, 1, false) - notch) < 1e-12, "three lines are a notch");
  assert.ok(turned(-1, 2, false) > notch, "a page is more than a notch");
  assert.equal(turned(0, 0, false), 1);
  const pinch = turned(-10, 0, true);
  assert.ok(pinch > 1.05 && pinch < 1.2, `a pinch's small turn goes ${pinch} times closer`);
});

it("clears the ground under the head's words once closer, and nothing at the whole web", () => {
  assert.deepEqual(clearedAt(DESK, WHOLE), []);
  const [head, scale, day, ...rest] = clearedAt(DESK, { z: 2, dx: -700, dy: -400 });
  const keep = keepOf(DESK);
  assert.deepEqual(head, { x0: -120, y0: -120, x1: keep.x1, y1: keep.y1 });
  // The scale of the view's steps: 30 px wide at the window's right edge, 192 tall, ending
  // 64 over its foot, with a soft edge's room round it.
  assert.deepEqual(
    scale,
    {
      x0: DESK.width - 30 - 26,
      y0: DESK.height - 64 - 192 - 26,
      x1: DESK.width + 120,
      y1: DESK.height - 64 + 26,
    },
    "and under the scale of the view's steps, which the web is moved under once closer",
  );
  // The scale of the day, its twin at the left edge: as wide, as tall at a day's end.
  assert.deepEqual(
    day,
    { x0: -120, y0: DESK.height - 64 - 192 - 26, x1: 30 + 26, y1: DESK.height - 64 + 26 },
    "and under the scale of the day at the other edge",
  );
  assert.deepEqual(rest, []);
});

// The head's title is set in a line as wide as the page, so the ground it keeps is a band
// across the window: closer, a quarter of a desk's window showed nothing of the web. A
// clearing is half cleared at its edge, so each ends a soft edge's room past what it clears:
// ending on the room the head keeps, a line showed through the end of its sentence.
it("clears only the corner the head's ink takes, and the mark's line, where the ink is measured", () => {
  const measured: Frame = { ...DESK, words: { left: 24, right: 1416, bottom: 165, inked: 560 } };
  const [corner, line, ...rest] = clearedAt(measured, { z: 2, dx: -700, dy: -400 });
  assert.deepEqual(
    corner,
    { x0: -120, y0: -120, x1: 560 + 30 + 26, y1: 165 + 26 + 26 },
    "the room the head keeps past its ink, and a soft edge's past that",
  );
  assert.deepEqual(line, { x0: -120, y0: -120, x1: 1560, y1: 84 }, "a soft edge past its foot");
  assert.deepEqual(
    rest,
    [
      { x0: 1440 - 56, y0: 900 - 282, x1: 1560, y1: 900 - 38 },
      { x0: -120, y0: 900 - 282, x1: 56, y1: 900 - 38 },
    ],
    "and the scale of the view's steps and the scale of the day, at a desk",
  );
  const phone: Frame = { ...measured, width: 390, phone: true };
  assert.deepEqual(clearedAt(phone, { z: 2, dx: 0, dy: 0 }), [
    { x0: -120, y0: -120, x1: 510, y1: 165 + 14 },
  ]);
  assert.deepEqual(clearedAt(measured, WHOLE), []);
});

it("says how near the view is to two places, and nothing at the whole web", () => {
  assert.equal(nearness(WHOLE), undefined);
  assert.equal(nearness({ z: 1.5, dx: 0, dy: 0 }), "1.5");
  assert.equal(nearness({ z: 3.375, dx: 0, dy: 0 }), "3.38");
});

// Which mark a pointer is on where the marks are painted: the one whose
// round the point falls in, the one seen on top where several do, and none
// on open ground.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { hitOf, pointedAt, type Stood } from "../pointed.ts";

/** A mark `id` standing at `x`, `y`, drawn `r` wide and `own` busy. */
const stood = (id: string, at: readonly [number, number], r = 4, own = r): Stood => ({
  mark: { id },
  x: at[0],
  y: at[1],
  r,
  own,
});

it("gives the mark a point falls in, and none on open ground", () => {
  const at = pointedAt([stood("a", [100, 100]), stood("b", [400, 300])]);
  assert.equal(at(100, 100), "a");
  assert.equal(at(403, 298), "b");
  assert.equal(at(250, 200), undefined);
  assert.equal(pointedAt([])(10, 10), undefined);
});

it("takes a small mark from as far as a finger reaches, and a large one from its ring", () => {
  const at = pointedAt([stood("small", [100, 100], 2), stood("large", [300, 100], 20)]);
  assert.equal(hitOf(2), 9);
  assert.equal(at(108.5, 100), "small");
  assert.equal(at(109.5, 100), undefined);
  assert.equal(hitOf(20), 24);
  assert.equal(at(300, 123.5), "large");
  assert.equal(at(300, 124.5), undefined);
});

it("gives the mark seen on top where two lie under a point: the busier, then the later", () => {
  const busy = stood("busy", [100, 100], 12, 12);
  const quiet = stood("quiet", [104, 100], 4, 4);
  // The busiest is painted last whichever comes first among the marks.
  assert.equal(pointedAt([busy, quiet])(104, 100), "busy");
  assert.equal(pointedAt([quiet, busy])(104, 100), "busy");
  const [one, other] = [stood("one", [200, 200]), stood("other", [203, 200])];
  assert.equal(pointedAt([one, other])(201, 200), "other");
  assert.equal(pointedAt([other, one])(201, 200), "one");
});

it("answers for ten thousand marks as asking every one of them does", () => {
  let seed = 11;
  const random = (): number => {
    seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
    return seed / 2_147_483_648;
  };
  const marks = Array.from({ length: 10_000 }, (_, nth) =>
    stood(`m${nth}`, [random() * 1440, random() * 900], 2 + random() * 6),
  );
  const at = pointedAt(marks);
  for (let point = 0; point < 500; point += 1) {
    const [x, y] = [random() * 1440, random() * 900];
    let top: { readonly each: Stood; readonly nth: number } | undefined;
    for (const [nth, each] of marks.entries()) {
      const on = Math.hypot(each.x - x, each.y - y) <= hitOf(each.r);
      if (on && (top === undefined || each.own >= top.each.own)) {
        top = { each, nth };
      }
    }
    assert.equal(at(x, y), top?.each.mark.id, `at ${x.toFixed(1)}, ${y.toFixed(1)}`);
  }
});

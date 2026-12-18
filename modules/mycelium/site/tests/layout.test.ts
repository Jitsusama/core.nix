// Where the web's marks sit: laid out whole once, by who talks with whom,
// then kept. These hold the layout to what the drawing was said yes to on:
// the same marks give the same picture, a mark placed never moves when
// another comes or goes, no two marks touch, a mark that talks with no one
// rests in open ground, nothing lies under the head's words or outside the
// window, and the whole laying ends inside a stated count of steps at a real
// day's 243 cells and at a thousand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { refitted, withComers } from "../kept.ts";
import {
  type Body,
  type Frame,
  groundOf,
  keepOf,
  Laying,
  laidOut,
  MOST_STEPS,
  type Moving,
  type Place,
  Placed,
  type Spring,
} from "../layout.ts";
import { bodiesOf, springsOf, webOf } from "../web.ts";
import { realm } from "./realm.ts";

/** A desk's window and a phone's, the head's words where the page sets them. */
const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 520, bottom: 190 },
};
const PHONE: Frame = {
  width: 390,
  height: 844,
  phone: true,
  words: { left: 23, right: 367, bottom: 160 },
};

/** The realm's web as the layout reads it, at `scale` times its size. */
function read(scale: number, phone: boolean): { bodies: Body[]; springs: Spring[] } {
  const web = webOf(realm(scale).now);
  assert.ok(web, "the realm says who talks with whom");
  return { bodies: bodiesOf(web, phone), springs: springsOf(web) };
}

/** How far apart the edges of two marks are; below nought, they overlap. */
function gap(bodies: readonly Body[], places: ReadonlyMap<string, Place>): number {
  let least = Number.POSITIVE_INFINITY;
  for (const [at, one] of bodies.entries()) {
    const p = places.get(one.id);
    for (const other of bodies.slice(at + 1)) {
      const q = places.get(other.id);
      if (p && q) {
        least = Math.min(least, Math.hypot(q.x - p.x, q.y - p.y) - one.r - other.r);
      }
    }
  }
  return least;
}

const desk = read(1, false);
const laid = laidOut(desk.bodies, desk.springs, DESK);

it("the realm is a real day's size: 243 cells, four receptors and three husks", () => {
  assert.equal(desk.bodies.length, 243 + 4 + 3);
  assert.ok(desk.springs.length > 400, `${desk.springs.length} pulls`);
});

it("the same marks give the same places, in whatever order the node tells them", () => {
  const again = laidOut([...desk.bodies].reverse(), [...desk.springs].reverse(), DESK);
  for (const [id, place] of laid) {
    assert.deepEqual(again.get(id), place, `${id} sits elsewhere`);
  }
  assert.equal(again.size, laid.size);
});

it("other marks give another picture", () => {
  const other = read(1, false).bodies.map((body) => ({ ...body, id: `X${body.id}` }));
  const springs = desk.springs.map((each) => ({ ...each, a: `X${each.a}`, b: `X${each.b}` }));
  const places = laidOut(other, springs, DESK);
  const first = desk.bodies[0]?.id ?? "";
  assert.notDeepEqual(places.get(`X${first}`), laid.get(first));
});

it("no two marks touch, at a desk and on a phone", () => {
  assert.ok(gap(desk.bodies, laid) > 0, `two marks overlap by ${-gap(desk.bodies, laid)} px`);
  const phone = read(1, true);
  const places = laidOut(phone.bodies, phone.springs, PHONE);
  assert.ok(gap(phone.bodies, places) > 0, `on a phone, by ${-gap(phone.bodies, places)} px`);
});

it("every mark lies in the window's ground and none under the head's words", () => {
  for (const frame of [DESK, PHONE]) {
    const { bodies, springs } = read(1, frame.phone);
    const places = frame === DESK ? laid : laidOut(bodies, springs, frame);
    const [box, keep] = [groundOf(frame), keepOf(frame)];
    for (const body of bodies) {
      const at = places.get(body.id);
      assert.ok(at, `${body.id} has no place`);
      const inside =
        at.x >= box.x0 && at.x <= box.x1 && at.y >= box.y0 - 0.5 && at.y <= box.y1 + 0.5;
      assert.ok(inside, `${body.id} lies outside the ground at ${at.x}, ${at.y}`);
      assert.ok(!(at.x < keep.x1 && at.y < keep.y1), `${body.id} lies under the head's words`);
    }
  }
});

it("a mark that talks with no one rests in open ground, clear of every other", () => {
  const silent = desk.bodies.filter((body) => body.degree === 0);
  assert.ok(silent.length >= 40, `${silent.length} marks talk with no one`);
  const clear = silent.map((body) => {
    const at = laid.get(body.id) ?? { x: 0, y: 0 };
    let nearest = Number.POSITIVE_INFINITY;
    for (const other of desk.bodies) {
      const place = laid.get(other.id);
      if (other.id !== body.id && place) {
        nearest = Math.min(nearest, Math.hypot(place.x - at.x, place.y - at.y) - other.r - body.r);
      }
    }
    return nearest;
  });
  assert.ok(Math.min(...clear) > 4, `one stands ${Math.min(...clear)} px from another mark`);
  const mean = clear.reduce((sum, each) => sum + each, 0) / clear.length;
  assert.ok(mean > 20, `they stand ${mean} px clear on the whole, which is no open ground`);
});

it("the web fills a wide desk across and a tall phone down", () => {
  const span = (places: ReadonlyMap<string, Place>, bodies: readonly Body[]) => {
    const talking = bodies.filter((body) => body.degree > 0).map((body) => places.get(body.id));
    const xs = talking.map((at) => at?.x ?? 0);
    const ys = talking.map((at) => at?.y ?? 0);
    return [Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)] as const;
  };
  const [across, down] = span(laid, desk.bodies);
  assert.ok(across > down && across > 1440 * 0.6, `a desk's web is ${across} by ${down}`);
  const phone = read(1, true);
  const [narrow, tall] = span(laidOut(phone.bodies, phone.springs, PHONE), phone.bodies);
  assert.ok(tall > narrow && narrow > 390 * 0.7, `a phone's web is ${narrow} by ${tall}`);
});

/** Lays `bodies` out a step at a time, answering the laying and how many steps it took. */
function stepped(bodies: readonly Body[], springs: readonly Spring[]) {
  const laying = new Laying(bodies, springs, DESK);
  let steps = 0;
  while (!laying.done && steps <= MOST_STEPS) {
    laying.step();
    steps += 1;
  }
  return { laying, steps };
}

it("the laying ends inside its stated steps at a real day's 243 cells", () => {
  const { laying, steps } = stepped(desk.bodies, desk.springs);
  assert.ok(laying.done, `${desk.bodies.length} marks weren't laid out in ${MOST_STEPS} steps`);
  assert.equal(steps, MOST_STEPS);
  assert.deepEqual(laying.places, laid, "a laying stepped differs from one made in one go");
});

it("the laying ends inside the same steps at a thousand cells, none touching", () => {
  const { bodies, springs } = read(4.12, false);
  assert.ok(bodies.length >= 1000, `${bodies.length} marks is no thousand`);
  const { laying, steps } = stepped(bodies, springs);
  assert.ok(laying.done, `${bodies.length} marks weren't laid out in ${MOST_STEPS} steps`);
  assert.equal(steps, MOST_STEPS);
  assert.equal(laying.places.size, bodies.length);
  assert.ok(gap(bodies, laying.places) > 0, "two of a thousand marks overlap");
});

it("a mark placed doesn't move when another comes or goes", () => {
  const first = desk.bodies.find((body) => body.degree === 1) as Body;
  const talker = desk.bodies.find((body) => body.degree > 5) as Body;
  const comer: Body = { id: "COMER1", r: 3.4, degree: 1 };
  const loner: Body = { id: "LONER1", r: 2.3, degree: 0 };
  const bodies = [...desk.bodies.filter((body) => body !== first), comer, loner];
  const springs = [...desk.springs, { a: comer.id, b: talker.id, weight: 1 }];
  const next = withComers(laid, bodies, springs, DESK);
  assert.equal(next.has(first.id), false, "a mark that went kept its place");
  for (const body of desk.bodies.filter((each) => each !== first)) {
    assert.equal(next.get(body.id), laid.get(body.id), `${body.id} moved`);
  }
  const [came, by] = [next.get(comer.id), next.get(talker.id)];
  assert.ok(came && by, "the mark that came has no place");
  // By its talk: nearer the one it talks with than three marks in four are.
  const far = Math.hypot(came.x - by.x, came.y - by.y);
  const nearer = desk.bodies.filter((body) => {
    const at = laid.get(body.id) as Place;
    return Math.hypot(at.x - by.x, at.y - by.y) < far;
  });
  assert.ok(
    nearer.length < desk.bodies.length / 4,
    `the mark that came sits ${far} px from the one it talks with, past ${nearer.length} marks`,
  );
  assert.ok(gap(bodies, next) > 0, "the mark that came touches another");
  assert.ok(next.get(loner.id), "the mark that talks with no one has no place");
  assert.deepEqual(withComers(laid, bodies, springs, DESK), next, "a comer settles the same twice");
});

it("a window resized keeps the picture, each mark its share of the ground", () => {
  const wider: Frame = { ...DESK, width: 1920, height: 1080 };
  const fitted = refitted(laid, desk.bodies, DESK, wider);
  assert.equal(fitted.size, laid.size);
  const [was, now] = [groundOf(DESK), groundOf(wider)];
  const some = desk.bodies.find((body) => body.degree > 5) as Body;
  const [before, after] = [laid.get(some.id) as Place, fitted.get(some.id) as Place];
  const share = (at: number, from: number, to: number) => (at - from) / (to - from);
  assert.ok(
    Math.abs(share(before.x, was.x0, was.x1) - share(after.x, now.x0, now.x1)) < 0.01,
    "a mark kept no share of the ground across",
  );
  const same = refitted(laid, desk.bodies, DESK, DESK).get(some.id) as Place;
  assert.ok(Math.hypot(same.x - before.x, same.y - before.y) < 0.001, "the same window moved it");
});

it("says how near the nearest mark is to a place as asking every mark does", () => {
  const { bodies, springs } = read(4, false);
  const places = laidOut(bodies, springs, DESK);
  const marks: Moving[] = bodies.flatMap((body) => {
    const at = places.get(body.id);
    return at === undefined ? [] : [{ ...body, x: at.x, y: at.y, fx: 0, fy: 0 }];
  });
  const [first, later] = [marks.slice(0, marks.length - 50), marks.slice(-50)];
  const placed = new Placed(first, DESK, marks);
  for (const mark of later) {
    placed.add(mark);
  }
  // The furthest a place counts as open at a desk: nearer than this, the nearest mark says.
  const open = 44;
  const ground = groundOf(DESK);
  let [seed, near] = [7, 0];
  const random = (): number => {
    seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
    return seed / 2_147_483_648;
  };
  for (let place = 0; place < 2000; place += 1) {
    const x = ground.x0 - 60 + random() * (ground.x1 - ground.x0 + 120);
    const y = ground.y0 - 60 + random() * (ground.y1 - ground.y0 + 120);
    const asked = marks.reduce(
      (least, mark) => Math.min(least, Math.hypot(mark.x - x, mark.y - y) - mark.r),
      open,
    );
    assert.equal(placed.nearest(x, y), asked, `at ${x}, ${y}`);
    near += asked < open ? 1 : 0;
  }
  assert.ok(near > 500 && near < 2000, `${near} of 2000 places had a mark near: some, not all`);
});

it("a web of one mark, of two, and of none is laid out", () => {
  assert.equal(laidOut([], [], DESK).size, 0);
  const one = laidOut([{ id: "A", r: 3, degree: 0 }], [], DESK);
  assert.equal(one.size, 1);
  const two = laidOut(
    [
      { id: "A", r: 3, degree: 1 },
      { id: "B", r: 3, degree: 1 },
    ],
    [{ a: "A", b: "B", weight: 1 }],
    DESK,
  );
  const [a, b] = [two.get("A") as Place, two.get("B") as Place];
  assert.ok(Number.isFinite(a.x + a.y + b.x + b.y), "a place is no number");
  assert.ok(Math.hypot(a.x - b.x, a.y - b.y) >= 10, "the two touch");
});

// A phone has no edge with room for a press, so its scale of the day lies across the window
// over the foot (day.css), a target tall under a thumb. The ground ends above it: laid out
// under it, a mark would be pressed through the scale or not at all.
it("a phone's ground ends over the band its scale of the day lies in, and a desk's as it did", () => {
  assert.equal(groundOf(PHONE).y1, 844 - 56 - 44, "a target's height under a finger");
  assert.equal(groundOf(DESK).y1, 900 - 56);
  const { bodies, springs } = read(1, true);
  const places = laidOut(bodies, springs, PHONE);
  const lowest = Math.max(...bodies.map((body) => (places.get(body.id)?.y ?? 0) + body.r));
  assert.ok(lowest <= 844 - 56 - 44, `a mark reaches ${lowest}, under the scale of the day`);
});

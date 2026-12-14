// What the pointers held down on the map come to, each refusal by itself: a
// press that wanders inside its slop, or where the web has nowhere to go,
// is still a press; a drag moves the web and ends in no press; a pointer
// moving with nothing held drags nothing; one never heard to lift begins
// afresh; two fingers pinch; and a double press counts only where both its
// presses fell on open ground.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Frame } from "../layout.ts";
import { Presses, SLOP } from "../presses.ts";
import { onScreen, type View, WHOLE } from "../view.ts";
import type { Ground } from "../zoom.ts";

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 520, bottom: 165 },
};
const SPAN = { x0: 130, y0: 110, x1: 1350, y1: 830 };
/** Twice in, the web free to move every way. */
const NEAR: View = { z: 2, dx: -700, dy: -400 };

/** The web in `view` at a desk. */
const ground = (view: View = NEAR): Ground => ({ view, frame: DESK, span: SPAN });

/** A mouse's one pointer, and two fingers'. */
const MOUSE = 1;
const [FIRST, SECOND] = [11, 12];

it("keeps a press that wanders inside its slop a press, and makes one past it a drag", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  assert.equal(presses.move(MOUSE, { x: 602, y: 401 }, ground()), undefined);
  assert.equal(presses.move(MOUSE, { x: 600 + SLOP - 0.5, y: 400 }, ground()), undefined);
  assert.equal(presses.dragged, false, "a press inside its slop became a drag");
  assert.equal(presses.strays(), false, "its click is the page's press");
  const view = presses.move(MOUSE, { x: 600 + SLOP, y: 400 }, ground());
  assert.deepEqual(view, { ...NEAR, dx: NEAR.dx + SLOP }, "at its slop the web moves with it");
  assert.equal(presses.dragged, true);
});

it("moves the web by as much as each move of a drag, from where the pointer last was", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 600, y: 400 }, true);
  const first = presses.move(MOUSE, { x: 640, y: 380 }, ground());
  assert.deepEqual(first, { z: 2, dx: -660, dy: -420 });
  const second = presses.move(MOUSE, { x: 650, y: 380 }, ground(first));
  assert.deepEqual(
    second,
    { z: 2, dx: -650, dy: -420 },
    "the second move began at the first's end",
  );
  // Back inside the slop of where it began, a drag is a drag still.
  const back = presses.move(MOUSE, { x: 601, y: 400 }, ground(second));
  assert.deepEqual(back, { z: 2, dx: -699, dy: -400 });
});

it("ends a drag in no press: its click strays once, and the next click is a press again", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  presses.move(MOUSE, { x: 700, y: 400 }, ground());
  presses.up(MOUSE);
  assert.equal(presses.held, false);
  assert.equal(presses.strays(), true, "the click a drag ends in was taken for a press");
  assert.equal(presses.strays(), false, "the click after it was kept from the page too");
  presses.down(MOUSE, { x: 700, y: 400 }, false);
  presses.up(MOUSE);
  assert.equal(presses.strays(), false, "a press after a drag was kept from the page");
});

it("forgets a drag whose click never came once the next press begins", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  presses.move(MOUSE, { x: 700, y: 400 }, ground());
  presses.up(MOUSE);
  presses.down(MOUSE, { x: 300, y: 300 }, false);
  presses.up(MOUSE);
  assert.equal(presses.strays(), false, "a press was eaten for a drag that ended off the map");
});

it("keeps a press that wanders where the web has nowhere to go a press", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  assert.equal(presses.move(MOUSE, { x: 609, y: 404 }, ground(WHOLE)), undefined);
  assert.equal(presses.move(MOUSE, { x: 720, y: 400 }, ground(WHOLE)), undefined);
  assert.equal(presses.dragged, false, "a drag of the whole web, which moves nothing");
  assert.equal(presses.strays(), false, "so its click opens the mark it fell on");
  // A closer view held against its bound: the web already as far right as it goes.
  const bound = 960 - SPAN.x0 * 2;
  const against = ground({ z: 2, dx: bound, dy: -400 });
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  assert.equal(presses.move(MOUSE, { x: 640, y: 400 }, against), undefined);
  assert.equal(presses.dragged, false, "a drag against the view's bound, which moves nothing");
  const away = presses.move(MOUSE, { x: 590, y: 400 }, against);
  assert.deepEqual(away, { z: 2, dx: bound - 10, dy: -400 }, "and the other way it drags");
});

it("moves nothing with a cell open, and leaves the press the page's", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  assert.equal(presses.move(MOUSE, { x: 700, y: 460 }, undefined), undefined);
  assert.equal(presses.dragged, false);
  assert.equal(presses.strays(), false);
});

it("lifts a pointer that moves with nothing held, so a bare hover drags nothing", () => {
  const presses = new Presses();
  // Pressed with a cell open and let go over its outline, where the map hears no lift.
  presses.down(MOUSE, { x: 600, y: 400 }, false);
  assert.equal(presses.move(MOUSE, { x: 640, y: 420 }, undefined), undefined);
  assert.equal(presses.held, true, "the lift was heard, proving nothing");
  // The cell is shut by key, and the pointer comes back over the map with no button down.
  assert.equal(presses.move(MOUSE, { x: 300, y: 300 }, ground(), false), undefined);
  assert.equal(presses.held, false, "the pointer is still taken as held down");
  assert.equal(presses.move(MOUSE, { x: 200, y: 300 }, ground(), false), undefined);
  assert.equal(presses.dragged, false, "a hover dragged the web");
});

it("begins afresh for a pointer that goes down while it is still taken as down", () => {
  const presses = new Presses();
  presses.down(MOUSE, { x: 100, y: 100 }, false);
  // Its lift was never heard: the next press is its own, measured from where it begins.
  presses.down(MOUSE, { x: 600, y: 400 }, true);
  assert.equal(presses.move(MOUSE, { x: 601, y: 400 }, ground()), undefined);
  assert.equal(presses.dragged, false, "a press a px from where it began became a drag");
  presses.up(MOUSE);
  assert.equal(presses.held, false);
  assert.equal(presses.strays(), false, "and its click was eaten");
});

it("pinches the web about two fingers' middle, which stays under it", () => {
  const presses = new Presses();
  presses.down(FIRST, { x: 600, y: 450 }, true);
  presses.down(SECOND, { x: 700, y: 450 }, true);
  const view = presses.move(SECOND, { x: 800, y: 450 }, ground(WHOLE));
  assert.ok(view, "two fingers moved nothing");
  assert.equal(view.z, 2, "fingers twice as far apart go twice as close");
  // The place under their middle as they began is under their middle now.
  assert.deepEqual(onScreen({ x: 650, y: 450 }, view), { x: 700, y: 450 });
  assert.equal(presses.dragged, true, "a pinch ends in no press");
  presses.up(SECOND);
  assert.equal(presses.held, true, "one finger is down still");
  presses.up(FIRST);
  assert.equal(presses.held, false);
});

it("pinches from the first move of a second finger that joins a drag, and drags on when it lifts", () => {
  const presses = new Presses();
  presses.down(FIRST, { x: 600, y: 450 }, true);
  const dragged = presses.move(FIRST, { x: 620, y: 450 }, ground());
  assert.deepEqual(dragged, { ...NEAR, dx: NEAR.dx + 20 });
  presses.down(SECOND, { x: 720, y: 450 }, true);
  const pinched = presses.move(SECOND, { x: 820, y: 450 }, ground(dragged));
  assert.equal(pinched?.z, 4, "the second finger began no press of its own");
  presses.up(SECOND);
  const on = presses.move(FIRST, { x: 625, y: 450 }, ground(pinched));
  assert.deepEqual(on, { z: 4, dx: (pinched?.dx ?? 0) + 5, dy: pinched?.dy }, "the first drags on");
});

it("counts a double press only where both presses fell on open ground", () => {
  const twice = (...open: boolean[]): boolean => {
    const presses = new Presses();
    for (const each of open) {
      presses.down(MOUSE, { x: 600, y: 400 }, each);
      presses.up(MOUSE);
    }
    return presses.twice;
  };
  assert.equal(twice(true, true), true, "two presses on open ground");
  assert.equal(twice(false, true), false, "the first on a mark, which opened it");
  assert.equal(twice(true, false), false, "the second on a mark");
  assert.equal(twice(false, false), false, "both with a cell open, or on a mark");
  assert.equal(twice(true), false, "one press alone");
  assert.equal(twice(true, true, false), false, "a third on a mark after two on open ground");
  assert.equal(twice(false, true, true), true, "the last two are the ones counted");
});

it("counts no press spent on letting go as half of a double press", () => {
  const presses = new Presses();
  const press = (): void => {
    presses.down(MOUSE, { x: 600, y: 400 }, true);
    presses.up(MOUSE);
  };
  press();
  presses.spent();
  press();
  assert.equal(presses.twice, false, "the first let go of what was held");
  press();
  assert.equal(presses.twice, true, "the two after it are a double press");
  presses.spent();
  assert.equal(presses.twice, false, "the second of a pair let go of what was held");
  press();
  assert.equal(presses.twice, false, "one press after it is alone");
});

it("counts a second finger as no press of a double press", () => {
  const presses = new Presses();
  presses.down(FIRST, { x: 600, y: 450 }, true);
  presses.down(SECOND, { x: 700, y: 450 }, false);
  presses.up(FIRST);
  presses.up(SECOND);
  presses.down(FIRST, { x: 600, y: 450 }, true);
  assert.equal(presses.twice, true, "the second finger's ground was taken for a press's");
});

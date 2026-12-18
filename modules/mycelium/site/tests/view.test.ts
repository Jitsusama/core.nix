// What the window shows of the web once a cell is opened: the map goes in
// to it, sets it where its outline has room, and clears the ground under
// that outline. The numbers are the drawing's, at a desk's window and a
// phone's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Frame } from "../layout.ts";
import { keepOf } from "../layout.ts";
import {
  between,
  clearings,
  hangOf,
  leaderOf,
  onScreen,
  roomOf,
  seen,
  stacked,
  viewOf,
  WHOLE,
} from "../view.ts";

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 1416, bottom: 165 },
};
const PHONE: Frame = {
  width: 390,
  height: 844,
  phone: true,
  words: { left: 23, right: 367, bottom: 150 },
};

it("goes in to a cell 1.9 times at a desk and 1.5 on a phone, setting it on its perch", () => {
  const at = { x: 800, y: 430 };
  const desk = viewOf(DESK, at);
  assert.equal(desk.z, 1.9);
  assert.deepEqual(onScreen(at, desk), { x: 432, y: 540 }, "three tenths across, six tenths down");
  const phone = viewOf(PHONE, at);
  assert.equal(phone.z, 1.5);
  assert.deepEqual(onScreen(at, phone), { x: 195, y: keepOf(PHONE).y1 + 126 });
  assert.deepEqual(onScreen(at, WHOLE), at, "the whole map moves nothing");
});

it("hangs the outline beside the cell at a desk, and under it in a narrow window", () => {
  assert.deepEqual(hangOf(DESK), { x: 732, y: 430, tall: 0, wide: 640, foot: 56 });
  assert.deepEqual(roomOf(DESK, hangOf(DESK)), { x0: 682, y0: 390, x1: 1422, y1: 670 });
  const keep = keepOf(PHONE).y1;
  assert.deepEqual(hangOf(PHONE), { x: 23, y: keep + 274, tall: 0, wide: 344, foot: 56 });
  assert.deepEqual(roomOf(PHONE, hangOf(PHONE)), { x0: 0, y0: keep + 250, x1: 390, y1: 844 });
  assert.equal(stacked({ ...DESK, width: 1023 }), true, "a window under 1024 stacks them");
  assert.equal(stacked({ ...DESK, width: 1024 }), false);
});

it("keeps the outline inside a window too narrow to hang it where the drawing does", () => {
  const narrow = { ...DESK, width: 1100 };
  assert.equal(hangOf(narrow).x, 1100 - 24 - 528, "its right edge on the page's own");
});

// A real fleet's names run to a line and more: the outline takes the room there is beside its
// cell, so a row holds more of one, and says how wide it is, so the page sizes it and the
// ground clears under all of it.
it("makes the outline as wide as the room beside its cell, from 33 rem to 40", () => {
  const wide = (width: number): number[] => {
    const hang = hangOf({ ...DESK, width });
    return [hang.x, hang.wide];
  };
  assert.deepEqual(wide(1728), [818.4, 640], "40 rem where the window has it");
  assert.deepEqual(wide(1440), [732, 640]);
  assert.deepEqual(wide(1280), [684, 572], "the room there is, where that is less");
  assert.deepEqual(wide(1100), [1100 - 24 - 528, 528], "and never under 33 rem at a desk");
  assert.deepEqual(wide(1024), [1024 - 24 - 528, 528]);
  assert.equal(hangOf({ ...DESK, width: 800 }).wide, 640, "under its cell, 40 rem too");
  assert.equal(hangOf(PHONE).wide, 390 - 2 * 23, "or the window less its edges");
  const room = roomOf(DESK, hangOf({ ...DESK, width: 1280 }));
  assert.deepEqual([room.x0, room.x1], [684 - 50, 684 + 572 + 50], "cleared as far each side");
});

// The foot's line wraps to a second and a third where a window is narrow, so its room is
// measured, never taken as one line's.
it("hangs the outline clear of a foot that stands taller than one line, and never nearer", () => {
  assert.equal(hangOf(DESK, 500, 98).y, 900 - 98 - 500, "risen clear of a foot of three lines");
  assert.equal(hangOf(DESK, 500, 98).foot, 98);
  assert.equal(hangOf(DESK, 500, 20).y, 900 - 56 - 500, "and no nearer than a line's room");
  assert.equal(hangOf(DESK, 500, 20).foot, 56);
  assert.equal(
    roomOf(DESK, hangOf(DESK, 2000, 98)).y1,
    900 - 98 + 30,
    "one that scrolls inside itself is cleared no further than that foot's room",
  );
  assert.equal(hangOf(PHONE, 340, 98).y, 844 - 98 - 340, "under a cell too");
});

it("hangs an outline too tall for its room higher, clear of the foot and never under the head", () => {
  assert.equal(hangOf(PHONE, 380).y, 844 - 56 - 380, "as much higher as keeps it off the foot");
  assert.equal(hangOf(DESK, 300).y, 430, "one that fits hangs where the drawing does");
  assert.equal(hangOf(DESK, 2000).y, keepOf(DESK).y1 + 8, "and no higher than the head's words");
});

// A cell that says what it is for and keeps a plan opens taller than a phone has room for
// under it: risen further, its outline covered its own mark and its thread ran through its
// words.
it("never hangs a narrow window's outline over its own cell, however tall: it scrolls instead", () => {
  const perch = keepOf(PHONE).y1 + 126;
  assert.equal(hangOf(PHONE, 500).y, perch + 80, "no higher than leaves the thread its turn");
  assert.equal(hangOf(PHONE, 2000).y, perch + 80);
  const cleared = clearings(PHONE, hangOf(PHONE, 2000));
  assert.equal(seen({ x: 195, y: perch }, PHONE, cleared), true, "its cell stays in sight");
  assert.equal(seen({ x: 195, y: perch + 30 }, PHONE, cleared), true, "and its ring's room");
});

// A phone on its side, or a small tile: narrow enough to hang the outline under its cell, and
// too short to leave it any room there.
it("hangs a short narrow window's outline over its cell sooner than leave it no room", () => {
  const side: Frame = { ...DESK, width: 844, height: 390 };
  const { y } = hangOf(side, 400);
  assert.equal(y, keepOf(side).y1 + 8, "risen to just under the head's words");
  assert.ok(side.height - 56 - y >= 120, `its room is ${side.height - 56 - y} px`);
  const tile: Frame = { ...DESK, width: 900, height: 500 };
  assert.equal(hangOf(tile, 400).y, keepOf(tile).y1 + 8, "and in a tile as short");
});

it("clears the ground under every row of an outline taller than the room the drawing gave it", () => {
  assert.equal(roomOf(DESK, hangOf(DESK, 200)).y1, 670, "a short one keeps the drawing's room");
  assert.equal(roomOf(DESK, hangOf(DESK, 288)).y1, 430 + 288 + 30, "a taller one, past its foot");
  const tallest = hangOf(DESK, 2000);
  assert.equal(
    roomOf(DESK, tallest).y1,
    900 - 56 + 30,
    "and one that scrolls inside itself, no further than the foot's room",
  );
  assert.equal(roomOf(PHONE, hangOf(PHONE, 2000)).y1, 844, "a phone's runs to the window's foot");
});

it("clears the ground under the outline and the head, a side on the window's edge run past it", () => {
  const [room, head] = clearings(DESK, hangOf(DESK));
  assert.deepEqual(room, { x0: 682, y0: 390, x1: 1422, y1: 670 });
  assert.deepEqual(head, { x0: -120, y0: -120, x1: 1560, y1: keepOf(DESK).y1 });
  const [under] = clearings(PHONE, hangOf(PHONE));
  assert.deepEqual(
    [under?.x0, under?.x1, under?.y1],
    [-120, 510, 964],
    "on a phone the room's three sides on the window's edge run past it",
  );
});

it("draws the thread from the cell's ring to just before the outline's name", () => {
  const hang = hangOf(DESK);
  const desk = leaderOf(DESK, hang, { x: 432, y: 540, off: 20 });
  assert.deepEqual(desk.end, { x: 702, y: 449 });
  assert.ok(desk.path.startsWith("M452 540C"), `it starts at the ring: ${desk.path}`);
  assert.ok(desk.path.endsWith(" 702 449"));
  const phone = leaderOf(PHONE, hangOf(PHONE), { x: 195, y: 290, off: 15 });
  assert.ok(phone.path.startsWith("M195 305C"), `it leaves a phone's cell downward: ${phone.path}`);
});

it("glides between two views by its share of the way", () => {
  const to = { z: 1.9, dx: -1000, dy: -200 };
  assert.deepEqual(between(WHOLE, to, 0), WHOLE);
  assert.deepEqual(between(WHOLE, to, 1), to);
  assert.deepEqual(between(WHOLE, to, 0.5), { z: 1.45, dx: -500, dy: -100 });
});

it("sees a mark whose middle is in the window, above where the ground thins out at its foot", () => {
  assert.equal(seen({ x: 700, y: 400 }, DESK, []), true);
  assert.deepEqual(
    [
      { x: -1, y: 400 },
      { x: 1441, y: 400 },
      { x: 700, y: -1 },
      { x: 700, y: 901 },
    ].map((at) => seen(at, DESK, [])),
    [false, false, false, false],
    "none past an edge of the window",
  );
  assert.equal(seen({ x: 700, y: 866 }, DESK, []), true, "the last px the ground is drawn in");
  assert.equal(seen({ x: 700, y: 867 }, DESK, []), false, "under the foot's line nothing shows");
});

it("sees no mark under an opened cell's outline or the head's words, where the ground is cleared", () => {
  const hang = hangOf(DESK, 288);
  const cleared = clearings(DESK, hang);
  assert.equal(seen({ x: hang.x + 200, y: hang.y + 100 }, DESK, cleared), false, "the outline");
  assert.equal(seen({ x: 200, y: 100 }, DESK, cleared), false, "the head's words");
  assert.equal(seen({ x: 432, y: 540 }, DESK, cleared), true, "the opened cell on its perch");
  const narrow = clearings(PHONE, hangOf(PHONE, 300));
  assert.equal(seen({ x: 195, y: 700 }, PHONE, narrow), false, "all under a phone's outline");
  assert.equal(seen({ x: 195, y: 290 }, PHONE, narrow), true, "the cell above it");
});

// A phone's scale of the day lies across the window over the foot's line (day.css), and the
// ground thins out above its band as it does above the foot at a desk: closer, a mark moved
// under the scale would be pressed through it, and one half seen behind its hairs is noise.
it("sees no mark on a phone under the band its scale of the day lies in, over the foot", () => {
  assert.equal(seen({ x: 195, y: 844 - 34 - 44 }, PHONE, []), true, "the last px drawn");
  assert.equal(seen({ x: 195, y: 844 - 34 - 43 }, PHONE, []), false, "under the scale");
  assert.equal(seen({ x: 195, y: 866 }, DESK, []), true, "a desk's foot is where it was");
});

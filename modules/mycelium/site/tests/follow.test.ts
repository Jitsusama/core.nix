// How the view follows the keys: left alone while the mark they are on is in
// sight, and else moved, as near as it was, just far enough to bring that
// mark inside the ground with room for its name, out from under the head's
// words and up off the foot's line, within the bounds every view keeps.
// Where the arrows step once it follows: past the window's edge, and
// nowhere only where the web ends. And what the page says where a key has
// nowhere to go.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { atClosest, holding, stayed, walkedOn } from "../follow.ts";
import type { Frame, Place } from "../layout.ts";
import { onScreen, seen, type View, WHOLE } from "../view.ts";
import { type Reached, walked } from "../walk.ts";
import { clearedAt, type Ground } from "../zoom.ts";

/** A desk's window with the head's ink measured, as the page measures it. */
const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 1416, bottom: 165, inked: 560 },
};
/** The box a web's marks span in that window, as one laid out there does. */
const SPAN = { x0: 130, y0: 110, x1: 1350, y1: 830 };
/** Three times in, the web's middle near the window's. */
const NEAR: View = { z: 3, dx: -1500, dy: -900 };

/** The web in `view` at a desk, or in `frame`. */
const ground = (view: View = NEAR, frame: Frame = DESK): Ground => ({ view, frame, span: SPAN });

/** The place on the web that falls at `at` on screen in `view`. */
const under = (at: Place, view: View = NEAR): Place => ({
  x: (at.x - view.dx) / view.z,
  y: (at.y - view.dy) / view.z,
});

/**
 * Holds the mark that falls at `from` on screen in the view of `on`, and
 * expects it to fall at `to` in the view that answers, as near as before:
 * that view.
 */
function brought(from: Place, to: Place, words: string, on: Ground = ground()): View {
  const place = under(from, on.view);
  const view = holding(on, place);
  const at = onScreen(place, view);
  const off = Math.hypot(at.x - to.x, at.y - to.y);
  assert.ok(off < 1e-6, `${words}: it fell at ${at.x}, ${at.y}, not ${to.x}, ${to.y}`);
  assert.equal(view.z, on.view.z, `${words}: the view went nearer or further`);
  assert.ok(seen(at, on.frame, clearedAt(on.frame, view)), `${words}: it is still out of sight`);
  return view;
}

it("leaves the view as it is while the mark the keys are on is in sight", () => {
  for (const at of [
    { x: 720, y: 450 },
    { x: 8, y: 400 },
    { x: 1436, y: 560 },
    { x: 1350, y: 860 },
    { x: 700, y: 90 },
  ]) {
    assert.equal(holding(ground(), under(at)), NEAR, `a mark at ${at.x}, ${at.y} moved the view`);
  }
  assert.equal(holding(ground(WHOLE), { x: 700, y: 400 }), WHOLE, "the whole web holds every mark");
});

// The scale of the view's steps stands at a desk's right edge, over the foot's line, and the
// ground clears under it: a mark there is one a person can't see.
it("brings a mark out from under the scale of the view's steps, into the room every mark is brought to", () => {
  const to = brought({ x: 1436, y: 700 }, { x: 1170, y: 700 }, "a mark under the scale");
  assert.equal(to.z, NEAR.z, "as near as it was");
  assert.equal(
    clearedAt({ ...DESK, phone: true, width: 390 }, NEAR).length,
    1,
    "a phone draws no scale, and clears no ground for one",
  );
});

it("moves the view sideways just far enough for a mark past an edge and its name's room", () => {
  const right = { x: 1640, y: 450 };
  const view = brought(right, { x: 1170, y: 450 }, "240 px in from the ground's right side");
  assert.equal(view.dy, NEAR.dy, "a mark past the side moved the view up or down too");
  brought({ x: -300, y: 450 }, { x: 270, y: 450 }, "240 px in from its left");
});

it("moves it up or down for a mark above the window or under the foot's line", () => {
  const view = brought({ x: 720, y: 1100 }, { x: 720, y: 796 }, "a name's room over the foot");
  assert.equal(view.dx, NEAR.dx, "a mark past the foot moved the view sideways too");
  brought({ x: 720, y: 880 }, { x: 720, y: 796 }, "in the window, where the ground thins out");
  brought({ x: 900, y: -200 }, { x: 900, y: 132 }, "a name's room under the mark's line");
});

it("brings a mark past a corner in both ways at once", () => {
  const view = brought({ x: 1700, y: 1200 }, { x: 1170, y: 796 }, "past the right and the foot");
  assert.ok(view.dx < NEAR.dx && view.dy < NEAR.dy, "the view moved one way alone");
  brought({ x: -90, y: 1000 }, { x: 270, y: 796 }, "past the left side and the foot");
});

it("brings a mark out from under the head's words the shorter way, beside them or below", () => {
  const cleared = clearedAt(DESK, NEAR);
  assert.ok(!seen({ x: 560, y: 150 }, DESK, cleared), "a mark under the words is in sight");
  // The corner the ground clears under the words, and 48 px past it each way.
  const [beside, below] = [(cleared[0]?.x1 ?? 0) + 48, (cleared[0]?.y1 ?? 0) + 48];
  brought({ x: 560, y: 150 }, { x: beside, y: 150 }, "beside the words, 48 px clear of them");
  brought({ x: 300, y: 180 }, { x: 300, y: below }, "below the words, 48 px clear of them");
  brought({ x: 40, y: 20 }, { x: 270, y: below }, "from the window's corner, below and in");
});

it("clears the whole of a phone's head, and keeps a quarter of a narrow window at each side", () => {
  const phone: Frame = { width: 390, height: 844, phone: true, words: DESK.words };
  const on = ground({ z: 3, dx: -500, dy: -900 }, phone);
  assert.equal(clearedAt(phone, on.view).length, 1, "a phone's head clears as one box");
  brought({ x: 600, y: -40 }, { x: 390 - 12 - 390 / 4, y: 165 + 14 + 48 }, "on a phone", on);
});

it("moves a view no further than its bounds let it, so one near the whole web hardly moves", () => {
  const barely: View = { z: 1.02, dx: -20, dy: -12 };
  // A mark laid out just under the head's words, which a hair closer lifts under them.
  const place = { x: 300, y: 197 };
  const cleared = clearedAt(DESK, barely);
  assert.ok(!seen(onScreen(place, barely), DESK, cleared), "the mark is in sight, proving nothing");
  const view = holding(ground(barely), place);
  const at = onScreen(place, view);
  assert.ok(seen(at, DESK, clearedAt(DESK, view)), "the mark was left out of sight");
  const free = (cleared[0]?.y1 ?? 0) + 48;
  assert.ok(at.y < free, `the view moved as far as one that was free to, to ${at.y} px`);
  assert.equal(view.dx, barely.dx, "and sideways, where it had no need to");
});

it("holds a mark at the web's own edge, where a third of the window still shows the web", () => {
  const far = ground({ z: 6, dx: -700, dy: -600 });
  const view = holding(far, { x: SPAN.x1, y: SPAN.y1 });
  const at = onScreen({ x: SPAN.x1, y: SPAN.y1 }, view);
  assert.ok(Math.hypot(at.x - 1170, at.y - 796) < 1e-6, `it fell at ${at.x}, ${at.y}`);
  assert.equal(view.z, 6);
});

const HERE: Reached = { id: "here", x: 100, y: 100 };
/** A closer view's marks: two in sight, and three out of it, past its edge or under the head. */
const CLOSER: Reached[] = [
  HERE,
  { id: "in sight", x: 180, y: 110 },
  { id: "past the edge", x: 260, y: 90, unseen: true },
  { id: "further past it", x: 400, y: 100, unseen: true },
  { id: "under the head", x: 100, y: 30, unseen: true },
];

it("steps past the window's edge to the nearest mark that way, where none in sight lies there", () => {
  assert.equal(walkedOn("ArrowRight", "here", CLOSER, undefined), "in sight");
  assert.equal(
    walkedOn("ArrowRight", "in sight", CLOSER, undefined),
    "past the edge",
    "with none in sight that way, the nearest out of it",
  );
  assert.equal(walkedOn("ArrowRight", "past the edge", CLOSER, undefined), "further past it");
  assert.equal(walkedOn("ArrowUp", "here", CLOSER, undefined), "under the head");
  assert.equal(
    walkedOn("l", "in sight", CLOSER, undefined),
    "past the edge",
    "by l as by the arrow",
  );
  assert.equal(walked("ArrowRight", "in sight", CLOSER, undefined), null, "the arrows' own stay");
});

it("lands on a mark in sight sooner than a nearer one out of it, though the view follows", () => {
  const marks: Reached[] = [
    HERE,
    { id: "nearer, out of sight", x: 140, y: 100, unseen: true },
    { id: "further, in sight", x: 220, y: 110 },
  ];
  assert.equal(walkedOn("ArrowRight", "here", marks, undefined), "further, in sight");
  assert.equal(
    walkedOn("ArrowLeft", "further, in sight", marks, undefined),
    "here",
    "and from there the one in sight again",
  );
});

it("finds nothing an arrow's way only where the web itself ends", () => {
  assert.equal(walkedOn("ArrowRight", "further past it", CLOSER, undefined), null);
  assert.equal(walkedOn("ArrowDown", "here", CLOSER, undefined), null);
  assert.equal(walkedOn("ArrowLeft", "here", CLOSER, undefined), null);
  assert.equal(
    walkedOn("ArrowRight", "gone", CLOSER, undefined),
    null,
    "nor from a mark not drawn",
  );
  assert.equal(walkedOn("Enter", "here", CLOSER, undefined), null, "nor for a key that walks none");
});

it("comes straight back to the mark a step left, out of sight by then or not", () => {
  const last = { key: "ArrowRight", from: "in sight", to: "past the edge" };
  assert.equal(walkedOn("ArrowLeft", "past the edge", CLOSER, last), "in sight");
  const gone = CLOSER.map((mark) => (mark.id === "in sight" ? { ...mark, unseen: true } : mark));
  assert.equal(walkedOn("ArrowLeft", "past the edge", gone, last), "in sight", "past one in sight");
  assert.equal(walkedOn("h", "past the edge", gone, last), "in sight", "by h as by the arrow");
  assert.equal(
    walked("ArrowLeft", "past the edge", gone, last),
    "here",
    "where the arrows' own walk goes to the nearest in sight",
  );
  const left = gone.filter((mark) => mark.id !== "in sight");
  assert.equal(walkedOn("ArrowLeft", "past the edge", left, last), "here", "nor to one that went");
});

it("says a way that holds no mark for the keys, and says it otherwise at a repeat", () => {
  const first = stayed([1, 0], "Rig The Skiff", "");
  assert.equal(first, "Nothing to the right of Rig The Skiff; the keys stay on it.");
  const again = stayed([1, 0], "Rig The Skiff", first);
  assert.equal(again, "Still nothing to the right of Rig The Skiff; the keys stay on it.");
  assert.equal(stayed([1, 0], "Rig The Skiff", again), first, "a third press says the first's");
  assert.equal(
    stayed([0, -1], "Rig The Skiff", "No cell needs you now."),
    "Nothing above Rig The Skiff; the keys stay on it.",
  );
});

it("says the closest view in words, and says it otherwise at a repeat", () => {
  const first = atClosest("");
  assert.equal(first, "The map goes no closer.");
  assert.equal(atClosest(first), "Still no closer.");
  assert.equal(atClosest(atClosest(first)), first, "a third press says the first's");
  assert.equal(atClosest("No cell needs you now."), first);
});

// Plus with a cell open moved nothing, said nothing and took what the foot last said away.
it("says why plus goes no closer with a cell open, and says it otherwise at a repeat", () => {
  const first = atClosest("", true);
  assert.equal(first, "The map goes no closer while a cell is open.");
  assert.equal(atClosest(first, true), "Still no closer while a cell is open.");
  assert.equal(atClosest(atClosest(first, true), true), first, "a third press says the first's");
  assert.notEqual(first, atClosest(""), "which is not what the closest view says");
});

// The follow a glide owed was taken whether or not the keys' mark was in sight before, so
// a reading that landed in a step he made by hand, with that mark out of sight, pulled the
// view to the keys.
it("owes the keys a follow for what lands in a glide only where their mark was in sight as it began", async () => {
  const follow = await import("../follow.ts");
  const Owed = "Owed" in follow ? follow.Owed : undefined;
  assert.ok(Owed, "nothing says what a glide owes the keys by where their mark was as it began");
  const owed = new Owed();
  owed.begins(false);
  owed.lands();
  assert.equal(owed.taken(), false, "a step by hand, the keys' mark out of sight, owes nothing");
  owed.begins(true);
  assert.equal(owed.taken(), false, "a glide nothing landed in owes nothing");
  owed.lands();
  assert.deepEqual([owed.taken(), owed.taken()], [true, false], "a follow owed is taken once");
  owed.lands();
  owed.begins(false);
  assert.equal(owed.taken(), true, "a follow owed stands though another glide begins");
});

// How the keys walk the map: to the nearest mark within 45 degrees of the
// arrow, by how far along it, or nowhere; and the opposite arrow comes
// straight back. He once said the arrows "seem to pick at random", so the
// rule is one, and written out here.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { nearestThatWay, type Reached, walked, wayOf, wayWords } from "../walk.ts";

const HERE: Reached = { id: "here", x: 100, y: 100 };

it("walks each arrow and h, j, k and l its own way, and no other key", () => {
  assert.deepEqual(
    ["ArrowLeft", "h", "ArrowRight", "l", "ArrowUp", "k", "ArrowDown", "j"].map(wayOf),
    [
      [-1, 0],
      [-1, 0],
      [1, 0],
      [1, 0],
      [0, -1],
      [0, -1],
      [0, 1],
      [0, 1],
    ],
  );
  assert.deepEqual(
    [wayOf("x"), wayOf("constructor"), wayOf("Enter")],
    [undefined, undefined, undefined],
  );
});

it("lands on the mark least far along the way among those within 45 degrees of it", () => {
  const marks: Reached[] = [
    HERE,
    { id: "near but steep", x: 110, y: 130 },
    { id: "ahead", x: 160, y: 120 },
    { id: "further ahead", x: 200, y: 100 },
    { id: "behind", x: 40, y: 100 },
  ];
  assert.equal(nearestThatWay(HERE, [1, 0], marks), "ahead");
  assert.equal(nearestThatWay(HERE, [0, 1], marks), "near but steep");
  assert.equal(nearestThatWay(HERE, [-1, 0], marks), "behind");
  assert.equal(nearestThatWay(HERE, [0, -1], marks), null, "nothing lies above");
});

it("takes a mark exactly on the cone's edge, and none just past it", () => {
  const on: Reached = { id: "on", x: 150, y: 150 };
  const past: Reached = { id: "past", x: 150, y: 151 };
  assert.equal(nearestThatWay(HERE, [1, 0], [HERE, on]), "on");
  assert.equal(nearestThatWay(HERE, [1, 0], [HERE, past]), null);
});

it("comes straight back on the opposite arrow, past a mark nearer that way", () => {
  // From the mark up and right, another lies nearer to the left than the one the step left.
  const marks: Reached[] = [
    HERE,
    { id: "up and right", x: 160, y: 60 },
    { id: "nearer on the way back", x: 130, y: 62 },
  ];
  assert.equal(walked("ArrowRight", "here", marks, undefined), "up and right");
  const last = { key: "ArrowRight", from: "here", to: "up and right" };
  assert.equal(walked("ArrowLeft", "up and right", marks, last), "here", "the step is retraced");
  assert.equal(walked("h", "up and right", marks, last), "here", "by h as by the arrow");
  assert.equal(
    walked("ArrowLeft", "up and right", marks, undefined),
    "nearer on the way back",
    "with no step to retrace, the nearest that way",
  );
  assert.equal(
    walked("ArrowLeft", "up and right", marks, { ...last, to: "elsewhere" }),
    "nearer on the way back",
    "a step that landed elsewhere is no step to retrace",
  );
  const gone = marks.filter((mark) => mark.id !== "here");
  assert.equal(walked("ArrowLeft", "up and right", gone, last), "nearer on the way back");
});

it("never lands on a mark a person can't see, and says none lies that way where only such do", () => {
  const marks: Reached[] = [
    HERE,
    { id: "off the window", x: 160, y: 100, unseen: true },
    { id: "further, in sight", x: 220, y: 110 },
    { id: "under the outline", x: 100, y: 160, unseen: true },
  ];
  assert.equal(nearestThatWay(HERE, [1, 0], marks), "further, in sight", "past the nearer one");
  assert.equal(walked("ArrowRight", "here", marks, undefined), "further, in sight");
  assert.equal(walked("ArrowDown", "here", marks, undefined), null, "nothing in sight lies below");
});

it("walks from a mark out of sight, where a find or an address put the keys, and never back to it", () => {
  const marks: Reached[] = [
    { id: "out of sight", x: 100, y: 100, unseen: true },
    { id: "in sight", x: 160, y: 100 },
  ];
  assert.equal(walked("ArrowRight", "out of sight", marks, undefined), "in sight");
  const last = { key: "ArrowRight", from: "out of sight", to: "in sight" };
  assert.equal(
    walked("ArrowLeft", "in sight", marks, last),
    null,
    "the opposite arrow retraces no step to a mark that can't be seen",
  );
});

it("goes nowhere from a mark that isn't drawn, or for a key that doesn't walk", () => {
  assert.equal(walked("ArrowRight", "gone", [HERE], undefined), null);
  assert.equal(walked("Enter", "here", [HERE], undefined), null);
});

it("says each way in words that come before a name", () => {
  assert.deepEqual(
    (["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"] as const).map((key) =>
      wayWords(wayOf(key) ?? [0, 0]),
    ),
    ["to the left of", "to the right of", "above", "below"],
  );
});

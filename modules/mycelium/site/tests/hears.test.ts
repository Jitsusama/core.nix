// A receptor's lines: one to each cell that listens to it, which is each
// cell on the receptor's own network as the node's records say them, faint
// and thin, and as bright as a feeding is drawn to a cell it fed in the
// last ten minutes. A listener pulls its receptor as a feeding does, is
// drawn with it once either is opened, and counts among those the receptor
// is tied to.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { type Frame, laidOut } from "../layout.ts";
import { linesOf, type Scene, shownOf } from "../scene.ts";
import { WHOLE } from "../view.ts";
import { AT, realm } from "./heard.ts";

// How a receptor's lines are drawn is the web's to say: where it says nothing, each case does.
const web = await import("../web.ts");
const NONE = "the web draws no line from a receptor to a cell that listens to it";
const heardOf = "heardOf" in web && typeof web.heardOf === "function" ? web.heardOf : undefined;

it("ties a receptor to each cell on its own network, and to no other", () => {
  const read = realm();
  assert.ok(read);
  assert.deepEqual(
    (read as { hears?: unknown }).hears,
    [
      { receptor: "calls@kestrel", cell: "BOTH01" },
      { receptor: "mail@kestrel", cell: "BOTH01" },
      { receptor: "mail@kestrel", cell: "MAIL01" },
    ],
    NONE,
  );
  assert.deepEqual(read.wants, [], "none of them was fed");
  assert.deepEqual(read.pairs, [], "and listening is no talk");
});

it("counts a receptor's listeners among those it is tied to, so it is laid out beside them", () => {
  const read = realm();
  assert.ok(read);
  assert.deepEqual(
    ["calls@kestrel", "mail@kestrel"].map((id) => read.marks.get(id)?.degree),
    [1, 2],
    NONE,
  );
  assert.deepEqual(
    web.springsOf(read).map((each) => [each.a, each.b, each.weight]),
    [
      ["calls@kestrel", "BOTH01", 0.5],
      ["mail@kestrel", "BOTH01", 0.5],
      ["mail@kestrel", "MAIL01", 0.5],
    ],
    "a listener pulls its receptor as a feeding does",
  );
  assert.deepEqual(
    web.nearOf(read, "mail@kestrel"),
    new Set(["mail@kestrel", "BOTH01", "MAIL01"]),
    "an opened receptor is drawn with the cells that listen to it",
  );
  assert.ok(web.nearOf(read, "BOTH01").has("calls@kestrel"), "and a cell with what it hears");
});

it("draws a listener's line faint and thin, and a feeding's as bright as ever, each pair once", () => {
  assert.ok(heardOf, NONE);
  const fed = [
    { receptor: "mail@kestrel", cell: "MAIL01", at: AT },
    { receptor: "calls@kestrel", cell: "NONE01", at: AT },
  ];
  const read = realm(fed);
  assert.ok(read);
  assert.deepEqual(heardOf(read), [
    { receptor: "calls@kestrel", cell: "BOTH01", width: 0.7, alpha: 0.5 },
    { receptor: "mail@kestrel", cell: "BOTH01", width: 0.7, alpha: 0.5 },
    { receptor: "mail@kestrel", cell: "MAIL01", width: 0.8, alpha: 0.8 },
    { receptor: "calls@kestrel", cell: "NONE01", width: 0.8, alpha: 0.8 },
  ]);
  assert.equal(read.marks.get("mail@kestrel")?.degree, 2, "a listener it fed is tied to it once");
});

it("paints a dotted line to each cell that listens, in talk's ink, never lit as talk is", () => {
  const read = realm([{ receptor: "mail@kestrel", cell: "MAIL01", at: AT }]);
  assert.ok(read);
  const frame: Frame = {
    width: 1440,
    height: 900,
    phone: false,
    words: { left: 24, right: 1416, bottom: 165 },
  };
  const places = laidOut(web.bodiesOf(read, false), web.springsOf(read), frame);
  const scene: Scene = {
    web: read,
    places,
    frame,
    view: WHOLE,
    open: null,
    cursor: "mail@kestrel",
    found: null,
    settled: true,
  };
  const { strokes } = linesOf(scene, shownOf(scene));
  assert.deepEqual(
    strokes.map((each) => [each.dotted, each.ink, each.width, each.alpha]),
    [
      [true, "talk", 0.7, 0.5],
      [true, "talk", 0.7, 0.5],
      [true, "talk", 0.8, 0.8],
    ],
    NONE,
  );
});

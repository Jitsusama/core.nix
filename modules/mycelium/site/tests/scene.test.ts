// What the map draws of the web as it stands: each mark where the view puts
// it, the lines with their weights, the lit ones last, and the names asked
// for. With a cell open the rest recedes; while a name is being found, what
// wasn't found does.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { laidOut } from "../layout.ts";
import type { Frame } from "../layout.ts";
import {
  askedOf,
  cursorAsked,
  described,
  linesOf,
  type Scene,
  shownOf,
  walkedOf,
} from "../scene.ts";
import { clearings, hangOf, viewOf, WHOLE } from "../view.ts";
import { bodiesOf, nearOf, radiusOf, springsOf, webOf, widthOf } from "../web.ts";
import { realm } from "./realm.ts";

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 1416, bottom: 165 },
};

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);
const places = laidOut(bodiesOf(web, false), springsOf(web), DESK);

/** The realm at rest at a desk, the keys on the drawing's cell, but for what `more` says. */
const scene = (more: Partial<Scene> = {}): Scene => ({
  web,
  places,
  frame: DESK,
  view: WHOLE,
  open: null,
  cursor: drawn.cursor,
  found: null,
  settled: true,
  ...more,
});

const opened = (): Scene => {
  const at = places.get(drawn.cursor);
  assert.ok(at);
  return scene({ open: drawn.cursor, view: viewOf(DESK, at) });
};

it("draws each mark where it was laid out, at its own size, none receding at rest", () => {
  const shown = shownOf(scene());
  assert.equal(shown.size, web.marks.size);
  const here = shown.get(drawn.cursor);
  const at = places.get(drawn.cursor);
  const tenth = (value: number | undefined) => Math.round((value ?? 0) * 10) / 10;
  assert.deepEqual([here?.x, here?.y, here?.recedes], [tenth(at?.x), tenth(at?.y), false]);
  assert.equal(here?.r, radiusOf({ drawn: "idle", degree: here?.mark.degree ?? 0 }, false));
  assert.ok([...shown.values()].every((each) => !each.recedes));
});

it("draws a mark with no place nowhere", () => {
  const some = new Map([...places].slice(0, 10));
  assert.equal(shownOf(scene({ places: some })).size, 10);
});

it("goes in to an opened cell: it sits at its seat, its own drawn larger, the rest receding", () => {
  const shown = shownOf(opened());
  const here = shown.get(drawn.cursor);
  assert.deepEqual([Math.round(here?.x ?? 0), Math.round(here?.y ?? 0)], [432, 540]);
  assert.equal(here?.r, (here?.own ?? 0) * Math.sqrt(1.9), "a cell grows with the view's root");
  const near = nearOf(web, drawn.cursor);
  for (const [id, each] of shown) {
    assert.equal(each.recedes, !near.has(id), `${id} recedes wrongly`);
  }
  const receptor = [...shown.values()].find((each) => each.mark.drawn === "receptor");
  assert.equal(receptor?.r, 4, "a receptor's square keeps its size");
});

it("recedes what a find didn't find", () => {
  const shown = shownOf(scene({ found: new Set([drawn.cursor]) }));
  const back = [...shown.values()].filter((each) => each.recedes);
  assert.equal(back.length, shown.size - 1);
  assert.equal(shown.get(drawn.cursor)?.recedes, false);
});

it("paints a line a pair, a making and a feeding, the cursor's own last and in the tint", () => {
  const { strokes } = linesOf(scene(), shownOf(scene()));
  assert.equal(strokes.length, web.pairs.length + web.makings.length + web.wants.length);
  const lit = strokes.filter((stroke) => stroke.ink === "tint");
  assert.equal(lit.length, web.marks.get(drawn.cursor)?.degree, "each of the cursor's ties");
  assert.ok(
    lit.every((stroke) => stroke.alpha >= 0.75),
    "its ties are never fainter than 0.75",
  );
  const last = strokes.findLastIndex((stroke) => stroke.ink === "talk");
  const first = strokes.findIndex((stroke) => stroke.ink === "tint");
  assert.ok(last < first, "talk that isn't the cursor's lies under what is");
  const dotted = strokes.filter((stroke) => stroke.dotted);
  assert.deepEqual(
    [dotted.length, dotted[0]?.width, dotted[0]?.alpha, dotted[0]?.ink],
    [web.wants.length, 0.8, 0.8, "talk"],
  );
  const gold = strokes.filter((stroke) => stroke.ink === "gold");
  assert.deepEqual([gold.length, gold[0]?.width, gold[0]?.alpha], [web.makings.length, 1.5, 0.9]);
});

it("paints talk as wide as its pair and as bright as it is fresh, the lightest first", () => {
  const { strokes } = linesOf(scene({ cursor: null }), shownOf(scene({ cursor: null })));
  const talk = strokes.filter((stroke) => stroke.ink === "talk" && !stroke.dotted);
  assert.deepEqual(
    talk.map((stroke) => [stroke.width, stroke.alpha]),
    web.pairs.map((pair) => [widthOf(pair.share, false), pair.fresh]),
  );
  const [p, c, q] = talk[0]?.line ?? [];
  assert.deepEqual(c, [((p?.[0] ?? 0) + (q?.[0] ?? 0)) / 2, ((p?.[1] ?? 0) + (q?.[1] ?? 0)) / 2]);
});

it("bends each making off the straight, one way and then the other", () => {
  const { strokes } = linesOf(scene({ cursor: null }), shownOf(scene({ cursor: null })));
  const side = strokes
    .filter((stroke) => stroke.ink === "gold")
    .slice(0, 4)
    .map(({ line: [p, c, q] }) => {
      const cross = (q[0] - p[0]) * (c[1] - p[1]) - (q[1] - p[1]) * (c[0] - p[0]);
      const length = Math.hypot(q[0] - p[0], q[1] - p[1]);
      return Number((cross / length ** 2).toFixed(2));
    });
  assert.deepEqual(
    side,
    [0.16, -0.16, 0.16, -0.16].map((bend) => bend / 1),
    "by 0.16 either way",
  );
});

it("with a cell open, draws its ties half as wide again and recedes every other line", () => {
  const { strokes } = linesOf(opened(), shownOf(opened()));
  const own = web.pairs.filter((pair) => pair.a === drawn.cursor || pair.b === drawn.cursor);
  const lit = strokes.filter((stroke) => stroke.ink === "tint");
  assert.deepEqual(
    lit.map((stroke) => Number(stroke.width.toFixed(4))),
    own.map((pair) => Number((widthOf(pair.share, false) * 1.5).toFixed(4))),
  );
  const rest = web.pairs.filter((pair) => pair.a !== drawn.cursor && pair.b !== drawn.cursor);
  const talk = strokes.filter((stroke) => stroke.ink === "talk" && !stroke.dotted);
  assert.deepEqual(
    talk.map((stroke) => Number(stroke.alpha.toFixed(4))),
    rest.map((pair) => Number((pair.fresh * 0.22).toFixed(4))),
  );
  const elsewhere = scene({ ...opened(), cursor: drawn.asks[1] ?? null });
  const still = linesOf(elsewhere, shownOf(elsewhere)).strokes.filter(
    (stroke) => stroke.ink === "tint",
  );
  assert.equal(still.length, own.length, "the opened cell's ties stay lit as the keys walk on");
});

it("keeps a name off the heavy lines and the makings, and the cursor's off its own ties too", () => {
  const lines = linesOf(scene(), shownOf(scene()));
  assert.ok(lines.heavy.length > web.makings.length * 9 - 1, "nine points a making, and more");
  assert.ok(lines.lit.length > 46, "points along each of the cursor's ties");
});

it("asks for the names of each cell that needs him or is stuck, then the eight busiest", () => {
  const asked = askedOf(scene());
  assert.deepEqual(
    asked.slice(0, 5).map((each) => [each.words, each.note, each.minor]),
    [
      ["Step The Oars", "needs you", false],
      ["Mend The Sails", "needs you", false],
      ["Salt The Stores", "needs you", false],
      ["Plot The Shoals", "stuck", false],
      ["Splice The Lines", "stuck", false],
    ],
  );
  assert.equal(asked.length, 13);
  assert.ok(asked.slice(5).every((each) => each.minor && each.note === ""));
});

it("asks, with a cell open, for its neighbours' names, quietly, and for the found while finding", () => {
  const asked = askedOf(opened());
  assert.equal(asked.length, 12);
  assert.ok(asked.every((each) => each.minor && each.id !== drawn.cursor));
  const found = askedOf(scene({ found: new Set(drawn.stuck) }));
  assert.deepEqual(
    found.map((each) => each.minor),
    [true, true],
  );
});

it("names the cell the keys are on, with how many it talks with and what it says under it", () => {
  assert.deepEqual(cursorAsked(scene()), {
    id: drawn.cursor,
    words: "Mend The Sails",
    note: "needs you",
    minor: false,
    sub: "talks with 46 cells · asks to merge",
  });
  assert.equal(
    cursorAsked(scene({ frame: { ...DESK, phone: true } }))?.sub,
    "",
    "a phone has no room",
  );
  assert.equal(cursorAsked(opened()), undefined, "an opened cell is named by its outline");
  const walked = cursorAsked({ ...opened(), cursor: drawn.asks[1] ?? null });
  assert.deepEqual([walked?.words, walked?.note, walked?.sub], ["Salt The Stores", "", ""]);
  assert.equal(cursorAsked(scene({ cursor: "ENDED0" })), undefined, "a husk has no name");
  assert.equal(cursorAsked(scene({ cursor: null })), undefined);
});

it("says each mark to a screen reader: its name, how it stands, how many it talks with", () => {
  const said = (id: string) =>
    described(web.marks.get(id) ?? { id, drawn: "husk", degree: 0, cell: null });
  assert.equal(said(drawn.cursor), "Mend The Sails, needs you, talks with 46 cells");
  assert.equal(said("ENDED0"), "A cell that has ended");
  assert.equal(said("calls@kestrel"), "calls, a receptor, talks with 3 cells");
  const silent = [...web.marks.values()].find((mark) => mark.drawn === "silent");
  assert.ok(
    described(silent ?? { id: "", drawn: "husk", degree: 0, cell: null }).endsWith(
      ", talks with no one",
    ),
  );
});

it("walks every mark at rest, each one in sight", () => {
  const at = scene();
  const walked = walkedOf(at, shownOf(at), []);
  assert.equal(walked.length, web.marks.size);
  assert.ok(walked.every((each) => each.unseen !== true));
});

it("walks an opened cell's own, and of them only those in the window and off the cleared ground", () => {
  const at = opened();
  const shown = shownOf(at);
  const cleared = clearings(DESK, hangOf(DESK, 288));
  const walked = walkedOf(at, shown, cleared);
  const own = nearOf(web, drawn.cursor);
  assert.deepEqual(new Set(walked.map((each) => each.id)), own, "its own and no other");
  const unseen = walked.filter((each) => each.unseen === true);
  assert.ok(unseen.length > 0, "the busiest cell's own run past the window once it is drawn large");
  assert.ok(unseen.length < walked.length - 1, "and some are in sight");
  for (const each of walked) {
    const off = each.x < 0 || each.x > DESK.width || each.y < 0 || each.y > DESK.height - 34;
    const under = cleared.some(
      (box) => each.x > box.x0 && each.x < box.x1 && each.y > box.y0 && each.y < box.y1,
    );
    assert.equal(each.unseen === true, off || under, `${each.id} at ${each.x}, ${each.y}`);
  }
  assert.equal(walked.find((each) => each.id === drawn.cursor)?.unseen, undefined, "itself seen");
});

it("walks from the mark the keys are on though it fell back, never to it", () => {
  const other = [...web.marks.keys()].find((id) => !nearOf(web, drawn.cursor).has(id));
  assert.ok(other);
  const at = { ...opened(), cursor: other };
  const walked = walkedOf(at, shownOf(at), []);
  assert.equal(walked.find((each) => each.id === other)?.unseen, true);
  assert.equal(walked.length, nearOf(web, drawn.cursor).size + 1);
});

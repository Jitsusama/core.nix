// The map as its marks alone: with names hidden the scene asks for no name
// at rest, with a cell open or while one is being found, and says only the
// one the keys or the pointer are on, with no line of facts under it. That
// the key hides them, keeps the choice and says so is the live test's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { laidOut } from "../layout.ts";
import { askedOf, cursorAsked, linesOf, type Scene, saidOf, shownOf } from "../scene.ts";
import { viewOf, WHOLE } from "../view.ts";
import { bodiesOf, springsOf } from "../web.ts";
import { DESK, made as drawn, web, wide } from "./fleet-said.ts";

assert.ok(web);
const places = laidOut(bodiesOf(web, false), springsOf(web), DESK);

/** The fleet at a desk with its names hidden, the keys on no cell, but for what `more` says. */
const scene = (more: Partial<Scene> = {}): Scene => ({
  web,
  places,
  frame: DESK,
  view: WHOLE,
  open: null,
  cursor: null,
  found: null,
  settled: true,
  bare: true,
  ...more,
});

/** Each name `of` says, placed as the page places them. */
const said = (of: Scene) => {
  const shown = shownOf(of);
  const on = { shown, lines: linesOf(of, shown), room: null, kept: new Map<string, number>() };
  return saidOf(of, { ...on, wide }).said;
};

it("asks for no name with names hidden: at rest, closer, with a cell open, while one is found", () => {
  const at = places.get(drawn.cursor);
  assert.ok(at);
  const closer = scene({ view: { z: 3, dx: -1280, dy: -800 } });
  const scenes = {
    "at rest": scene(),
    closer,
    "with a cell open": scene({ open: drawn.cursor, view: viewOf(DESK, at) }),
    "while one is found": scene({ found: new Set(drawn.asks) }),
  };
  for (const [when, each] of Object.entries(scenes)) {
    assert.deepEqual(askedOf(each, shownOf(each)), [], `${when}, a name is asked for`);
  }
  assert.ok(askedOf(scene({ bare: false })).length > 8, "shown again, they are asked for as ever");
});

it("says nothing at all with names hidden and no cell held", () => {
  assert.deepEqual(said(scene()), []);
  assert.ok(said(scene({ bare: false })).length > 5, "with names shown, the map says some");
});

it("still says the one name the keys or the pointer are on, with no line under it", () => {
  const [first] = drawn.asks;
  assert.ok(first);
  const own = cursorAsked(scene({ cursor: first }));
  assert.deepEqual(
    [own?.words, own?.note, own?.sub],
    [web.marks.get(first)?.cell?.short, "needs you", ""],
    "its name and that it needs him, and no line of facts",
  );
  assert.notEqual(cursorAsked(scene({ cursor: first, bare: false }))?.sub, "");
  const names = said(scene({ cursor: first }));
  assert.deepEqual(
    names.map((each) => [each.asked.id, each.here, each.sub]),
    [[first, true, ""]],
    "one name stands on the map, the keys' own",
  );
});

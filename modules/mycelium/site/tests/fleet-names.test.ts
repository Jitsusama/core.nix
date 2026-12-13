// The names on a fleet's realm, the shape Joel's own has: 131 cells, 120 of
// them named in 40 to 75 characters, a dense middle of twenty, nine that need
// him. On 12 December 2026 he opened the map on it and said "text hides most
// of the network": seventeen names lay whole across the middle. These hold
// the whole of the naming, from the web to each name's box, at the whole web
// and closer, with each word as wide as its letters.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { type Frame, groundOf, inOrder, keepOf, laidOut } from "../layout.ts";
import type { Run } from "../lines.ts";
import { linesOf, type Scene, saidOf, shownOf } from "../scene.ts";
import { type View, viewOf, WHOLE } from "../view.ts";
import { bodiesOf, springsOf, webOf } from "../web.ts";
import { about, middleOf, spanOf } from "../zoom.ts";
import { FLEET } from "./fleet.ts";
import { fleet } from "./fleet-read.ts";

/** A word that opens with a capital, as each of a name in Title Case does. */
const CAPITAL = /^[A-Z]/u;

const made = fleet();
const web = webOf(made.now);
assert.ok(web);

/** His desk's two windows, the head's words where the page sets them. */
const WIDE: Frame = {
  width: 1728,
  height: 1000,
  phone: false,
  words: { left: 24, right: 520, bottom: 165 },
};
const DESK: Frame = { ...WIDE, width: 1280, height: 800 };

/** How wide words draw, near enough: the serif at 7.2 px a letter, the mono at 7.5. */
const wide = (asked: { words: string; note: string }, classes: string): number =>
  (classes === "sub" ? 7.5 : 7.2) * asked.words.length +
  (asked.note === "" ? 0 : 8 + 6.4 * asked.note.length);

/** The fleet's names as said in `frame`, in `view`, with what they stand among. */
function said(frame: Frame, view: View = WHOLE, cursor: string | null = made.cursor) {
  assert.ok(web);
  const places = laidOut(bodiesOf(web, frame.phone), springsOf(web), frame);
  const scene: Scene = { web, places, frame, view, open: null, cursor, found: null, settled: true };
  const shown = shownOf(scene);
  const lines = linesOf(scene, shown);
  const { said: names } = saidOf(scene, { shown, lines, room: null, kept: new Map(), wide });
  return { names, shown, lines, places, scene };
}

/** Whether the run `[x0, y0, x1, y1]` passes through `box`. */
function crosses([x0, y0, x1, y1]: Run, box: { x0: number; y0: number; x1: number; y1: number }) {
  let [from, to] = [0, 1];
  for (const [start, by, least, most] of [
    [x0, x1 - x0, box.x0, box.x1],
    [y0, y1 - y0, box.y0, box.y1],
  ] as const) {
    if (by === 0) {
      if (start < least || start > most) {
        return false;
      }
    } else {
      const [one, other] = [(least - start) / by, (most - start) / by];
      from = Math.max(from, Math.min(one, other));
      to = Math.min(to, Math.max(one, other));
    }
  }
  return from <= to;
}

it("is a fleet's size and shape", () => {
  const cells = [...web.marks.values()].filter((mark) => mark.cell !== null);
  assert.equal(cells.length, FLEET.cells);
  assert.equal(web.pairs.length, FLEET.pairs);
  const long = cells.filter((mark) => {
    const { length } = mark.cell?.short ?? "";
    return length >= 40 && length <= 75;
  });
  assert.equal(long.length, 120, "names of 40 to 75 characters");
  const words = long.flatMap((mark) => (mark.cell?.short ?? "").split(" "));
  assert.ok(
    words.every((word) => CAPITAL.test(word)),
    "each word of them capitalised",
  );
  assert.equal(cells.filter((mark) => mark.cell?.standing === "asks").length, FLEET.needs.length);
  const busy = cells.filter((mark) => mark.degree >= 10).length;
  assert.ok(busy >= FLEET.middle && busy < FLEET.middle + 4, `${busy} cells talk with ten or more`);
  assert.equal(cells.filter((mark) => mark.degree === 0).length, 70, "and its silent");
});

for (const [name, frame] of [
  ["1728 by 1000", WIDE],
  ["1280 by 800", DESK],
] as const) {
  it(`says no name over a heavy line, a mark or another name at ${name}, but the cursor's own`, () => {
    const { names, shown, lines } = said(frame);
    const standing = names.filter((each) => each.named.id !== made.cursor);
    assert.ok(standing.length >= 6, `only ${standing.length} names stand`);
    for (const { named, asked } of standing) {
      const over = lines.heavy.filter((run) => crosses(run, named.box));
      assert.equal(over.length, 0, `${asked.words} lies over ${over.length} heavy lines`);
      const marks = [...shown.values()].filter(
        (mark) =>
          mark.x + mark.r > named.box.x0 &&
          mark.x - mark.r < named.box.x1 &&
          mark.y + mark.r > named.box.y0 &&
          mark.y - mark.r < named.box.y1,
      );
      assert.equal(marks.length, 0, `${asked.words} lies over ${marks.length} marks`);
    }
    for (const [at, one] of names.entries()) {
      for (const other of names.slice(at + 1)) {
        const apart =
          one.named.box.x1 <= other.named.box.x0 ||
          other.named.box.x1 <= one.named.box.x0 ||
          one.named.box.y1 <= other.named.box.y0 ||
          other.named.box.y1 <= one.named.box.y0;
        assert.ok(apart, `${one.asked.words} meets ${other.asked.words}`);
      }
    }
  });

  it(`says each cell that needs him at ${name}, short, and none past the ground`, () => {
    const { names } = said(frame, WHOLE, null);
    const urgent = names.filter((each) => !each.asked.minor);
    assert.deepEqual(
      urgent.map((each) => each.named.id).sort(inOrder),
      [...made.asks].sort(inOrder),
      "all nine, the keys on none of them",
    );
    const [ground, keep] = [groundOf(frame), keepOf(frame)];
    for (const { named, asked } of names) {
      assert.ok(asked.words.length <= 28, `${asked.words} is not short`);
      const inside =
        named.box.x0 >= ground.x0 - 4 &&
        named.box.x1 <= ground.x1 + 4 &&
        named.box.y0 >= ground.y0 - 6 &&
        named.box.y1 <= ground.y1 + 6;
      assert.ok(inside, `${asked.words} leaves the ground: ${JSON.stringify(named.box)}`);
      assert.ok(
        !(named.box.x0 < keep.x1 && named.box.y0 < keep.y1),
        `${asked.words} is under the head`,
      );
    }
    const led = urgent.filter((each) => each.named.lead !== undefined);
    assert.ok(led.length > 0, "one of the dense middle stands off it, on a leader");
    assert.ok(led.length < urgent.length, "and one in open ground stands by its mark");
  });

  it(`says more quiet names the closer the view at ${name}, each still clear`, () => {
    const whole = said(frame, WHOLE, null);
    const ground = { view: WHOLE, frame, span: spanOf(whole.places.values()) };
    const quiet = [whole.names.filter((each) => each.asked.minor).length];
    for (const z of [2.25, 4]) {
      const { names, lines, shown } = said(frame, about(ground, middleOf(frame), z), null);
      const minor = names.filter((each) => each.asked.minor);
      quiet.push(minor.length);
      for (const { named, asked } of minor) {
        const over = lines.heavy.filter((run) => crosses(run, named.box));
        assert.equal(over.length, 0, `${z} times in, ${asked.words} lies over a heavy line`);
        const mark = shown.get(named.id);
        assert.ok(mark, `${asked.words} names a mark not drawn`);
        const far = Math.hypot(
          Math.max(named.box.x0 - mark.x, 0, mark.x - named.box.x1),
          Math.max(named.box.y0 - mark.y, 0, mark.y - named.box.y1),
        );
        assert.ok(far <= mark.r + 1 + 18 + 4, `${asked.words} stands ${far} px off its mark`);
      }
    }
    const [one, two, four] = quiet;
    assert.ok(one !== undefined && two !== undefined && four !== undefined);
    assert.ok(
      two > one + 3,
      `the whole web said ${one} quiet names, ${two} a little over twice in`,
    );
    assert.ok(four > one, `and ${four} four times in, where far fewer cells are in view`);
  });
}

it("lets the cursor's own name lie over a mark that talks with no one, and no standing name", () => {
  const { names, shown } = said(DESK);
  const silent = [...shown.values()].filter((each) => each.mark.drawn === "silent");
  const under = (box: { x0: number; y0: number; x1: number; y1: number }) =>
    silent.filter(
      (mark) => mark.x > box.x0 && mark.x < box.x1 && mark.y > box.y0 && mark.y < box.y1,
    );
  for (const { named, asked, here } of names) {
    assert.ok(here || under(named.box).length === 0, `${asked.words} lies over a silent mark`);
  }
  const own = names.find((each) => each.here);
  assert.ok(own, "the cursor's own is said");
  const talking = [...shown.values()].filter(
    (each) =>
      each.mark.drawn !== "silent" &&
      each.x + each.r > own.named.box.x0 &&
      each.x - each.r < own.named.box.x1 &&
      each.y + each.r > own.named.box.y0 &&
      each.y - each.r < own.named.box.y1,
  );
  assert.deepEqual(talking, [], "and over no mark that talks");
});

it("names an opened cell's neighbours over marks that stepped back, and over none that stand", () => {
  assert.ok(web);
  const places = laidOut(bodiesOf(web, false), springsOf(web), WIDE);
  const at = places.get(made.cursor);
  assert.ok(at);
  const scene: Scene = {
    web,
    places,
    frame: WIDE,
    view: viewOf(WIDE, at),
    open: made.cursor,
    cursor: made.cursor,
    found: null,
    settled: true,
  };
  const shown = shownOf(scene);
  const { said: names } = saidOf(scene, {
    shown,
    lines: linesOf(scene, shown),
    room: null,
    kept: new Map(),
    wide,
  });
  assert.ok(names.length > 3, `only ${names.length} of its neighbours are named`);
  for (const { named, asked } of names) {
    const stand = [...shown.values()].filter(
      (mark) =>
        !mark.recedes &&
        mark.x + mark.r > named.box.x0 &&
        mark.x - mark.r < named.box.x1 &&
        mark.y + mark.r > named.box.y0 &&
        mark.y - mark.r < named.box.y1,
    );
    assert.deepEqual(stand, [], `${asked.words} lies over a mark of the opened cell's own`);
  }
});

it("says the cursor's long name whole at a desk, and cut to fit a phone's ground", () => {
  const long = [...web.marks.values()].find(({ cell, degree }) => {
    const { length } = cell?.short ?? "";
    return degree > 0 && length > 40 && length <= 64;
  });
  assert.ok(long, "a cell that talks has a name of 41 to 64 characters");
  const desk = said(WIDE, WHOLE, long.id).names.find((each) => each.named.id === long.id);
  assert.equal(desk?.asked.words, long.cell?.short);
  assert.ok(desk?.sub.startsWith("talks with "), "with its line of facts under it");
  const phone: Frame = {
    width: 390,
    height: 844,
    phone: true,
    words: { left: 23, right: 367, bottom: 150 },
  };
  const own = said(phone).names.find((each) => each.named.id === made.cursor);
  assert.ok(own, "a phone still names the cell the keys are on");
  assert.ok(own.asked.words.endsWith("..."), `${own.asked.words} is cut`);
  const ground = groundOf(phone);
  assert.ok(own.named.box.x0 >= ground.x0 - 4 && own.named.box.x1 <= ground.x1 + 4);
});

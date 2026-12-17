// A mark as it is painted on a canvas, where a web has more marks than the
// page keeps an element each for: each way a mark stands painted as
// marks.css draws its element, the ring a cell wears for needing him or
// being stuck, a busy mark painted over a small one, and how far a mark's
// ink reaches, which is what decides whether it is painted at all.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  type Dot,
  type DotInks,
  dashesOf,
  dotsOf,
  paintDot,
  reachOf,
  ringOf,
  shapeOf,
} from "../dots.ts";
import { shownOf } from "../scene.ts";
import { laidOut } from "../layout.ts";
import { WHOLE } from "../view.ts";
import { bodiesOf, type Drawn, type Mark, RING_LENGTH, springsOf, webOf } from "../web.ts";
import { DESK } from "./ground.ts";
import { realm } from "./realm.ts";

const INKS: DotInks = {
  strong: "strong",
  ground: "ground",
  muted: "muted",
  gold: "gold",
  person: "person",
  alert: "alert",
};

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);
const places = laidOut(bodiesOf(web, false), springsOf(web), DESK);
const shown = shownOf({
  web,
  places,
  frame: DESK,
  view: WHOLE,
  open: null,
  cursor: null,
  found: null,
  settled: true,
});

/** A dot of radius 10 at (100, 100) that stands as `more` says. */
const dot = (more: Partial<Dot> = {}): Dot => ({
  x: 100,
  y: 100,
  r: 10,
  drawn: "idle",
  ring: "",
  recedes: false,
  ...more,
});

/** What a pen was asked to do, in order: each fill and stroke with the ink and alpha it had. */
interface Told {
  readonly did: "fill" | "stroke";
  readonly ink: string;
  readonly alpha: number;
  readonly width: number;
  readonly dash: readonly number[];
  /** The radius of the arc traced, or the side of the square. */
  readonly size: number;
}

/** A pen that paints nothing and keeps what it was told, as far as a mark is painted by. */
function pen(): { readonly pen: CanvasRenderingContext2D; readonly told: Told[] } {
  const told: Told[] = [];
  const state = { size: 0, dash: [] as number[] };
  const keeps = {
    globalAlpha: 1,
    fillStyle: "",
    strokeStyle: "",
    lineWidth: 1,
    lineDashOffset: 0,
    beginPath(): void {
      state.size = 0;
    },
    arc(_x: number, _y: number, r: number): void {
      state.size = r;
    },
    roundRect(_x: number, _y: number, side: number): void {
      state.size = side;
    },
    setLineDash(dash: number[]): void {
      state.dash = dash;
    },
    fill(): void {
      told.push({
        did: "fill",
        ink: keeps.fillStyle,
        alpha: keeps.globalAlpha,
        width: 0,
        dash: [],
        size: state.size,
      });
    },
    stroke(): void {
      told.push({
        did: "stroke",
        ink: keeps.strokeStyle,
        alpha: keeps.globalAlpha,
        width: keeps.lineWidth,
        dash: state.dash,
        size: state.size,
      });
    },
  };
  // A stand-in for the pen, holding only what a mark is painted with.
  return { pen: keeps as unknown as CanvasRenderingContext2D, told };
}

/** What painting `each` tells a pen, its ring standing 5 px off. */
const painted = (each: Dot): Told[] => {
  const on = pen();
  paintDot(on.pen, each, INKS, 5);
  return on.told;
};

it("paints a cell at work filled, and one resting hollow with the ground behind it", () => {
  assert.deepEqual(painted(dot({ drawn: "moving" })), [
    { did: "fill", ink: "strong", alpha: 1, width: 0, dash: [], size: 10 },
  ]);
  assert.deepEqual(painted(dot({ drawn: "idle" })), [
    { did: "fill", ink: "ground", alpha: 1, width: 0, dash: [], size: 10 - 1.25 / 2 },
    { did: "stroke", ink: "strong", alpha: 1, width: 1.25, dash: [], size: 10 },
  ]);
});

it("paints a cell that talks with no one as a faint ring with nothing in it", () => {
  assert.deepEqual(painted(dot({ drawn: "silent" })), [
    { did: "stroke", ink: "muted", alpha: 0.55, width: 1, dash: [], size: 10 },
  ]);
});

it("paints a cell out of reach as a ring cut in two, however large it is", () => {
  const [, ring] = painted(dot({ drawn: "unreached", r: 20 }));
  const round = 2 * Math.PI * 20;
  assert.deepEqual(ring?.dash, [(32 * round) / RING_LENGTH, (18 * round) / RING_LENGTH]);
  assert.equal(RING_LENGTH, 100, "two dashes and two gaps go once round");
  assert.deepEqual(dashesOf(shapeOf("unreached"), 20).offset, (3.5 * round) / RING_LENGTH);
});

it("paints a husk dotted in gold, and a receptor as a square that keeps to its radius", () => {
  const [, husk] = painted(dot({ drawn: "husk" }));
  assert.deepEqual([husk?.ink, husk?.dash], ["gold", [1.5, 1.5]]);
  const [inside, edge] = painted(dot({ drawn: "receptor" }));
  assert.deepEqual([inside?.ink, edge?.ink, edge?.size], ["ground", "gold", 17]);
});

it("leaves the pen with no dashes after a dashed mark, so the next is whole", () => {
  const on = pen();
  paintDot(on.pen, dot({ drawn: "husk" }), INKS, 5);
  paintDot(on.pen, dot({ drawn: "idle" }), INKS, 5);
  assert.deepEqual(on.told.at(-1)?.dash, []);
});

it("rings a cell that needs him in his colour and a stuck one in alarm, off its edge", () => {
  const asks = painted(dot({ ring: "asks" })).at(-1);
  assert.deepEqual(asks, {
    did: "stroke",
    ink: "person",
    alpha: 1,
    width: 2.25,
    dash: [],
    size: 15,
  });
  assert.equal(painted(dot({ ring: "stuck" })).at(-1)?.ink, "alert");
});

it("fades a mark that stepped back as one thing, its fill ending where its stroke begins", () => {
  const told = painted(dot({ recedes: true, ring: "asks" }));
  assert.deepEqual(
    told.map((each) => each.alpha),
    [0.3, 0.3, 0.3],
  );
  const [inside, edge] = told;
  assert.equal((inside?.size ?? 0) + (edge?.width ?? 0) / 2, edge?.size);
  assert.equal(painted(dot({ drawn: "silent", recedes: true }))[0]?.alpha, 0.3 * 0.55);
});

it("has a way to paint every way a mark is drawn", () => {
  const ways: Drawn[] = ["moving", "idle", "silent", "unreached", "husk", "receptor"];
  for (const way of ways) {
    assert.ok(painted(dot({ drawn: way })).length > 0, way);
  }
});

it("gives a cell the ring its standing asks for, and a receptor none for asking", () => {
  const cell = (standing: string, receptor = false): Mark => {
    const some = [...web.marks.values()].find((mark) => mark.cell !== undefined);
    assert.ok(some?.cell);
    return { ...some, cell: { ...some.cell, standing, receptor } } as Mark;
  };
  assert.equal(ringOf(cell("asks")), "asks");
  assert.equal(ringOf(cell("asks", true)), "");
  assert.equal(ringOf(cell("stuck")), "stuck");
  assert.equal(ringOf(cell("works")), "");
});

it("paints every mark shown, the smallest first, each where and as large as it is shown", () => {
  const dots = dotsOf(shown.values());
  assert.equal(dots.length, shown.size);
  const sizes = [...shown.values()].map((each) => each.own).sort((one, other) => one - other);
  const byPlace = new Map([...shown.values()].map((each) => [`${each.x} ${each.y}`, each]));
  assert.deepEqual(
    dots.map((each) => byPlace.get(`${each.x} ${each.y}`)?.own),
    sizes,
  );
  for (const each of dots) {
    const from = byPlace.get(`${each.x} ${each.y}`);
    assert.deepEqual(
      [each.r, each.drawn, each.recedes, each.ring],
      [from?.r, from?.mark.drawn, from?.recedes, from === undefined ? "" : ringOf(from.mark)],
    );
  }
});

it("says how far a mark's ink reaches: past its edge, and past its ring where it wears one", () => {
  assert.equal(reachOf(dot(), 5), 11);
  assert.equal(reachOf(dot({ ring: "stuck" }), 5), 10 + 5 + 2.25);
});

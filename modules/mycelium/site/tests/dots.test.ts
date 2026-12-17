// A mark as it is painted on a canvas, where a web has more marks than the
// page keeps an element each for: each way a mark stands painted as
// marks.css draws its element, the ring a cell wears for needing him or
// being stuck, the cap and the bud a mark wears past its rings, a busy mark
// painted over a small one, and how far a mark's ink reaches, which is
// what decides whether it is painted at all.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { wornOf } from "../buds.ts";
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

/** When the cap and the bud tried here were worn. */
const AT = "2026-12-17T12:00:00Z";

/** A mark drawn as `way`, with nothing else known of it. */
const stands = (way: Drawn): Mark => ({ id: "M", drawn: way, degree: 3 });

/** A dot of radius 10 at (100, 100) that stands as `more` says. */
const dot = (more: Partial<Dot> = {}): Dot => ({
  x: 100,
  y: 100,
  r: 10,
  drawn: "idle",
  ring: "",
  worn: [],
  recedes: false,
  ...more,
});

// A path as the pen is given one: node has no canvas, so this keeps what it was made of.
class Path {
  readonly d: string;
  constructor(d: string) {
    this.d = d;
  }
}
Object.assign(globalThis, { Path2D: Path });

/** What a pen was asked to do, in order: each fill and stroke with the ink and alpha it had. */
interface Told {
  readonly did: "fill" | "stroke";
  readonly ink: string;
  readonly alpha: number;
  readonly width: number;
  readonly dash: readonly number[];
  /** The radius of the arc traced, or the side of the square. */
  readonly size: number;
  /** The path painted, where one was given, where the pen then stood, and its line's ends. */
  readonly path?: string;
  readonly at?: readonly [number, number];
  readonly cap?: string;
}

/** A pen that paints nothing and keeps what it was told, as far as a mark is painted by. */
function pen(): { readonly pen: CanvasRenderingContext2D; readonly told: Told[] } {
  const told: Told[] = [];
  const state = { size: 0, dash: [] as number[], at: [0, 0] as [number, number] };
  const given = (path: Path | undefined): Partial<Told> =>
    path === undefined ? {} : { path: path.d, at: [...state.at], cap: keeps.lineCap };
  const keeps = {
    globalAlpha: 1,
    fillStyle: "",
    strokeStyle: "",
    lineWidth: 1,
    lineDashOffset: 0,
    lineCap: "butt",
    translate(x: number, y: number): void {
      state.at = [state.at[0] + x, state.at[1] + y];
    },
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
    fill(path?: Path): void {
      told.push({
        did: "fill",
        ink: keeps.fillStyle,
        alpha: keeps.globalAlpha,
        width: 0,
        dash: [],
        size: state.size,
        ...given(path),
      });
    },
    stroke(path?: Path): void {
      told.push({
        did: "stroke",
        ink: keeps.strokeStyle,
        alpha: keeps.globalAlpha,
        width: keeps.lineWidth,
        dash: state.dash,
        size: state.size,
        ...given(path),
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

it("paints the cap and the bud a mark wears in its own strong ink, about its middle", () => {
  const both = { landed: { count: 2, last: AT }, budded: true } as const;
  const worn = wornOf({ ...stands("moving"), ...both }, 10, 7.6);
  assert.deepEqual(
    worn.map((each) => each.name),
    ["cap", "bud", "bud-tip"],
  );
  const [, cap, bud, tip] = painted(dot({ drawn: "moving", worn }));
  const about = { ink: "strong", alpha: 1, at: [100, 100] };
  // The cap and the bud's round tip are filled; its hypha is a line, with round ends.
  assert.deepEqual(
    [cap, bud, tip].map((each) => [each?.did, each?.path, each?.cap]),
    [
      ["fill", worn[0]?.d, "butt"],
      ["stroke", worn[1]?.d, "round"],
      ["fill", worn[2]?.d, "butt"],
    ],
  );
  for (const each of [cap, bud, tip]) {
    assert.deepEqual({ ink: each?.ink, alpha: each?.alpha, at: each?.at }, about);
  }
  assert.equal(bud?.width, 1.6);
});

it("leaves the pen where it was and its lines' ends square after what a mark wears", () => {
  const on = pen();
  const worn = wornOf({ ...stands("idle"), budded: true }, 10, 7.6);
  paintDot(on.pen, dot({ worn }), INKS, 5);
  paintDot(on.pen, dot({ drawn: "husk", worn: wornOf(stands("husk"), 10, 7.6) }), INKS, 5);
  assert.equal(on.pen.lineCap, "butt", "a husk's dashes would else end round");
  const back = pen();
  paintDot(back.pen, dot({ x: 40, y: 60, worn }), INKS, 5);
  paintDot(back.pen, dot({ x: 40, y: 60, worn }), INKS, 5);
  assert.deepEqual(back.told.at(-1)?.at, [40, 60], "the second was painted where the first was");
});

it("fades what a mark that stepped back wears with it", () => {
  const worn = wornOf({ ...stands("moving"), landed: { count: 1, last: AT } }, 10, 7.6);
  const told = painted(dot({ drawn: "silent", recedes: true, worn }));
  assert.deepEqual(
    told.map((each) => each.alpha),
    [0.3 * 0.55, 0.3],
  );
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
  const dots = dotsOf(shown.values(), 7.6);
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
    assert.deepEqual(each.worn, from === undefined ? [] : wornOf(from.mark, from.r, 7.6));
  }
});

it("says how far a mark's ink reaches: past its edge, and past its ring where it wears one", () => {
  assert.equal(reachOf(dot(), 5), 11);
  assert.equal(reachOf(dot({ ring: "stuck" }), 5), 10 + 5 + 2.25);
});

it("reaches past everything a mark wears, on a receptor's corner too", () => {
  const both = { landed: { count: 1, last: AT }, budded: true } as const;
  for (const way of ["moving", "receptor"] as const) {
    for (const r of [2, 6, 14, 30]) {
      const worn = wornOf({ ...stands(way), ...both }, r, 7.6);
      const reach = reachOf(dot({ r, drawn: way, worn }), 3.6);
      // Every number of a path is a place on it or a size no larger than it reaches.
      const furthest = Math.max(
        ...worn
          .flatMap((each) => (each.d.match(/-?\d+(\.\d+)?/gu) ?? []).map(Number))
          .map(Math.abs),
      );
      assert.ok(reach >= furthest * Math.SQRT2, `${way} of ${r}: ${reach} < ${furthest}`);
    }
  }
});

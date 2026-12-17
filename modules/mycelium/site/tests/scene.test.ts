// What the map draws of the web as it stands: each mark where the view puts
// it, the lines with their weights, the lit ones last, and the names asked
// for. With a cell open the rest recedes; while a name is being found, what
// wasn't found does.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { keepOf, laidOut } from "../layout.ts";
import type { Frame } from "../layout.ts";
import { unlitOf } from "../layer.ts";
import { litOf, strainBarbs, waitRings } from "../lit.ts";
import { askedOf, cursorAsked, linesOf, type Scene, saidOf, shownOf, walkedOf } from "../scene.ts";
import { clearings, hangOf, roomOf, viewOf, WHOLE } from "../view.ts";
import { bodiesOf, nearOf, radiusOf, springsOf, webOf, widthOf } from "../web.ts";
import { described } from "../words.ts";
import { fleet } from "./fleet-read.ts";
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

/** Where the keys can stand for the lit lines to be told from the rest: nowhere, and on each cell that asks. */
const STANDS: readonly (string | null)[] = [null, drawn.cursor, ...drawn.asks];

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

it("goes in to an opened cell: it sits on its perch, its own drawn larger, the rest receding", () => {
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

it("gives the lit lines alone as the last of all the lines, wherever the keys are", () => {
  for (const cursor of STANDS) {
    for (const each of [scene({ cursor }), { ...opened(), cursor }]) {
      const shown = shownOf(each);
      const { strokes, unlit } = linesOf(each, shown);
      assert.deepEqual(litOf(each, shown), strokes.slice(unlit), `the keys on ${cursor}`);
      assert.ok(strokes.slice(0, unlit).every((stroke) => stroke.ink !== "tint"));
    }
  }
  const lit = litOf(scene(), shownOf(scene()));
  const talk = lit.filter((stroke) => stroke.ink === "tint");
  assert.equal(talk.length, web.marks.get(drawn.cursor)?.degree, "each of the cursor's ties");
  assert.ok(lit.length > talk.length, "and what made it or it made, in gold");
  assert.deepEqual(litOf(scene({ cursor: null }), shownOf(scene())), []);
});

it("gives every line unlit the same wherever the keys are, so one painting serves them all", () => {
  const shown = shownOf(scene());
  const none = linesOf(scene({ cursor: null }), shown);
  assert.equal(none.unlit, none.strokes.length, "with the keys nowhere no line is lit");
  for (const cursor of STANDS) {
    assert.deepEqual(unlitOf(scene({ cursor }), shown), none.strokes, `the keys on ${cursor}`);
  }
  // With a cell open its ties are lit whatever the keys are on, and are left out.
  const inside = shownOf(opened());
  const { strokes, unlit } = linesOf(opened(), inside);
  for (const cursor of STANDS) {
    assert.deepEqual(unlitOf({ ...opened(), cursor }, inside), strokes.slice(0, unlit));
  }
});

it("rings what waits and chevrons what is overloaded the same as the lines are drawn with", () => {
  for (const each of [scene(), opened(), scene({ cursor: null })]) {
    const shown = shownOf(each);
    assert.deepEqual(waitRings(each, shown), linesOf(each, shown).rings);
    assert.deepEqual(strainBarbs(each, shown), linesOf(each, shown).barbs);
  }
  // A painted map lays the chevrons over a layer of no cell open, and steps them back once one is.
  const barbs = strainBarbs(scene({ cursor: null }), shownOf(scene({ cursor: null })));
  assert.ok(barbs.length > 0 && barbs.every((barb) => barb.alpha === 1));
  const stepped = strainBarbs(opened(), shownOf(opened()));
  assert.ok(
    stepped.some((barb) => barb.alpha < 1),
    "what isn't the opened cell's steps back",
  );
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
  assert.ok(lines.heavy.length >= web.makings.length * 10, "ten runs a making, and more");
  assert.equal(lines.lit.length, 46, "a run along each of the cursor's ties");
});

// A name that stands may not move as the keys walk, so what it keeps off is the same lines
// wherever they are: a tie of the cell they are on was left out of them while it was lit.
it("keeps the standing names off the same lines wherever the keys are", () => {
  const here = linesOf(scene(), shownOf(scene()));
  const nowhere = linesOf(scene({ cursor: null }), shownOf(scene({ cursor: null })));
  assert.deepEqual(here.heavy, nowhere.heavy);
  const heavy = web.pairs.filter((pair) => widthOf(pair.share, false) * pair.fresh >= 0.5);
  assert.equal(
    here.heavy.length,
    heavy.length + web.makings.length * 10,
    "each pair plain to see, however strong, and each making",
  );
});

// At five times in a fleet's middle showed nine marks and named three: thirty ties leave a
// busy mark every way, so no spot by it was clear of them all. And a step or two in, with
// every name let lie over a line twice as plain, forty lay on plates through the middle.
it("keeps a name at rest off every plain line to twice in, and off fewer the closer the view past it", () => {
  const twice = scene({ view: { z: 2, dx: -720, dy: -450 } });
  const { heavy } = linesOf(twice, shownOf(twice));
  const rest = linesOf(scene(), shownOf(scene())).heavy.length;
  assert.equal(heavy.length, rest, "twice in, a name at rest keeps off them all");
  const plain = (least: number): number =>
    web.pairs.filter((pair) => widthOf(pair.share, false) * pair.fresh >= least).length;
  const makings = web.makings.length * 10;
  const thrice = scene({ view: { z: 3, dx: -1440, dy: -900 } });
  assert.equal(
    linesOf(thrice, shownOf(thrice)).heavy.length,
    plain(1) + makings,
    "three times in, off those twice as plain",
  );
  const close = scene({ view: { z: 6, dx: -3600, dy: -2250 } });
  const still = linesOf(close, shownOf(close)).heavy.length;
  assert.ok(still > 0 && still < heavy.length, "six times in, the heaviest are still kept off");
});

it("keeps an opened cell's neighbours' names off its lit ties, and off little that receded", () => {
  const { heavy, strokes } = linesOf(opened(), shownOf(opened()));
  const lit = strokes.filter((stroke) => stroke.ink === "tint").length;
  assert.ok(heavy.length >= lit, "each lit tie is a line to keep off");
  const rest = linesOf(scene(), shownOf(scene())).heavy.length;
  assert.ok(heavy.length < rest, `${heavy.length} of the ${rest} at rest: what receded is faint`);
});

it("asks for the names of each cell that needs him or is stuck, then the eight busiest", () => {
  const asked = askedOf(scene());
  assert.deepEqual(
    asked.slice(0, 5).map((each) => [each.words, each.note, each.minor]),
    [
      ["Step The Oars", "", false],
      ["Mend The Sails", "", false],
      ["Salt The Stores", "", false],
      ["Plot The Shoals", "", false],
      ["Splice The Lines", "", false],
    ],
    "none with a note: at rest its mark's ring says it",
  );
  assert.equal(asked.length, 13);
  assert.ok(asked.slice(5).every((each) => each.minor && each.note === ""));
});

const made = fleet();
const fleetWeb = webOf(made.now);
assert.ok(fleetWeb);
const fleetPlaces = laidOut(bodiesOf(fleetWeb, false), springsOf(fleetWeb), DESK);
const fleetScene = (more: Partial<Scene> = {}): Scene =>
  scene({ web: fleetWeb, places: fleetPlaces, cursor: made.cursor, ...more });

// Joel, 12 Dec, of his fleet: "text hides most of the network". Its names ran to 75
// characters, whole, across the web.
it("asks for a long name short at rest, and whole on the cell the keys are on", () => {
  const asked = askedOf(fleetScene());
  assert.equal(asked.length, 9 + 8);
  for (const each of asked) {
    const whole = fleetWeb.marks.get(each.id)?.cell?.short ?? "";
    assert.ok(each.words.length <= 28, `${each.words} is ${each.words.length} characters`);
    assert.ok(whole.length <= 28 || each.words.endsWith("..."), `${each.words} hides its cut`);
    assert.ok(whole.startsWith(each.words.replace("...", "")), `${each.words} is not ${whole}`);
  }
  const lengths = (least: number, most: number) =>
    [...fleetWeb.marks.values()].find(({ cell }) => {
      const { length } = cell?.short ?? "";
      return length >= least && length <= most;
    });
  const [fits, over] = [lengths(41, 64), lengths(65, 75)];
  assert.ok(fits && over, "the fleet has a name a line holds and one it doesn't");
  assert.equal(cursorAsked(fleetScene({ cursor: fits.id }))?.words, fits.cell?.short, "whole");
  const cut = cursorAsked(fleetScene({ cursor: over.id }))?.words ?? "";
  assert.ok(cut.length <= 64 && cut.endsWith("..."), `one past 64 characters reads ${cut}`);
  assert.ok(cut.length > 50, "and is cut only as far as a line holds");
});

it("asks, once closer, for the names of cells in view alone, more of them the closer", () => {
  const middle = { x: 720, y: 480 };
  const at = (z: number): Scene =>
    fleetScene({ view: { z, dx: middle.x * (1 - z), dy: middle.y * (1 - z) } });
  // In the window, above where the ground thins out at its foot, and not under the head.
  const inView = (each: { id: string }, view: Scene): boolean => {
    const mark = shownOf(view).get(each.id);
    const inside =
      mark !== undefined && mark.x >= 0 && mark.x <= 1440 && mark.y >= 0 && mark.y <= 866;
    return inside && !(mark.x < keepOf(DESK).x1 && mark.y < keepOf(DESK).y1);
  };
  const two = askedOf(at(2), shownOf(at(2)));
  assert.ok(
    two.every((each) => inView(each, at(2))),
    "none out of view is asked for",
  );
  const cellsIn = (view: Scene) =>
    [...shownOf(view).values()].filter(
      (each) => each.mark.cell !== null && inView({ id: each.mark.id }, view),
    );
  const three = askedOf(at(3), shownOf(at(3)));
  assert.ok(three.every((each) => inView(each, at(3))));
  assert.ok(
    two.length / cellsIn(at(2)).length < three.length / cellsIn(at(3)).length,
    "a larger share of those in view three times in than twice",
  );
  assert.ok(three.length < cellsIn(at(3)).length, "three times in, not yet every cell in view");
  const six = askedOf(at(6), shownOf(at(6)));
  assert.equal(six.length, cellsIn(at(6)).length, "at the closest, every cell in view");
  // A quiet name that came closer with him is asked for still, though the share passes it.
  const passed = cellsIn(at(3)).find((each) => !three.some((asked) => asked.id === each.mark.id));
  assert.ok(passed);
  const kept = askedOf(at(3), shownOf(at(3)), [passed.mark.id]);
  assert.deepEqual(
    kept.filter((each) => !three.some((asked) => asked.id === each.id)).map((each) => each.id),
    [passed.mark.id],
  );
  assert.deepEqual(askedOf(fleetScene(), shownOf(fleetScene())), askedOf(fleetScene()));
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

// With a cell open the ground clears under the whole of the head's band, the title's line
// being the page wide, so a neighbour the view lifts into it is not drawn. Its name stood
// there all the same, right of the head's ink, beside a mark nobody could see.
it("says no name in the head's band while a cell is open, where the ground is cleared", () => {
  const frame: Frame = { ...DESK, words: { ...DESK.words, inked: 560 } };
  const hub = "C00155";
  const at = places.get(hub);
  assert.ok(at, "the day's realm has no such cell");
  const open = scene({ frame, open: hub, cursor: hub, view: viewOf(frame, at) });
  const shown = shownOf(open);
  const band = keepOf(frame).y1;
  const lifted = [...nearOf(web, hub)].filter((id) => {
    const each = shown.get(id);
    return each !== undefined && each.x > 590 && each.x < frame.width && each.y < band;
  });
  assert.ok(lifted.length > 0, "none of its own is lifted into the band, proving nothing");
  const { said } = saidOf(open, {
    shown,
    lines: linesOf(open, shown),
    room: roomOf(frame, hangOf(frame, 288)),
    kept: new Map(),
    wide: (asked) => 7.2 * asked.words.length,
  });
  assert.ok(said.length > 0, "no neighbour is named, proving nothing");
  const under = said.filter((each) => each.named.box.y0 < band);
  assert.deepEqual(
    under.map((each) => each.asked.words),
    [],
    `names stand in the head's band, above ${band} px, where the ground is cleared`,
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

// "talks with 3 cells · stuck, waiting" and "· parked, its": the line under the keys' own
// name cut the page's own phrases as it cuts a cell's words.
it("says how a cell stands under the keys' own name in the page's words whole, and a cell's own words cut at a word's end", () => {
  const [keys] = drawn.asks;
  assert.ok(keys !== undefined);
  const under = (cell: Record<string, unknown>): string => {
    const mark = web.marks.get(keys);
    assert.ok(mark?.cell);
    const marks = new Map(web.marks).set(keys, { ...mark, cell: { ...mark.cell, ...cell } });
    const sub = cursorAsked(scene({ web: { ...web, marks }, cursor: keys }))?.sub ?? "";
    return sub.split(" · ").at(-1) ?? "";
  };
  const stands = (standing: string, more: Record<string, unknown> = {}): string =>
    under({ standing, wants: null, doing: null, ...more });
  assert.deepEqual(
    [stands("stuck"), stands("dormant"), stands("quiet"), stands("moving"), stands("asks")],
    ["stuck", "parked", "waiting", "in a turn", "needs you"],
    "each phrase of the page's own is whole, or the one word the page has for how it stands",
  );
  assert.equal(
    stands("asks", { wants: "which thread should the sails be mended with" }),
    "which thread",
    "what a cell asks is its own words, cut at a word's end",
  );
  assert.equal(stands("moving", { doing: "Splice lines of old rope" }), "Splice lines");
});

it("says each mark to a screen reader: its name, how it stands, how many it talks with", () => {
  const said = (id: string) => described(web.marks.get(id) ?? { degree: 0, cell: null });
  assert.equal(
    said(drawn.cursor),
    "Mend The Sails, needs you, talks with 46 cells, overloaded by 135 messages from 14 cells this hour",
    "the lead of a busy work is put more than one cell can take",
  );
  assert.equal(said("ENDED0"), "A cell that has ended");
  assert.equal(said("calls@kestrel"), "calls, a receptor, talks with 3 cells");
  const silent = [...web.marks.values()].find((mark) => mark.drawn === "silent");
  assert.ok(described(silent ?? { degree: 0, cell: null }).endsWith(", talks with no one"));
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

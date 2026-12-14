// The rooms a name keeps, and the names that come closer with him: a line's
// room from every other name, across and down, so two never read as one
// name's two lines nor as one line; its start and its end by no mark but
// its own, since a name is read as the mark's it starts beside, and as
// the mark's it ends at; and a name that stood as he came closer kept
// while its mark is in view, though the view's share no longer reaches
// it, let go as its mark leaves the view, and kept through a cell opened
// there for when it is stepped out of.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Run } from "../lines.ts";
import { groundOf } from "../layout.ts";
import { chosen, cursorClear, type Named, place, placedCuts } from "../said.ts";
import { cameTo } from "../scene.ts";
import type { Naming } from "../spots.ts";
import { seen, WHOLE } from "../view.ts";
import { webOf } from "../web.ts";
import { about, CLOSEST, clearedAt, STEP, spanOf } from "../zoom.ts";
import { carrying, DESKS, said, web as fleetWeb } from "./fleet-said.ts";
import { among, DESK, naming } from "./ground.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** Each of `namings` placed in open ground at a desk, as names of one cut each. */
const placedAll = (namings: readonly Naming[]) =>
  placedCuts(
    namings.map((each) => [each]),
    among({ frame: DESK }),
  );

/** A line's room, in px: as tall as a name stands, and how far two names keep apart. */
const LINE = 19;

/** Whether two boxes stand a line's room apart, across or down. */
const apart = (one: Named["box"], other: Named["box"]): boolean =>
  one.x1 + LINE <= other.x0 ||
  other.x1 + LINE <= one.x0 ||
  one.y1 + LINE <= other.y0 ||
  other.y1 + LINE <= one.y0;

// The share is of the marks in view, which are fewer the closer the view: a name that stood
// two steps in was not among the next view's share, and went as he came closer to read it.
it("keeps a quiet name that came closer with him while its mark is in view, placed before the view's own share", () => {
  const within = new Set([...web.marks.keys()].filter((_, at) => at % 3 === 0));
  const plain = chosen(web, false, null, { z: 2.25, within });
  const quiet = [...within].filter(
    (id) => web.marks.get(id)?.cell && !plain.urgent.includes(id) && !plain.minor.includes(id),
  );
  const [came, gone] = [quiet[0], [...web.marks.keys()].find((id) => !within.has(id))];
  assert.ok(came !== undefined && gone !== undefined);
  const kept = chosen(web, false, null, {
    z: 2.25,
    within,
    came: [came, gone, plain.urgent[0] ?? ""],
  });
  assert.deepEqual(kept.urgent, plain.urgent, "one that needs him is named once, as it was");
  assert.deepEqual(
    kept.minor.filter((id) => !plain.minor.includes(id)),
    [came],
    "the one in view is named still, and the one out of it is not",
  );
  assert.equal(kept.minor[0], came, "it is placed first, so it keeps the place it had");
  const degrees = kept.minor.slice(1).map((id) => web.marks.get(id)?.degree ?? 0);
  assert.deepEqual(
    degrees,
    [...degrees].sort((one, other) => other - one),
    "then the view's own share, the busiest first",
  );
});

/** A desk's window as the page measures it: the head's ink read, so the ground clears under it alone. */
const inked = (frame: (typeof DESKS)[number][1]) => ({
  ...frame,
  words: { ...frame.words, inked: 500 },
});

/** The marks of `shown` a person can see in `frame`, on the ground the names stand in. */
function inView(
  shown: ReturnType<typeof said>["shown"],
  frame: ReturnType<typeof inked>,
  cleared: ReturnType<typeof clearedAt>,
): Set<string> {
  const ground = groundOf(frame);
  const within = [...shown.values()].filter(
    (mark) =>
      mark.x >= ground.x0 &&
      mark.x <= ground.x1 &&
      mark.y >= ground.y0 &&
      mark.y <= ground.y1 &&
      seen(mark, frame, cleared),
  );
  return new Set(within.map((each) => each.mark.id));
}

/** The names of `before` that stand no more among `now`, their marks in `sight` still. */
const goneOf = (before: readonly string[], now: readonly string[], sight: ReadonlySet<string>) =>
  before.filter((id) => sight.has(id) && !now.includes(id));

/** The views a step by key comes to, from the whole web to the closest. */
const STEPS = [1, STEP, STEP ** 2, STEP ** 3, STEP ** 4, CLOSEST];

// On his fleet twenty names went in six walks of five steps, and nine once a quiet name that
// stood was asked for again: asked for, it still stood only where a place was clear.
for (const [name, desk] of DESKS) {
  it(`takes no name back as he comes closer at ${name}, step by step from the whole web, while its mark is in view`, () => {
    const frame = inked(desk);
    const rest = said(frame, WHOLE, null);
    const on = { view: WHOLE, frame, span: spanOf(rest.places.values()) };
    const went: string[] = [];
    let [walks, stood, carried] = [0, 0, 0];
    for (const [at, [cell, keys]] of [...rest.places].entries()) {
      if (at % 13 !== 0) {
        continue;
      }
      // The keys rest on the mark he goes closer about, on every other walk.
      const cursor = walks % 2 === 0 ? null : cell;
      walks += 1;
      let told: ReturnType<typeof said>["told"] = { kept: new Map(), came: undefined };
      let before: string[] = [];
      for (const z of STEPS) {
        const view = z === 1 ? WHOLE : about(on, keys, z);
        const step = carrying(frame, view, cursor, told);
        // A mark in view is one a person can see, on the ground the names stand in.
        const sight = inView(step.shown, frame, clearedAt(frame, view));
        const now = step.names.map((each) => each.named.id);
        went.push(...goneOf(before, now, sight).map((id) => `${id} at ${z.toFixed(2)}`));
        stood += now.length;
        carried += step.told.came?.came.length ?? 0;
        ({ told } = step);
        before = now;
      }
    }
    assert.ok(stood > 12 * walks, `only ${stood} names stood in ${walks} walks, proving little`);
    assert.ok(carried > walks, `only ${carried} names came closer in ${walks} walks`);
    assert.deepEqual(went, [], `${went.length} names went as he came closer`);
  });
}

// The carry had no case of its own: what a nearer view takes of the last, what it lets go.
it("carries to a nearer view the names that stood, to one as near those that came, and to a further one none", () => {
  const [, desk] = DESKS[1];
  const { scene } = said(inked(desk), { z: 2.25, dx: -700, dy: -400 }, null);
  const before = { stood: ["a", "b"], came: ["b"] };
  assert.deepEqual(
    cameTo(scene, { ...before, z: 1.5 }),
    ["a", "b"],
    "a step closer, all that stood",
  );
  assert.deepEqual(cameTo(scene, { ...before, z: 2.25 }), ["b"], "as near, those that came");
  assert.deepEqual(cameTo(scene, { ...before, z: 3.375 }), [], "a step back out lets them go");
  assert.deepEqual(cameTo(scene, undefined), [], "and the first drawing carries none");
});

/**
 * The first walk of the fleet, about one of its marks, that comes to a view where a name
 * that came closer stands though the view's own share leaves it out: that view, its
 * drawing, the drawing a step before, and the names that came.
 */
function walked(frame: ReturnType<typeof inked>) {
  const rest = said(frame, WHOLE, null);
  const on = { view: WHOLE, frame, span: spanOf(rest.places.values()) };
  for (const keys of rest.places.values()) {
    let step = rest;
    for (const z of STEPS.slice(1, -1)) {
      const view = about(on, keys, z);
      const second = carrying(frame, view, null, step.told);
      const came = second.told.came?.came ?? [];
      const share = said(frame, view, null).names.map((each) => each.named.id);
      const names = second.names.map((each) => each.named.id);
      if (came.some((id) => names.includes(id) && !share.includes(id))) {
        return { view, step, second, came };
      }
      step = second;
    }
  }
  return assert.fail("no walk carried a name the view's own share leaves out");
}

it("says a name that came closer though the view's share no longer reaches it, and lets go of one whose mark has left the view", () => {
  const [, desk] = DESKS[2];
  const frame = inked(desk);
  const { step, second, came, view } = walked(frame);
  const names = second.names.map((each) => each.named.id);
  const cleared = clearedAt(frame, view);
  const inSight = (id: string): boolean => {
    const mark = second.shown.get(id);
    return mark !== undefined && seen(mark, frame, cleared);
  };
  assert.deepEqual(
    came.filter((id) => !inSight(id)),
    [],
    "those that came this far are each in view",
  );
  // A name that stood a step before, its mark now out of the view: any mark that is.
  const away = [...second.shown.keys()].find((id) => !inSight(id) && fleetWeb.marks.get(id)?.cell);
  assert.ok(away !== undefined, "every mark is in view two steps closer, proving nothing");
  const before = step.told.came ?? { z: 1, stood: [], came: [] };
  const carried = { ...step.told, came: { ...before, stood: [...before.stood, away] } };
  const without = carrying(frame, view, null, carried);
  assert.deepEqual(
    without.names.map((each) => each.named.id),
    names,
    "one whose mark has left the view is not said",
  );
  assert.deepEqual(without.told.came?.came, came, "and is carried no further");
  // Drawn again as it stands, as a reading draws it: the same names, the same carried.
  const again = carrying(frame, view, null, second.told);
  assert.deepEqual(
    again.names.map((each) => [each.named.id, each.named.spot]),
    second.names.map((each) => [each.named.id, each.named.spot]),
    "a reading moves no name",
  );
  assert.deepEqual(again.told.came, second.told.came);
});

// Opening a cell, or a find, threw away the names that came closer: stepping out to the
// same view showed fewer names than he left.
it("keeps the names that came closer through a cell opened in that view, for stepping back out to it", () => {
  const [, desk] = DESKS[2];
  const frame = inked(desk);
  const { second, view } = walked(frame);
  const [open] = second.names.map((each) => each.named.id);
  assert.ok(open !== undefined);
  const opened = carrying(frame, view, open, { ...second.told, open });
  assert.deepEqual(opened.told.came, second.told.came, "an opened cell keeps what came closer");
  const back = carrying(frame, view, null, opened.told);
  const stood = (names: typeof back.names): [string, number][] =>
    names
      .map(({ named }): [string, number] => [named.id, named.spot])
      .toSorted(([one], [other]) => one.localeCompare(other));
  assert.deepEqual(
    stood(back.names).map(([id]) => id),
    stood(second.names).map(([id]) => id),
    "stepping out to the view he had shows the names he left",
  );
  assert.deepEqual(stood(back.names), stood(second.names), "each where it stood");
});

// On his fleet a name stood 12 px right of a mark that was not its own, and ended at the
// one that was: it read as the first mark's. The keys' own, on a hair, stood under another's.
// And a name stood over its own mark and ended 30 px left of the next, as that mark's would.
it("starts no name by a mark that is not its own, and ends by none, though its box lies clear of that mark", () => {
  const own = { at: [700, 500], r: 5 } as const;
  // Over where a name right of its mark starts, 6 px clear of its box: by its first letters.
  const by = { at: [716, 478], r: 4 } as const;
  const lone = place(naming("A", own.at), among({ marks: [own] }), []);
  assert.equal(lone?.spot, 0, "alone, a name stands right of its mark");
  const named = place(naming("A", own.at), among({ marks: [own, by] }), []);
  assert.ok(named, "it is still said");
  assert.notEqual(named.spot, 0, "but not where it would start by the other mark");
  const from = Math.hypot(
    Math.max(named.box.x0 - by.at[0], 0, by.at[0] - (named.box.x0 + 16)),
    Math.max(named.box.y0 - by.at[1], 0, by.at[1] - named.box.y1),
  );
  assert.ok(from - by.r >= 16, `its start stands ${from - by.r} px from the other mark`);
  // Where a name right of its mark ends: over its last letters, and just past them.
  for (const end of [
    { at: [800, 478], r: 4 },
    { at: [826, 500], r: 4 },
  ] as const) {
    const ended = place(naming("A", own.at), among({ marks: [own, end] }), []);
    assert.ok(ended, "it is still said");
    assert.notEqual(ended.spot, 0, `but not where it would end by the mark at ${end.at}`);
    const across = Math.max(ended.box.x1 - 16 - end.at[0], 0, end.at[0] - end.r - ended.box.x1);
    const down = Math.max(ended.box.y0 - end.at[1], 0, end.at[1] - ended.box.y1) - end.r;
    assert.ok(
      across >= 24 || down >= 16,
      `its end stands ${across} px across and ${down} down from the mark at ${end.at}`,
    );
  }
  const far = { at: [850, 500], r: 4 } as const;
  assert.equal(
    place(naming("A", own.at), among({ marks: [own, far] }), [])?.spot,
    0,
    "a mark further off than a mark's own name stands is none of its end's",
  );
  // The keys' own starts where its sprig does, and by no mark that talks; by a faint one it
  // may, as it may lie over one, open ground being where a long name finds room.
  const beside = { at: [712, 480], r: 3 } as const;
  const keys = naming("A", own.at, { here: true });
  assert.equal(cursorClear(keys, among({ marks: [own] }), []).over?.spot, 0);
  const mine = cursorClear(keys, among({ marks: [own, beside] }), []).over;
  assert.ok(mine && mine.spot !== 0, "the keys' own starts by no other mark that talks");
  assert.equal(
    cursorClear(keys, among({ marks: [own], faint: [beside] }), []).over?.spot,
    0,
    "and may start by a faint one",
  );
  // The keys' own wears its sprig where it starts, and is whole and long: it may end by any.
  const past = { at: [868, 500], r: 4 } as const;
  assert.equal(
    cursorClear(keys, among({ marks: [own, past] }), []).over?.spot,
    0,
    "and may end by a mark that is not its own",
  );
});

// Two names of his fleet stood one under the other, 3 px apart, and read as one name on two
// lines under the upper mark; two in a row, 6 px apart, read as one line.
it("keeps a line's room between two names, across and down, or says one of them elsewhere", () => {
  const stacked = placedAll([naming("A", [700, 500]), naming("B", [700, 524])]);
  assert.equal(stacked.length, 2, "two marks 24 px apart, one over the other, are both named");
  const [upper, lower] = stacked;
  assert.ok(upper && lower && apart(upper.box, lower.box), "a line's room apart");
  assert.notEqual(lower.spot, 0, "so the lower is not right of its mark, under the upper's name");
  // Two marks in a row, the second 18 px past the first's name: its own would follow in line.
  const row = placedAll([naming("A", [700, 500]), naming("B", [818, 500])]);
  const [first, second] = row;
  assert.ok(first && second && apart(first.box, second.box), "a line's room apart in a row too");
  // Hemmed in, with no place a line's room off the first: the second goes.
  const walls: Run[] = [
    [560, 520, 1100, 520],
    [560, 478, 1100, 478],
  ];
  const hemmed = placedCuts(
    [[naming("A", [700, 500])], [naming("B", [800, 500])]],
    among({ lines: walls }),
  );
  assert.deepEqual(
    hemmed.map((each) => each.id),
    ["A"],
    "between two lines, where it would stand 6 px after the first at the furthest, it is not said",
  );
});

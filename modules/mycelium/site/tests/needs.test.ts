// The names that must be said: each cell that needs him, which is the one
// word he most needs. Where no place is clear such a name is laid by its
// mark, over the least of the web and a line's room from every other; one
// placed before it makes way where it is hemmed in; and a phone names as
// many of them as its room holds, never fewer the more there are. Which
// names are said at all, and where each stands clear, is said.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Run } from "../lines.ts";
import { chosen, cursorClear, givingWay, place, placedCuts } from "../said.ts";
import { webOf } from "../web.ts";
import { among, DESK, naming, PHONE } from "./ground.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** Heavy lines down the whole window, 40 px apart: no clear place near or far. */
const everywhere: Run[] = Array.from({ length: 36 }, (_, at): Run => [at * 40, 0, at * 40, 900]);

// A cell that needs him is the one word he most needs, and two of a fleet's nine, in its dense
// middle, were left to their rings: where no place is clear it is laid by its mark, over the
// least of the web and over no mark, as the keys' own is, and a line's room from every name.
it("lays a name that needs him by its mark over the least of the web where nothing near is clear, at a desk as on a phone, a line's room from every other", () => {
  const urgent = naming("A", [700, 500], { ringed: true });
  const laid = place(urgent, among({ lines: everywhere }), []);
  assert.ok(laid, "it is said in words");
  assert.deepEqual([laid.lead, laid.spot < 24], [undefined, true], "by its mark, on no hair");
  const over = (box: { x0: number; x1: number }): number =>
    everywhere.filter(([x]) => x > box.x0 - 2 && x < box.x1 + 2).length;
  const all = Array.from({ length: 24 }, (_, kept) => place(urgent, among(), [], kept));
  const fewest = Math.min(...all.flatMap((each) => (each ? [over(each.box)] : [])));
  assert.equal(over(laid.box), fewest, "where it lies over the fewest lines of any spot it has");
  const beside = { at: [700 + 60, 505], r: 6 } as const;
  const clear = place(urgent, among({ lines: everywhere, marks: [beside] }), []);
  assert.ok(clear, "with a mark beside it too");
  const [bx, by] = beside.at;
  const off =
    clear.box.x0 > bx + 8 ||
    clear.box.x1 < bx - 8 ||
    clear.box.y0 > by + 8 ||
    clear.box.y1 < by - 8;
  assert.ok(off, `it lies over no mark: ${JSON.stringify(clear.box)}`);
  // Every name placed keeps its room: one hemmed in by names all round is not laid over them.
  const stood = Array.from({ length: 24 }, (_, kept) => place(urgent, among(), [], kept));
  const hemmed = place(
    urgent,
    among({ lines: everywhere }),
    stood.flatMap((each) => (each ? [{ ...each, id: `B${each.spot}` }] : [])),
  );
  assert.equal(hemmed, undefined, "two names laid over each other say neither");
  const quiet = place(naming("A", [700, 500]), among({ lines: everywhere }), []);
  assert.equal(quiet, undefined, "a quiet name is never laid over the web");
  const mine = place({ ...urgent, here: true }, among({ lines: everywhere }), []);
  assert.ok(mine, "the keys' own name is said wherever it fits the ground");
  assert.deepEqual([mine.lead, mine.spot < 24], [undefined, true], "by its mark");
  const small = naming("A", [195, 500], { ringed: true });
  const phone = place(small, among({ lines: everywhere, frame: PHONE }), []);
  assert.deepEqual(
    [phone?.lead, (phone?.spot ?? 24) < 24],
    [undefined, true],
    "a phone lays it so too",
  );
  const own = place({ ...small, here: true }, among({ lines: everywhere, frame: PHONE }), []);
  assert.ok(own, "and a phone says the keys' own there all the same");
});

// Two cells that need him stood side by side at a fleet's right edge at 1024 by 700: the
// first placed took the one spot the second had, and the second was left to its ring.
it("has a name placed before it make way for one that needs him and is hemmed in", () => {
  // A window that ends just right of the second mark, so its name has only its left.
  const frame = { ...DESK, width: 900 };
  // Lines across the ground a name's height apart, but for one row the two marks stand in.
  const walls: Run[] = Array.from({ length: 9 }, (_, at): Run[] => [
    [300, 478 - at * 20, 900, 478 - at * 20],
    [300, 522 + at * 20, 900, 522 + at * 20],
  ]).flat();
  const first = naming("A", [640, 500], { ringed: true });
  const second = naming("B", [850, 500], { ringed: true });
  const alone = placedCuts([[first]], among({ frame, lines: walls }));
  assert.equal(alone[0]?.spot, 0, "alone, the first stands right of its mark, between the lines");
  const both = placedCuts([[first], [second]], among({ frame, lines: walls }));
  assert.deepEqual(
    both.map((each) => each.id).toSorted((one, other) => one.localeCompare(other)),
    ["A", "B"],
    "with the second hemmed in between them, both are said",
  );
  const [a, b] = [both.find((each) => each.id === "A"), both.find((each) => each.id === "B")];
  assert.ok(a && b);
  assert.notEqual(a.spot, 0, "the first has moved");
  const apart =
    a.box.x1 + 19 <= b.box.x0 ||
    b.box.x1 + 19 <= a.box.x0 ||
    a.box.y1 + 19 <= b.box.y0 ||
    b.box.y1 + 19 <= a.box.y0;
  assert.ok(apart, `a line's room apart: ${JSON.stringify([a.box, b.box])}`);
  // A name that stood before these were placed never moves for one: the second then
  // stands off its mark on a hair, over the lines and over no mark.
  const [off] = placedCuts([[second]], among({ frame, lines: walls }), new Map(), alone);
  assert.ok(off?.lead, "with the first held where it stands, the second stands off its mark");
  assert.ok(
    off.box.x1 + 19 <= (alone[0]?.box.x0 ?? 0) ||
      off.box.y1 + 19 <= (alone[0]?.box.y0 ?? 0) ||
      off.box.y0 >= (alone[0]?.box.y1 ?? 0) + 19 ||
      off.box.x0 >= (alone[0]?.box.x1 ?? 0) + 19,
    "a line's room from the first",
  );
});

// A phone took those that need him off its share of the view and then capped them by what
// was left: the more cells needed him, the fewer it named.
it("names as many that need him on a phone as its room holds, and never fewer the more there are", () => {
  const cells = [...web.marks.values()].filter((mark) => mark.cell && !mark.cell.receptor);
  const within = new Set(cells.slice(0, 60).map((mark) => mark.id));
  const asking = (many: number) => {
    const marks = new Map(
      [...web.marks].map(([id, mark], at) => [
        id,
        mark.cell === null || mark.cell.receptor
          ? mark
          : {
              ...mark,
              cell: { ...mark.cell, standing: at < many ? ("asks" as const) : ("quiet" as const) },
            },
      ]),
    );
    return chosen({ ...web, marks }, true, null, { z: 3.375, within });
  };
  // Three steps in a view's share of sixty marks is near half of them.
  const held = ({ urgent, room }: ReturnType<typeof asking>) => Math.min(urgent.length, room);
  const named = [2, 6, 12, 24, 48].map((many) => held(asking(many)));
  assert.equal(asking(48).urgent.length, 48, "each that needs him is tried, for its room");
  assert.deepEqual(
    named,
    [...named].sort((one, other) => one - other),
    `more that need him name ${named}, never fewer`,
  );
  assert.ok((named.at(-1) ?? 0) >= 24, `a share of sixty holds ${named.at(-1)} that need him`);
  assert.deepEqual(
    asking(48).minor,
    [],
    "and no quiet name where those that need him fill its share",
  );
  assert.ok(asking(2).minor.length > 0, "the quiet take what of its share those leave");
});

// His fleet at 1280 by 800, the keys on its busiest cell: that name, 535 px with its facts
// under it, took the nearest place clear of the web, which lay over the name of a cell that
// needed him, and that name had no other place. One that needs him gives way to nothing.
it("stands the keys' own name over no name that needs him, only over the quiet ones", () => {
  const own = naming("A", [700, 500], { here: true, sub: 200 });
  const [needs] = placedCuts([[naming("B", [745, 500], { ringed: true })]], among());
  assert.ok(needs);
  const quiet = cursorClear(own, among(), [needs]);
  assert.equal(quiet.over?.spot, 0, "a quiet name gives way: the nearest place is taken");
  const { beside, over } = cursorClear(own, among(), [needs], new Set(["B"]));
  assert.ok(over, "it still has a place");
  assert.equal(givingWay(over, [needs], "A").has("B"), false, "that the needing name keeps");
  assert.deepEqual(over, beside, "the nearest such place is the one beside it");
});

// A phone named the first two that needed him, as the web tells them, and on his fleet one
// of the two had no place by its mark: one name of nine, where there was room for two.
it("gives a phone's room to the next that needs him where one before it has no place", () => {
  // Marks 30 px apart across and 15 down round the first, so every spot by it holds one.
  const crowd = Array.from({ length: 9 * 11 }, (_, at) => ({
    at: [70 + (at % 9) * 30, 325 + Math.floor(at / 9) * 15] as const,
    r: 3,
  })).filter(({ at: [x, y] }) => Math.hypot(x - 190, y - 400) > 12);
  const needing = (id: string, at: readonly [number, number]) => [
    naming(id, at, { ringed: true, most: 2 }),
  ];
  const names = [
    needing("A", [190, 400]),
    needing("B", [150, 600]),
    needing("C", [220, 680]),
    needing("D", [150, 250]),
  ];
  const said = placedCuts(names, among({ frame: PHONE, marks: crowd })).map(({ id }) => id);
  assert.deepEqual(said, ["B", "C"], "the two after it are said, and no more than its room");
  const open = placedCuts(names, among({ frame: PHONE })).map(({ id }) => id);
  assert.deepEqual(open, ["A", "B"], "and the first two where each has a place");
});

// On a phone his fleet's marks stand 40 px apart, and a name that ends within 24 px of a
// mark is read as that mark's too: of nine that needed him one was said, where main said
// two. One that needs him is said sooner than left out: over no mark and starting by none,
// it may end by one where it has no other place. A quiet name never does.
it("says a name that needs him where it ends by a mark not its own, with no other place, and no quiet name so", () => {
  // Marks 48 px apart across and 44 down: every place ends within a name's room of one.
  const grid = Array.from({ length: 13 * 9 }, (_, at) => ({
    at: [412 + (at % 13) * 48, 324 + Math.floor(at / 13) * 44] as const,
    r: 3,
  })).filter(({ at: [x, y] }) => x !== 700 || y !== 500);
  const ground = among({ marks: grid });
  assert.equal(place(naming("A", [700, 500]), ground, []), undefined, "a quiet one is not said");
  const said = place(naming("A", [700, 500], { ringed: true }), ground, []);
  assert.ok(said, "one that needs him is");
  const { box } = said;
  const under = grid.filter(
    ({ at: [x, y], r }) =>
      x + r + 2 > box.x0 && x - r - 2 < box.x1 && y + r + 2 > box.y0 && y - r - 2 < box.y1,
  );
  assert.deepEqual(under, [], "over no mark");
  const starts = grid.filter(
    ({ at: [x, y], r }) =>
      x + r + 16 > box.x0 && x - r < box.x0 + 16 && y + r + 16 > box.y0 && y - r - 16 < box.y1,
  );
  assert.deepEqual(starts, [], "and starting by none");
});

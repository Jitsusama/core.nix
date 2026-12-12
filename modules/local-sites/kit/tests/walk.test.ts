// The walk of an outline: where the cursor steps, what a press opens and
// shuts, what stepping out leaves, the ways out and the keys that do each,
// on a page that stands in for one drawn as an outline (walked.ts), its
// rows answering a selector as a browser's do (outlined.ts). What a
// drawing does is walk-drawing.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { minus, type Walk } from "../walk.ts";
import { Drawn, THEME, waysOf, windowed } from "./outlined.ts";
import { walked } from "./walked.ts";

/**
 * Presses each of `keys` on `walk`, as a page that spread its keys hears them, and says where
 * that leaves the cursor and what it leaves open.
 */
function pressed(walk: Walk, ...keys: string[]): [string | null, readonly string[]] {
  for (const key of keys) {
    const act = walk.keys()[key];
    assert.ok(act !== undefined, `the walk has no key ${key}`);
    act();
  }
  return [walk.cursor, walk.path];
}

it("a step puts the cursor a row on by the reader's hand, its sprig coming in, in the window", () => {
  const { row, said, walk } = walked(["a", "b"]);
  walk.step(1);
  assert.deepEqual([walk.cursor, walk.put], ["b", true]);
  const on = row("b");
  assert.deepEqual([on.marks.has("here"), on.marks.has("still")], [true, false]);
  assert.equal(on.line.scrolled, 1, "the row stepped to wasn't brought in");
  assert.equal(said.get("aria-activedescendant"), "row-1", "a screen reader wasn't told");
});

it("steps the cursor within the rows, an endless step to the first or the last", () => {
  const { walk } = walked(["a", "b", "c", "d", "e"]);
  const stepped = (from: string | null, by: number): string | null => {
    walk.startOver();
    if (from !== null) {
      walk.putOn(from);
    }
    walk.step(by);
    return walk.cursor;
  };
  assert.equal(stepped("c", 1), "d", "j didn't step one down");
  assert.equal(stepped("e", 1), "e", "j stepped past the last row");
  assert.equal(stepped("a", -1), "a", "k stepped above the first row");
  assert.equal(stepped(null, 1), "a", "j from no cursor didn't land on the first");
  assert.equal(stepped("c", Number.POSITIVE_INFINITY), "e", "G didn't go to the last");
  assert.equal(stepped("c", Number.NEGATIVE_INFINITY), "a", "g didn't go to the first");
});

it("a step from a row drawn no more lands on the first, and on nothing where no row is drawn", () => {
  const { walk } = walked(["a", "b"]);
  walk.putOn("gone");
  walk.step(1);
  assert.equal(walk.cursor, "a", "a cursor on no row stepped past the first");
  walk.putOn("gone");
  walk.step(-1);
  assert.equal(walk.cursor, "a", "a cursor on no row stepped above the first");
  const none = walked([]).walk;
  for (const by of [1, -1, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY]) {
    none.step(by);
    assert.deepEqual([none.cursor, none.put], [null, false], `a step of ${by}`);
  }
});

it("a press opens the cursor's row in place, and a second press shuts it", () => {
  windowed(THEME, true);
  const { open, marks, row, walk } = walked(["a", "b"]);
  walk.putOn("b");
  walk.press();
  assert.deepEqual([walk.path, open()], [["b"], ["b"]]);
  assert.equal(marks.has("has-open"), true, "the outline didn't say a row is open");
  assert.equal(row("b").marks.has("still"), true, "the cursor's mark came in on a row opened");
  walk.press();
  assert.deepEqual([walk.path, open()], [[], []]);
  assert.equal(marks.has("has-open"), false, "the outline still said a row is open");
});

it("a press with the cursor on no row opens nothing", () => {
  windowed(THEME, true);
  const { told, walk } = walked([]);
  walk.press();
  walk.toggle("gone");
  assert.deepEqual([walk.path, walk.put, told], [[], false, []]);
});

it("one row is open at each level, and what was open beside it shuts", () => {
  windowed(THEME, true);
  const { open, walk } = walked(["a", "a/x", "a/y", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  assert.deepEqual(walk.path, ["a", "a/x"], "a row inside an open row shut the row holding it");
  walk.toggle("a/y");
  assert.deepEqual(
    [walk.path, open()],
    [
      ["a", "a/y"],
      ["a", "a/y"],
    ],
  );
  assert.equal(walk.cursor, "a/y", "the cursor didn't go to the row opened");
  walk.toggle("b");
  assert.deepEqual([walk.path, open()], [["b"], ["b"]]);
});

it("a press on an open row holding the one open deepest shuts what it holds, and it stays open", () => {
  windowed(THEME, true);
  const { open, row, told, walk } = walked(["a", "a/x", "a/x/y"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.toggle("a/x/y");
  told.length = 0;
  row("a").line.scrolled = 0;
  walk.toggle("a");
  assert.deepEqual([walk.path, open()], [["a"], ["a"]]);
  assert.deepEqual(told, ["follows a", "draws a"], "drawn other than at once");
  assert.equal(row("a").line.scrolled, 1, "drawn as a shutting, the row not brought in");
});

it("a press on a fold is the page's to answer, the cursor on it and nothing opened", () => {
  windowed(THEME, true);
  const unfolded: string[] = [];
  const { row, told, walk } = walked(["a", "f"], { unfold: (id) => unfolded.push(id) });
  row("f").marks.add("fold");
  walk.toggle("f");
  assert.deepEqual(unfolded, ["f"]);
  assert.deepEqual([walk.cursor, walk.put, walk.path, told], ["f", true, [], []]);
  walk.toggle("a");
  assert.deepEqual([unfolded, walk.path], [["f"], ["a"]], "a row that's no fold was handed on");
});

it("a page that folds nothing has a row marked as a fold open as any other", () => {
  windowed(THEME, true);
  const { row, walk } = walked(["a", "f"]);
  row("f").marks.add("fold");
  walk.toggle("f");
  assert.deepEqual(walk.path, ["f"]);
});

it("stepping out shuts a level at a press, the cursor going to the row it shut", () => {
  windowed(THEME, true);
  const { row, walk } = walked(["a", "a/x", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.step(1);
  assert.equal(walk.cursor, "b");
  walk.stepOut();
  assert.deepEqual([walk.path, walk.cursor], [["a"], "a/x"]);
  assert.equal(row("a/x").marks.has("still"), true, "the cursor's mark came in on a row shut");
  walk.stepOut();
  assert.deepEqual([walk.path, walk.cursor], [[], "a"]);
});

it("stepping out shuts a row open deepest that is drawn no more, as one a find hides", () => {
  windowed(THEME, true);
  const { hidden, told, walk, again } = walked(["a", "a/x", "a/x/y", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.toggle("a/x/y");
  walk.putOn("b");
  hidden.add("a/x/y");
  again();
  assert.deepEqual(walk.path, ["a", "a/x", "a/x/y"], "a row only hidden was taken for gone");
  told.length = 0;
  walk.stepOut();
  assert.deepEqual(walk.path, ["a", "a/x"], "the row open deepest, not drawn, stayed open");
  assert.deepEqual(told, ["follows a a/x", "draws a a/x"], "the way wasn't followed, then drawn");
  assert.equal(walk.cursor, "a/x", "the cursor didn't go to the nearest row above still drawn");
  hidden.add("a/x");
  again();
  walk.putOn("b");
  walk.stepOut();
  assert.deepEqual([walk.path, walk.cursor], [["a"], "a"], "the nearest above was passed over");
  hidden.add("a");
  again();
  walk.putOn("b");
  walk.stepOut();
  assert.deepEqual([walk.path, walk.cursor], [[], "b"], "a cursor with no row above it moved");
});

it("stepping out with nothing open is the page's own way out, where it has one", () => {
  windowed(THEME, true);
  let wentOut = 0;
  const letGo = (): void => {
    wentOut += 1;
  };
  const { told, walk } = walked(["a"], { letGo });
  walk.toggle("a");
  walk.stepOut();
  assert.equal(wentOut, 0, "the page let go while a row was still open");
  told.length = 0;
  walk.stepOut();
  assert.deepEqual([wentOut, walk.path, told], [1, [], []]);
  const bare = walked(["a"]);
  bare.walk.stepOut();
  assert.deepEqual([bare.walk.path, bare.told], [[], []], "a page with no way out did something");
});

it("open opens the cursor's row when it's shut, and does nothing on an open one", () => {
  windowed(THEME, true);
  const { told, walk } = walked(["a", "b"]);
  walk.putOn("a");
  walk.open();
  assert.deepEqual(walk.path, ["a"]);
  told.length = 0;
  walk.open();
  assert.deepEqual([walk.path, told], [["a"], []], "an open row was pressed again");
  const none = walked([]);
  none.walk.open();
  assert.deepEqual([none.walk.path, none.told], [[], []], "a cursor on no row opened one");
});

it("a way out is followed by the key it wears on the row open deepest, and nowhere else", () => {
  windowed(THEME, true);
  const { row, walk } = walked(["a", "a/x"]);
  walk.toggle("a");
  walk.toggle("a/x");
  // The open row holding the deepest wears the same key's way out, and one more; a link among
  // the deepest row's facts wears a key too, and is no way out of it.
  const [deepest] = waysOf(row("a/x"), "o");
  const [holding, other] = waysOf(row("a"), "o", "r");
  const fact = new Drawn("a");
  fact.said.set("data-way", "m");
  row("a/x").block?.append(fact);
  walk.way("o");
  assert.deepEqual([deepest?.clicked, holding?.clicked], [1, 0], "the deepest row's way wasn't");
  for (const key of ["r", "m", "w"]) {
    walk.way(key);
  }
  assert.deepEqual(
    [deepest?.clicked, holding?.clicked, other?.clicked, fact.clicked],
    [1, 0, 0, 0],
    "a way out was followed from a row that isn't the one open deepest, or from no way out",
  );
});

it("a way out is followed whatever key it wears, one no selector could hold among them", () => {
  windowed(THEME, true);
  const { row, walk } = walked(["a"]);
  walk.toggle("a");
  const links = waysOf(row("a"), '"', "\\", "]", "o");
  for (const key of ['"', "\\", "]"]) {
    walk.way(key);
  }
  assert.deepEqual(
    links.map((each) => each.clicked),
    [1, 1, 1, 0],
  );
});

it("starting over leaves nothing open and the cursor no hand's", () => {
  windowed(THEME, true);
  const { told, walk } = walked(["a", "b"]);
  walk.toggle("b");
  told.length = 0;
  walk.startOver();
  assert.deepEqual([walk.path, walk.cursor, walk.put, told], [[], null, false, []]);
});

/**
 * Stands a way home in the document, as a redrawn page's head draws one, or none where
 * `there` is false, as in a folder carried off alone; `followed` counts each time it is.
 */
function homed(there = true): { followed: number } {
  const way = {
    followed: 0,
    click(): void {
      way.followed += 1;
    },
  };
  const querySelector = (asked: string): unknown =>
    there && asked === ".page-head a.way-home" ? way : null;
  Object.assign(globalThis.document, { querySelector });
  return way;
}

it("minus steps a layer out at a press and, with none left, goes up by the page's way home", () => {
  windowed(THEME, true);
  const way = homed();
  const names = ["sails"];
  let letGo = 0;
  const { walk } = walked(["a", "a/x"], {
    letGo: () => {
      letGo += 1;
      return names.pop() !== undefined;
    },
  });
  assert.deepEqual(pressed(walk, "Enter", "j", "Enter"), ["a/x", ["a", "a/x"]]);
  assert.deepEqual(pressed(walk, "-"), ["a/x", ["a"]], "minus didn't step out a level");
  assert.deepEqual(pressed(walk, "-"), ["a", []], "minus didn't step out of the last level");
  assert.deepEqual([letGo, way.followed], [0, 0], "minus left the page with a row still open");
  pressed(walk, "-");
  assert.deepEqual([letGo, way.followed], [1, 0], "minus went up past a name the page held");
  pressed(walk, "-");
  assert.deepEqual([letGo, way.followed], [2, 1], "minus, nothing left to step out of, stayed");
  assert.deepEqual([walk.cursor, walk.path], ["a", []], "going up moved the reader on the page");
});

it("Escape and the left arrow step out and never leave the page", () => {
  windowed(THEME, true);
  const way = homed();
  const { walk } = walked(["a"]);
  assert.deepEqual(pressed(walk, "Enter", "Escape", "Escape", "ArrowLeft"), ["a", []]);
  assert.equal(way.followed, 0, "a key that only steps out followed the way home");
});

it("minus goes nowhere on a page with no way home, and where there is no page", () => {
  windowed(THEME, true);
  homed(false);
  const { walk } = walked(["a"]);
  assert.doesNotThrow(() => pressed(walk, "-", "-"), "minus threw where no way home is");
  Reflect.deleteProperty(globalThis, "document");
  assert.doesNotThrow(() => minus()(), "minus threw where there is no page");
});

it("a minus held steps out of every layer and stops: going up takes a press of its own", () => {
  windowed(THEME, true);
  const way = homed();
  const { walk } = walked(["a", "a/x"]);
  assert.deepEqual(pressed(walk, "Enter", "j", "Enter")[1], ["a", "a/x"]);
  const minusKey = walk.keys()["-"];
  assert.ok(minusKey, "the walk answers no minus");
  for (let held = 0; held < 4; held += 1) {
    minusKey({ repeat: true });
  }
  assert.deepEqual([walk.path, way.followed], [[], 0], "a key held went up past the last layer");
  minus()({ repeat: true });
  assert.equal(way.followed, 0, "a page's own minus, held, went up");
  minusKey({ repeat: false });
  assert.equal(way.followed, 1, "a press of its own, nothing open, didn't go up");
});

it("a page's own minus steps out of the first of its layers that is there, in the order said", () => {
  windowed(THEME, true);
  const way = homed();
  const there = new Set(["cell", "name"]);
  const told: string[] = [];
  const layer = (name: string): [() => boolean, () => void] => [
    () => there.has(name),
    () => {
      told.push(name);
      there.delete(name);
    },
  ];
  const press = minus(layer("cell"), layer("name"));
  press();
  press();
  assert.deepEqual([told, way.followed], [["cell", "name"], 0], "a layer was passed over");
  press();
  assert.deepEqual([told, way.followed], [["cell", "name"], 1], "no layer there, and no way up");
});

it("the keys every outline answers alike step, open and shut on the walk they're made from", () => {
  windowed(THEME, true);
  const { walk } = walked(["a", "a/x", "b", "c"]);
  // Three rows are drawn, and each key is pressed from the end where a step of one row and a
  // step to an end land apart: a step down from the first, a step up from the last.
  assert.deepEqual(pressed(walk, "j"), ["b", []], "j didn't step one row down");
  assert.deepEqual(pressed(walk, "g", "ArrowDown"), ["b", []], "the down arrow, not one row down");
  assert.deepEqual(pressed(walk, "g", "G"), ["c", []], "G didn't go to the last row");
  assert.deepEqual(pressed(walk, "k"), ["b", []], "k didn't step one row up");
  assert.deepEqual(pressed(walk, "G", "ArrowUp"), ["b", []], "the up arrow, not one row up");
  assert.deepEqual(pressed(walk, "G", "g"), ["a", []], "g didn't go to the first row");
  assert.deepEqual(pressed(walk, "End"), ["c", []], "End didn't go to the last row");
  assert.deepEqual(pressed(walk, "Home"), ["a", []], "Home didn't go to the first row");
  assert.deepEqual(pressed(walk, "Enter"), ["a", ["a"]], "Return didn't open the cursor's row");
  assert.deepEqual(pressed(walk, "Enter"), ["a", []], "Return didn't shut the cursor's open row");
  assert.deepEqual(pressed(walk, "ArrowRight"), ["a", ["a"]], "the right arrow didn't open");
  assert.deepEqual(pressed(walk, "ArrowRight"), ["a", ["a"]], "the right arrow shut an open row");
  for (const out of ["-", "ArrowLeft", "Escape"]) {
    assert.deepEqual(pressed(walk, "j", "Enter", "G"), ["c", ["a", "a/x"]]);
    assert.deepEqual(pressed(walk, out), ["a/x", ["a"]], `${out} didn't step out a level`);
    assert.deepEqual(pressed(walk, out), ["a", []], `${out} didn't step out of the last level`);
    assert.deepEqual(pressed(walk, "ArrowRight"), ["a", ["a"]]);
  }
  assert.deepEqual(
    new Set(Object.keys(walk.keys())),
    new Set("j ArrowDown k ArrowUp g Home G End Enter ArrowRight - ArrowLeft Escape".split(" ")),
    "other keys than these",
  );
});

it("G and g at an end stay there, and on an outline with no row land on none", () => {
  const { said, walk } = walked(["a", "b", "c"]);
  assert.deepEqual([pressed(walk, "g"), walk.put], [["a", []], true], "g on the first left it");
  assert.deepEqual(pressed(walk, "G", "G"), ["c", []], "G on the last row left it");
  assert.equal(said.get("aria-activedescendant"), "row-2", "a screen reader wasn't told the last");
  const none = walked([]).walk;
  for (const key of ["G", "g", "End", "Home"]) {
    assert.deepEqual([pressed(none, key), none.put], [[null, []], false], `${key} on no rows`);
  }
});

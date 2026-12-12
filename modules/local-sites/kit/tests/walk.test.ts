// The walk of an outline: where the cursor stands and goes, what a press
// opens and shuts, what stepping out leaves, and the keys that do each,
// against rows that stand in for a page's (outlined.ts) and a page that
// draws them as the walk says they stand.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Marking } from "../outline.ts";
import { Walk, type Walking } from "../walk.ts";
import { Drawn, nth, outlineOf, Row, THEME, TIMING, windowed } from "./outlined.ts";

/**
 * A walk of rows named `ids`, on a page that draws each row on the way down open, a block under
 * it, and each row off it fainter while anything is open; `said` is what else the page hands
 * the walk. `told` keeps, in order, each time the way was followed and each drawing.
 */
function walked(ids: readonly string[], said: Partial<Walking> = {}) {
  const stood = outlineOf(...ids);
  const told: unknown[] = [];
  const redraw = (marking: Marking): void => {
    const { path } = walk;
    for (const row of stood.rows) {
      const on = path.includes(String(row.dataset["id"]));
      row.setAttribute("aria-expanded", String(on));
      row.block = on ? new Drawn() : null;
      row.firstElementChild.opacity = path.length > 0 && !on ? "0.45" : "1";
      row.drawing.opacity = path.length > 0 && !on ? "0.3" : "0.6";
    }
    told.push(marking);
    walk.drawn(marking);
  };
  const follows = (): void => {
    told.push(`follows ${walk.path.join(" ")}`);
  };
  const walk: Walk = new Walk(stood.outline, { redraw, follows, ...said });
  redraw({ arriving: false, scroll: false });
  told.length = 0;
  return { ...stood, walk, told };
}

/** Which rows of `rows` are drawn open, by the ids they're named by. */
function openOf(rows: readonly Row[]): string[] {
  return rows
    .filter((each) => each.said.get("aria-expanded") === "true")
    .map((each) => each.dataset["id"] ?? "");
}

it("until a hand puts the cursor anywhere it stands on the first row, whichever is drawn first", () => {
  const { rows, walk } = walked(["a", "b"]);
  assert.deepEqual([walk.cursor, walk.put], ["a", false]);
  rows.unshift(new Row("z"));
  walk.drawn({ arriving: false, scroll: false });
  assert.equal(walk.cursor, "z", "the cursor no hand put stayed off the first row");
  assert.equal(nth(rows, 0).marks.has("here"), true, "the first row wasn't marked");
});

it("a cursor a hand put on a row stays on it through a drawing", () => {
  const { rows, walk } = walked(["a", "b"]);
  walk.putOn("b");
  assert.deepEqual([walk.cursor, walk.put], ["b", true]);
  rows.unshift(new Row("z"));
  walk.drawn({ arriving: false, scroll: false });
  assert.equal(walk.cursor, "b", "a drawing moved the reader's cursor");
  assert.equal(nth(rows, 2).marks.has("here"), true, "the cursor's row wasn't marked");
});

it("a cursor whose row is drawn no more goes to the first row where nothing is open", () => {
  const { rows, walk } = walked(["a", "b", "c"]);
  walk.putOn("c");
  rows.pop();
  walk.drawn({ arriving: false, scroll: false });
  assert.equal(walk.cursor, "a");
});

it("a step puts the cursor a row on by the reader's hand, its sprig coming in, in the window", () => {
  const { rows, said, walk } = walked(["a", "b"]);
  walk.step(1);
  assert.deepEqual([walk.cursor, walk.put], ["b", true]);
  const on = nth(rows, 1);
  assert.deepEqual([on.marks.has("here"), on.marks.has("still")], [true, false]);
  assert.equal(on.firstElementChild.scrolled, 1, "the row stepped to wasn't brought in");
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
  const { rows, marks, walk } = walked(["a", "b"]);
  walk.putOn("b");
  walk.press();
  assert.deepEqual([walk.path, openOf(rows)], [["b"], ["b"]]);
  assert.equal(marks.has("has-open"), true, "the outline didn't say a row is open");
  walk.press();
  assert.deepEqual([walk.path, openOf(rows)], [[], []]);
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
  const { rows, walk } = walked(["a", "a/x", "a/y", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  assert.deepEqual(walk.path, ["a", "a/x"], "a row inside an open row shut the row holding it");
  walk.toggle("a/y");
  assert.deepEqual(
    [walk.path, openOf(rows)],
    [
      ["a", "a/y"],
      ["a", "a/y"],
    ],
  );
  assert.equal(walk.cursor, "a/y", "the cursor didn't go to the row opened");
  walk.toggle("b");
  assert.deepEqual([walk.path, openOf(rows)], [["b"], ["b"]]);
});

it("a press on an open row holding the one open deepest shuts what it holds, and it stays open", () => {
  windowed(THEME, true);
  const { rows, told, walk } = walked(["a", "a/x", "a/x/y"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.toggle("a/x/y");
  told.length = 0;
  walk.toggle("a");
  assert.deepEqual([walk.path, openOf(rows)], [["a"], ["a"]]);
  assert.deepEqual(told, ["follows a", { arriving: false, scroll: true }], "drawn as a shutting");
});

it("a press on a fold is the page's to answer, the cursor on it and nothing opened", () => {
  windowed(THEME, true);
  const unfolded: string[] = [];
  const { rows, told, walk } = walked(["a", "f"], { unfold: (id) => unfolded.push(id) });
  nth(rows, 1).marks.add("fold");
  walk.toggle("f");
  assert.deepEqual(unfolded, ["f"]);
  assert.deepEqual([walk.cursor, walk.put, walk.path, told], ["f", true, [], []]);
  walk.toggle("a");
  assert.deepEqual([unfolded, walk.path], [["f"], ["a"]], "a row that's no fold was handed on");
});

it("a page that folds nothing has a row marked as a fold open as any other", () => {
  windowed(THEME, true);
  const { rows, walk } = walked(["a", "f"]);
  nth(rows, 1).marks.add("fold");
  walk.toggle("f");
  assert.deepEqual(walk.path, ["f"]);
});

it("stepping out shuts a level at a press, the cursor going to the row it shut", () => {
  windowed(THEME, true);
  const { walk } = walked(["a", "a/x", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.putOn("b");
  walk.stepOut();
  assert.deepEqual([walk.path, walk.cursor], [["a"], "a/x"]);
  walk.stepOut();
  assert.deepEqual([walk.path, walk.cursor], [[], "a"]);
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
  const { found, walk } = walked(["a", "a/x"]);
  const [deepest, elsewhere] = [new Drawn(), new Drawn()];
  found.set('.deepest > [role=group] > .ways a[data-way="o"]', deepest);
  found.set('.open > [role=group] > .ways a[data-way="r"]', elsewhere);
  found.set('a[data-way="r"]', elsewhere);
  walk.way("o");
  assert.equal(deepest.clicked, 1, "the deepest row's way out wasn't followed");
  walk.way("r");
  assert.deepEqual([deepest.clicked, elsewhere.clicked], [1, 0], "a way out was followed unasked");
});

it("a row that went away takes what it held open with it, the cursor going to the row holding it", () => {
  windowed(THEME, true);
  const { rows, walk } = walked(["a", "a/x", "a/x/y", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.toggle("a/x/y");
  assert.equal(walk.shutGone(), false, "a row shut while every open row is drawn");
  assert.deepEqual(walk.path, ["a", "a/x", "a/x/y"]);
  rows.splice(1, 1);
  assert.equal(walk.shutGone(), true, "the row that went wasn't said to have");
  assert.deepEqual(walk.path, ["a"], "the row inside the one that went stayed open, unseen");
  rows.splice(1, 1);
  walk.drawn({ arriving: false, scroll: false });
  assert.equal(walk.cursor, "a", "the cursor didn't go to the innermost open row still drawn");
});

it("a cursor whose row is drawn no more goes to the innermost open row still drawn", () => {
  windowed(THEME, true);
  const { rows, walk } = walked(["a", "a/x", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.putOn("b");
  rows.pop();
  walk.drawn({ arriving: false, scroll: false });
  assert.equal(walk.cursor, "a/x", "the cursor went to the first row, or the outermost open");
  assert.deepEqual(walk.path, ["a", "a/x"], "a cursor's row going shut a row");
});

it("a page sets what is open without a press, as landing on an address does", () => {
  windowed(THEME, true);
  const { told, walk } = walked(["a", "a/x"]);
  walk.path = ["a", "a/x"];
  assert.deepEqual([walk.path, told], [["a", "a/x"], []], "setting what's open drew or followed");
  walk.stepOut();
  assert.deepEqual(walk.path, ["a"], "the row set open deepest wasn't the one stepped out of");
});

it("starting over leaves nothing open and the cursor no hand's", () => {
  windowed(THEME, true);
  const { told, walk } = walked(["a", "b"]);
  walk.toggle("b");
  told.length = 0;
  walk.startOver();
  assert.deepEqual([walk.path, walk.cursor, walk.put, told], [[], null, false, []]);
});

it("an opening is followed, then drawn with its row in the window, and the rows off the way step back", () => {
  windowed(THEME, false);
  const { rows, told, walk } = walked(["a", "b"]);
  walk.toggle("a");
  assert.deepEqual(told, ["follows a", { arriving: false, scroll: true }]);
  const [grew] = (nth(rows, 0).block?.moved ?? []) as { frames: { opacity: number }[] }[];
  assert.deepEqual(
    grew?.frames.map((each) => each.opacity),
    [0, 1],
    "the block under the opened row didn't come in",
  );
  assert.deepEqual(
    nth(rows, 1).firstElementChild.moved,
    [{ frames: [{ opacity: "1" }, { opacity: "0.45" }], timing: TIMING }],
    "the row off the way didn't step back from where it stood before the drawing",
  );
});

it("a shutting is followed at once, and drawn once its block has folded, the window left where it is", () => {
  windowed(THEME, false);
  const { rows, told, walk } = walked(["a", "b"]);
  walk.toggle("a");
  const block = nth(rows, 0).block;
  const off = nth(rows, 1).firstElementChild;
  told.length = 0;
  off.moved.length = 0;
  walk.toggle("a");
  assert.deepEqual(told, ["follows "], "the outline was drawn before the block had folded away");
  assert.deepEqual(walk.path, []);
  block?.heard.get("finish")?.();
  block?.heard.get("cancel")?.();
  assert.deepEqual(told, ["follows ", { arriving: false, scroll: false }], "drawn other than once");
  assert.deepEqual(
    off.moved,
    [{ frames: [{ opacity: "0.45" }, { opacity: "1" }], timing: TIMING }],
    "the row that stepped back didn't come forward",
  );
});

it("the part of a row a page says steps back is the one that does, opening and shutting", () => {
  windowed(THEME, false);
  const part = (row: HTMLElement): Element => (row as unknown as Row).drawing as unknown as Element;
  const { rows, walk } = walked(["a", "b"], { part });
  const off = nth(rows, 1);
  walk.toggle("a");
  const stepsBack = { frames: [{ opacity: "0.6" }, { opacity: "0.3" }], timing: TIMING };
  assert.deepEqual([off.firstElementChild.moved, off.drawing.moved], [[], [stepsBack]]);
  const block = nth(rows, 0).block;
  walk.toggle("a");
  block?.heard.get("finish")?.();
  const comesBack = { frames: [{ opacity: "0.3" }, { opacity: "0.6" }], timing: TIMING };
  assert.deepEqual([off.firstElementChild.moved, off.drawing.moved], [[], [stepsBack, comesBack]]);
});

it("the keys every outline answers alike do the walk's own step, press, open and step out", () => {
  const { walk } = walked(["a"]);
  const did: unknown[] = [];
  Object.assign(walk, {
    step: (by: number) => did.push(by),
    press: () => did.push("press"),
    open: () => did.push("open"),
    stepOut: () => did.push("out"),
  });
  const keys = walk.keys();
  const wanted: Readonly<Record<string, unknown>> = {
    j: 1,
    ArrowDown: 1,
    k: -1,
    ArrowUp: -1,
    g: Number.NEGATIVE_INFINITY,
    Home: Number.NEGATIVE_INFINITY,
    G: Number.POSITIVE_INFINITY,
    End: Number.POSITIVE_INFINITY,
    Enter: "press",
    ArrowRight: "open",
    "-": "out",
    ArrowLeft: "out",
    Escape: "out",
  };
  assert.deepEqual(
    new Set(Object.keys(keys)),
    new Set(Object.keys(wanted)),
    "other keys than these",
  );
  for (const [key, does] of Object.entries(wanted)) {
    did.length = 0;
    keys[key]?.();
    assert.deepEqual(did, [does], `${key} did other than it says`);
  }
});

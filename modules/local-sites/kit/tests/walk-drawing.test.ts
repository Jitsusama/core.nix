// What a drawing of an outline does, in the order the walk holds: the
// cursor settled, a row that went away shut, a block still folding away
// settled, and what an opening and a shutting let arrive, on a page that
// stands in for one drawn as an outline (walked.ts). The steps a reader
// takes are walk.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { THEME, TIMING, windowed } from "./outlined.ts";
import { walked } from "./walked.ts";

it("until a hand puts the cursor anywhere it stands on the first row, whichever is drawn first", () => {
  const { there, row, walk, again } = walked(["a", "b"]);
  assert.deepEqual([walk.cursor, walk.put], ["a", false]);
  there.unshift("z");
  again();
  assert.equal(walk.cursor, "z", "the cursor no hand put stayed off the first row");
  assert.equal(row("z").marks.has("here"), true, "the first row wasn't marked");
});

it("a cursor a hand put on a row stays on it through a drawing", () => {
  const { there, row, walk, again } = walked(["a", "b"]);
  walk.putOn("b");
  assert.deepEqual([walk.cursor, walk.put], ["b", true]);
  there.unshift("z");
  again();
  assert.equal(walk.cursor, "b", "a drawing moved the reader's cursor");
  assert.equal(row("b").marks.has("here"), true, "the cursor's row wasn't marked");
});

it("a cursor whose row is drawn no more goes to the first row where nothing is open", () => {
  const { there, walk, again } = walked(["a", "b", "c"]);
  walk.putOn("c");
  there.pop();
  again();
  assert.equal(walk.cursor, "a");
});

it("a row that went away takes what it held open with it, the cursor going to the row holding it", () => {
  windowed(THEME, true);
  const { there, told, walk, again } = walked(["a", "a/x", "a/x/y", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.toggle("a/x/y");
  told.length = 0;
  again();
  assert.deepEqual(walk.path, ["a", "a/x", "a/x/y"], "a row shut while every open row is drawn");
  assert.deepEqual(told, ["draws a a/x a/x/y"], "drawn twice, or followed, with no row gone");
  there.splice(there.indexOf("a/x"), 1);
  told.length = 0;
  again();
  assert.deepEqual(walk.path, ["a"], "the row inside the one that went stayed open, unseen");
  assert.deepEqual(
    told,
    ["draws a a/x a/x/y", "draws a", "follows a"],
    "the outline wasn't drawn again without the row that went, and the way then followed",
  );
  assert.equal(walk.cursor, "a", "the cursor didn't go to the innermost open row still drawn");
});

it("a cursor whose row is drawn no more goes to the innermost open row still drawn", () => {
  windowed(THEME, true);
  const { there, walk, again } = walked(["a", "a/x", "b"]);
  walk.toggle("a");
  walk.toggle("a/x");
  walk.putOn("b");
  there.pop();
  again();
  assert.equal(walk.cursor, "a/x", "the cursor went to the first row, or the outermost open");
  assert.deepEqual(walk.path, ["a", "a/x"], "a cursor's row going shut a row");
});

it("a page sets what is open without a press, as landing on an address does", () => {
  windowed(THEME, true);
  const { open, told, walk, again } = walked(["a", "a/x"]);
  walk.path = ["a", "a/x"];
  assert.deepEqual([walk.path, told], [["a", "a/x"], []], "setting what's open drew or followed");
  again();
  assert.deepEqual(open(), ["a", "a/x"]);
  walk.stepOut();
  assert.deepEqual(walk.path, ["a"], "the row set open deepest wasn't the one stepped out of");
});

it("a page with nothing to draw from yet leaves the way and the cursor as they stand", () => {
  const { marks, row, state, told, walk, again } = walked(["a", "b"]);
  state.heard = false;
  walk.path = ["gone"];
  walk.putOn("gone");
  again({ arriving: true, scroll: true });
  assert.deepEqual([walk.path, walk.cursor, told], [["gone"], "gone", []]);
  assert.deepEqual(
    [marks.has("has-open"), row("a").line.scrolled],
    [false, 0],
    "marked all the same",
  );
  state.heard = true;
  again();
  assert.deepEqual([walk.path, walk.cursor, told], [[], "a", ["draws gone", "draws ", "follows "]]);
  assert.equal(
    marks.has("has-open"),
    false,
    "said a row is open before the one that went was shut",
  );
});

it("a page that says nothing of hiding has a row drawn no more shut, as one that hides none", () => {
  windowed(THEME, true);
  const { there, told, walk, again } = walked(["a", "a/x", "b"], { hides: undefined });
  walk.toggle("a");
  walk.toggle("a/x");
  there.splice(there.indexOf("a/x"), 1);
  told.length = 0;
  again();
  assert.deepEqual(
    [walk.path, told],
    [["a"], ["draws a a/x", "draws a", "follows a"]],
    "a row that went stayed open, unseen, on a page with no word on hiding",
  );
});

it("an opening is followed, then drawn with its row in the window, and the rows off the way step back", () => {
  windowed(THEME, false);
  const { row, told, walk } = walked(["a", "b"]);
  walk.toggle("a");
  assert.deepEqual(told, ["follows a", "draws a"]);
  assert.equal(row("a").line.scrolled, 1, "the opened row wasn't brought into the window");
  const [grew] = (row("a").block?.moved ?? []) as { frames: { opacity: number }[] }[];
  assert.deepEqual(
    grew?.frames.map((each) => each.opacity),
    [0, 1],
    "the block under the opened row didn't come in",
  );
  assert.deepEqual(
    row("b").line.moved,
    [{ frames: [{ opacity: "1" }, { opacity: "0.45" }], timing: TIMING }],
    "the row off the way didn't step back from where it stood before the drawing",
  );
});

it("a shutting is followed at once, and drawn once its block has folded, the window left where it is", () => {
  windowed(THEME, false);
  const { row, told, walk } = walked(["a", "b"]);
  walk.toggle("a");
  const { block } = row("a");
  const off = row("b").line;
  told.length = 0;
  off.moved.length = 0;
  row("a").line.scrolled = 0;
  walk.toggle("a");
  assert.deepEqual(told, ["follows "], "the outline was drawn before the block had folded away");
  assert.deepEqual(walk.path, []);
  block?.heard.get("finish")?.();
  block?.heard.get("cancel")?.();
  assert.deepEqual(told, ["follows ", "draws "], "drawn other than once");
  assert.equal(row("a").line.scrolled, 0, "a shutting moved the window");
  assert.deepEqual(
    off.moved,
    [{ frames: [{ opacity: "0.45" }, { opacity: "1" }], timing: TIMING }],
    "the row that stepped back didn't come forward",
  );
  walk.toggle("a");
  assert.equal(block?.stopped, 0, "a folding long over was called off as its row opened anew");
});

it("a row pressed again while its block folds away opens again, whole", () => {
  windowed(THEME, false);
  const { open, row, told, walk } = walked(["a", "b"]);
  walk.toggle("a");
  const { block } = row("a");
  walk.toggle("a");
  assert.deepEqual(block?.held, { blockSize: "0px", opacity: 0, overflow: "clip" });
  told.length = 0;
  walk.toggle("a");
  assert.deepEqual([walk.path, open()], [["a"], ["a"]], "the second press didn't open the row");
  assert.equal(row("a").block?.held, undefined, "the row stood open over a block folded away");
  assert.deepEqual(told, ["follows a", "draws a"]);
  block?.heard.get("finish")?.();
  block?.heard.get("cancel")?.();
  assert.deepEqual(told, ["follows a", "draws a"], "the folding's end drew the outline again");
});

it("a row pressed inside a block folding away opens, and the row holding it with it, whole", () => {
  windowed(THEME, false);
  const { open, row, walk } = walked(["a", "a/x"]);
  walk.toggle("a");
  walk.toggle("a");
  walk.toggle("a/x");
  assert.deepEqual(open(), ["a", "a/x"], "the press didn't open the row and the one holding it");
  assert.equal(row("a").block?.held, undefined, "the row holding it stood open, folded away");
});

it("a row opened while another's block folds away is drawn once, the folding left to no end", () => {
  windowed(THEME, false);
  const { open, row, told, walk } = walked(["a", "b"]);
  walk.toggle("a");
  const { block } = row("a");
  walk.toggle("a");
  told.length = 0;
  walk.toggle("b");
  assert.deepEqual([walk.path, open()], [["b"], ["b"]]);
  const moved = row("a").line.moved.length;
  block?.heard.get("finish")?.();
  assert.deepEqual(told, ["follows b", "draws b"], "the folding's end drew the outline again");
  assert.equal(row("a").line.moved.length, moved, "the folding's end moved a row drawn since");
  assert.equal(block?.stopped, 0, "a block whose row stayed shut was stood back whole");
});

it("a level stepped out of while the one inside it folds away is drawn once both have gone", () => {
  windowed(THEME, false);
  const { open, row, told, walk } = walked(["a", "a/x"]);
  walk.toggle("a");
  walk.toggle("a/x");
  const [outer, inner] = [row("a").block, row("a/x").block];
  walk.stepOut();
  assert.deepEqual(
    [outer?.held, inner?.held],
    [undefined, { blockSize: "0px", opacity: 0, overflow: "clip" }],
    "the block that folded away wasn't the one under the row shut",
  );
  told.length = 0;
  walk.stepOut();
  inner?.heard.get("finish")?.();
  assert.deepEqual(told, ["follows "], "the inner block's end drew the outer before it had folded");
  assert.equal(inner?.stopped, 0, "the inner block sprang back whole as the outer folded");
  outer?.heard.get("finish")?.();
  assert.deepEqual([told, walk.path, open()], [["follows ", "draws "], [], []]);
});

it("a row opened again while it and each row holding it fold away stands whole, as they do", () => {
  windowed(THEME, false);
  const { open, row, told, walk } = walked(["a", "a/x", "a/x/y"]);
  const ids = ["a", "a/x", "a/x/y"];
  for (const id of ids) {
    walk.toggle(id);
  }
  const blocks = ids.map((id) => row(id).block);
  // Each level is stepped out of while the one inside it still folds, and nothing is drawn.
  walk.stepOut();
  walk.stepOut();
  walk.stepOut();
  assert.deepEqual([walk.path, blocks.filter((block) => block?.held === undefined)], [[], []]);
  told.length = 0;
  walk.toggle("a/x/y");
  assert.deepEqual(open(), ids, "the press didn't open the row and each row holding it");
  assert.deepEqual(
    ids.filter((id) => row(id).block?.held !== undefined),
    [],
    "these rows stood open over a block folded away",
  );
  for (const block of blocks) {
    block?.heard.get("finish")?.();
  }
  assert.deepEqual(
    told,
    ["follows a a/x a/x/y", "draws a a/x a/x/y"],
    "a folding's end drew the outline again",
  );
});

it("a drawing that comes while a block folds away draws without it, the folding left to no end", () => {
  windowed(THEME, false);
  const { row, told, walk, again } = walked(["a", "b"]);
  walk.toggle("a");
  const { block } = row("a");
  walk.toggle("a");
  told.length = 0;
  again();
  const moved = row("b").line.moved.length;
  block?.heard.get("finish")?.();
  assert.deepEqual(told, ["draws "], "the folding's end drew the outline again");
  assert.equal(row("b").line.moved.length, moved, "the folding's end moved a row drawn since");
});

it("a row set open again while its block folds away, as by an address, is drawn whole", () => {
  windowed(THEME, false);
  const { open, row, told, walk, again } = walked(["a", "b"]);
  walk.toggle("a");
  const { block } = row("a");
  walk.toggle("a");
  walk.path = ["a"];
  told.length = 0;
  again();
  assert.deepEqual([open(), row("a").block?.held], [["a"], undefined], "open over nothing");
  block?.heard.get("finish")?.();
  assert.deepEqual(told, ["draws a"], "the folding's end drew the outline again");
});

it("the part of a row a page says steps back is the one that does, opening and shutting", () => {
  windowed(THEME, false);
  const { row, walk } = walked(["a", "b"], {
    part: (each) => each.querySelector(":scope > .line > span"),
  });
  const off = row("b");
  walk.toggle("a");
  const stepsBack = { frames: [{ opacity: "0.6" }, { opacity: "0.3" }], timing: TIMING };
  assert.deepEqual([off.line.moved, off.drawing.moved], [[], [stepsBack]]);
  const { block } = row("a");
  walk.toggle("a");
  block?.heard.get("finish")?.();
  const comesBack = { frames: [{ opacity: "0.3" }, { opacity: "0.6" }], timing: TIMING };
  assert.deepEqual([off.line.moved, off.drawing.moved], [[], [stepsBack, comesBack]]);
});

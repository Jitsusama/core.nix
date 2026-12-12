// What every outline does with its rows: how the row the reader is on is
// marked, which rows hold a row, and what a row opening or shutting lets
// arrive, each against rows that stand in for a page's (outlined.ts).

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { arrive, holdersOf, leave, markRows, strengths } from "../outline.ts";
import { Drawn, nth, outlineOf, type Row, scrolled, THEME, TIMING, windowed } from "./outlined.ts";

it("marks the cursor's row alone, names it to a screen reader and scrolls to it only when asked", () => {
  const { rows, said, outline } = outlineOf("a", "b", "c");
  markRows(outline, "b", { arriving: false, scroll: false });
  assert.deepEqual(
    rows.map((each) => [each.id, each.said.get("aria-selected"), each.marks.has("here")]),
    [
      ["row-0", "false", false],
      ["row-1", "true", true],
      ["row-2", "false", false],
    ],
  );
  assert.equal(said.get("aria-activedescendant"), "row-1", "a screen reader wasn't told the row");
  assert.equal(nth(rows, 1).firstElementChild.scrolled, 0, "a row was scrolled to unasked");
  markRows(outline, "c", { arriving: true, scroll: true });
  assert.equal(nth(rows, 1).marks.has("here"), false, "the row the cursor left kept its mark");
  assert.equal(said.get("aria-activedescendant"), "row-2", "the row told wasn't the cursor's");
  assert.equal(nth(rows, 2).firstElementChild.scrolled, 1, "the cursor's row wasn't scrolled to");
});

it("the sprig comes in on a row the cursor arrives at, and a row it stays on keeps its own", () => {
  const { rows, outline } = outlineOf("a", "b");
  const stills = (): boolean[] => rows.map((each) => each.marks.has("still"));
  markRows(outline, "a", { arriving: false, scroll: false });
  assert.deepEqual(stills(), [true, false], "a row drawn under the cursor let its sprig come in");
  markRows(outline, "a", { arriving: true, scroll: false });
  assert.deepEqual(stills(), [true, false], "a sprig already there came in again");
  markRows(outline, "b", { arriving: true, scroll: false });
  assert.deepEqual(stills(), [false, false], "the sprig didn't come in where the cursor moved");
  markRows(outline, "b", { arriving: false, scroll: false });
  assert.deepEqual(stills(), [false, false], "a drawing stilled a sprig still coming in");
});

it("a cursor on no row drawn names none to a screen reader", () => {
  const { rows, said, outline } = outlineOf("a", "b");
  markRows(outline, "a", { arriving: false, scroll: false });
  markRows(outline, "gone", { arriving: false, scroll: false });
  assert.equal(said.has("aria-activedescendant"), false, "a row no longer the cursor's was told");
  assert.deepEqual(
    rows.map((each) => each.marks.has("here")),
    [false, false],
  );
});

it("the rows holding a row are named the outermost first, and none hold a row at the top", () => {
  const { rows } = outlineOf("a", "a/b", "a/b/c", "d");
  const held = (at: number): string[] => holdersOf(nth(rows, at) as unknown as HTMLElement);
  assert.deepEqual(held(2), ["a", "a/b"]);
  assert.deepEqual(held(1), ["a"]);
  assert.deepEqual([held(0), held(3)], [[], []], "a row at the top was held by another");
});

it("a block arrives over the theme's time on its curve, and at once where it says neither", () => {
  const { rows, outline } = outlineOf("a");
  const timings = (): unknown[] => {
    const block = new Drawn();
    nth(rows, 0).block = block;
    arrive(outline, "a", new Map());
    return (block.moved as { timing: unknown }[]).map((each) => each.timing);
  };
  windowed(THEME, false);
  assert.deepEqual(timings(), [TIMING]);
  windowed({}, false);
  assert.deepEqual(timings(), [{ duration: 0, easing: "ease" }]);
});

it("the rows drawn fainter than before step back from where they stood, and the rest don't move", () => {
  windowed(THEME, false);
  const { rows, outline } = outlineOf("a", "b");
  const before = strengths(outline);
  nth(rows, 1).firstElementChild.opacity = "0.45";
  arrive(outline, "a", before);
  assert.deepEqual(nth(rows, 0).firstElementChild.moved, [], "a row as strong as before faded");
  assert.deepEqual(
    nth(rows, 1).firstElementChild.moved,
    [{ frames: [{ opacity: "1" }, { opacity: "0.45" }], timing: TIMING }],
    "the row off the way didn't step back from where it stood",
  );
});

it("an opened row's block grows from nothing, the window scrolled no further than its line allows", () => {
  windowed(THEME, false);
  const { rows, outline } = outlineOf("a");
  const row = nth(rows, 0);
  const block = new Drawn();
  Object.assign(block, { top: 860, bottom: 900 });
  row.firstElementChild.top = 60;
  row.block = block;
  arrive(outline, "a", new Map());
  assert.deepEqual(scrolled, [{ top: 60, behavior: "smooth" }], "100 under, its line 60 down");
  const [grew] = block.moved as { frames: { blockSize: string }[] }[];
  assert.deepEqual(
    grew?.frames.map((each) => each.blockSize),
    ["0px", "40px"],
  );
});

it("a shutting row's block folds away before what follows, which is done once however it ends", () => {
  windowed(THEME, false);
  const { rows } = outlineOf("a");
  const row = nth(rows, 0);
  const block = new Drawn();
  Object.assign(block, { top: 860, bottom: 900 });
  row.block = block;
  let followed = 0;
  leave(row as unknown as HTMLElement, () => {
    followed += 1;
  });
  assert.equal(followed, 0, "what follows was done before the block had folded away");
  const [folded] = block.moved as { frames: { blockSize: string }[]; timing: unknown }[];
  assert.deepEqual(
    folded?.frames.map((each) => each.blockSize),
    ["40px", "0px"],
  );
  assert.deepEqual(folded?.timing, { ...TIMING, fill: "forwards" }, "the block sprang back open");
  block.heard.get("finish")?.();
  block.heard.get("cancel")?.();
  assert.equal(followed, 1, "what follows was done other than once");
});

it("a row with no block under it is left at once", () => {
  windowed(THEME, false);
  let followed = 0;
  leave(nth(outlineOf("a").rows, 0) as unknown as HTMLElement, () => {
    followed += 1;
  });
  assert.equal(followed, 1);
});

it("with less motion asked for nothing fades, grows or folds, and a scroll that's needed jumps", () => {
  windowed(THEME, true);
  const { rows, outline } = outlineOf("a", "b");
  const row = nth(rows, 0);
  const block = new Drawn();
  Object.assign(block, { top: 860, bottom: 900 });
  row.firstElementChild.top = 60;
  row.block = block;
  const before = strengths(outline);
  nth(rows, 1).firstElementChild.opacity = "0.45";
  arrive(outline, "a", before);
  assert.deepEqual(scrolled, [{ top: 60, behavior: "instant" }], "a scroll needed didn't jump");
  let followed = 0;
  leave(row as unknown as HTMLElement, () => {
    followed += 1;
  });
  assert.equal(followed, 1, "a row didn't shut at once");
  assert.deepEqual([...block.moved, ...nth(rows, 1).firstElementChild.moved], []);
});

it("the part of a row a page says steps back is the one that does", () => {
  windowed(THEME, false);
  const { rows, outline } = outlineOf("a", "b");
  const part = (row: HTMLElement): Element => (row as unknown as Row).drawing as unknown as Element;
  // The drawing starts fainter than the line, so a strength read off the line would show.
  nth(rows, 1).drawing.opacity = "0.6";
  const before = strengths(outline, part);
  assert.deepEqual(
    [...before],
    [
      ["a", "1"],
      ["b", "0.6"],
    ],
  );
  nth(rows, 1).drawing.opacity = "0.3";
  arrive(outline, "a", before, part);
  assert.deepEqual(nth(rows, 1).firstElementChild.moved, [], "the row's line faded instead");
  assert.deepEqual(nth(rows, 1).drawing.moved, [
    { frames: [{ opacity: "0.6" }, { opacity: "0.3" }], timing: TIMING },
  ]);
});

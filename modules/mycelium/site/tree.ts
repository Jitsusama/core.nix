// The outline as it is written into the page, and the two things the page
// reads back of a row: which one a press or the pointer is on, and the part
// of it that fades as another opens. The outline is redrawn only when its
// markup moved, so a reading that changes nothing draws nothing, and says
// when it was, so what is fitted to its lines is fitted again. Finding a
// row by its id, and marking the one the reader is on, are the kit's
// (outline.ts there).

/** Writes `markup` into `tree` when it differs from what was last written there, and says so. */
function write(tree: HTMLElement, markup: string): boolean {
  const moved = tree.dataset["drawn"] !== markup;
  if (moved) {
    tree.dataset["drawn"] = markup;
    tree.innerHTML = markup;
  }
  return moved;
}

/**
 * The row whose own line `target` is on or in, and nothing for its facts
 * or its ways out; with `marks`, the row whose marks it is on too, which
 * the pointer is over as it is over the line they lie on.
 */
function lineOf(target: EventTarget | null, marks = false): HTMLElement | undefined {
  const own = marks ? ".line, .kid, .cells" : ".line, .kid";
  const row = target instanceof Element ? target.closest(own)?.parentElement : null;
  return row instanceof HTMLElement && row.dataset["id"] !== undefined ? row : undefined;
}

/** The small mark on a row's line, the drawing that fades as a row beside it opens. */
function markOf(row: HTMLElement): Element | null {
  return row.querySelector(":scope > :is(.line, .kid) > .g");
}

export { lineOf, markOf, write };

// The outline as it is written into the page, and the two things the page
// reads back of a row: which one a press or the pointer is on, and the part
// of it that fades as another opens. The outline is redrawn only when its
// markup moved, so a reading that changes nothing draws nothing. Finding a
// row by its id, and marking the one the reader is on, are the kit's
// (outline.ts there).

/** Writes `markup` into `tree` when it differs from what was last written there. */
function write(tree: HTMLElement, markup: string): void {
  if (tree.dataset["drawn"] !== markup) {
    tree.dataset["drawn"] = markup;
    tree.innerHTML = markup;
  }
}

/** The row whose own line `target` is on or in, and nothing for its facts or its ways out. */
function lineOf(target: EventTarget | null): HTMLElement | undefined {
  const line = target instanceof Element ? target.closest(".line, .kid") : null;
  const row = line?.parentElement;
  return row instanceof HTMLElement && row.dataset["id"] !== undefined ? row : undefined;
}

/** The small mark on a row's line, the drawing that fades as a row beside it opens. */
function markOf(row: HTMLElement): Element | null {
  return row.querySelector(":scope > :is(.line, .kid) > .g");
}

export { lineOf, markOf, write };

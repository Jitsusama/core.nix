// The page's own parts, acted on with only what each is given: finding an element the markup
// holds and writing the outline into its place. What any outline does with its rows, and
// where the cursor is and what is open, are the kit's: its outline.ts and its walk.ts.

import { rowOf } from "../../local-sites/kit/outline.ts";

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the machines' page draws into`);
  }
  return found;
}

/** What each place was last written with, so the same markup is never written twice. */
const drawn = new WeakMap<Element, string>();

/** The way out focus is on inside `outline`, as the row it leaves and the key it wears. */
function focusedWay(outline: HTMLElement): readonly [string, string] | undefined {
  const focused = document.activeElement;
  const inside = focused instanceof HTMLAnchorElement && outline.contains(focused);
  if (!inside) {
    return undefined;
  }
  const row = focused.closest<HTMLElement>("[role=treeitem]")?.dataset["id"];
  const way = focused.dataset["way"];
  return row === undefined || way === undefined ? undefined : [row, way];
}

/**
 * Writes `html` into `outline` only when it differs from what was last written there, so a
 * record that changes nothing drawn leaves the page as it stood. When it does, and focus was on
 * a way out of a row, focus goes to the same way of the same row drawn again, so a redraw never
 * drops the reader back to the top of the page.
 */
function write(outline: HTMLElement, html: string): void {
  if (drawn.get(outline) === html) {
    return;
  }
  drawn.set(outline, html);
  const way = focusedWay(outline);
  outline.innerHTML = html;
  if (way !== undefined) {
    rowOf(outline, way[0])
      ?.querySelector<HTMLElement>(`:scope > [role=group] > .ways a[data-way="${way[1]}"]`)
      ?.focus({ preventScroll: true });
  }
}

export { element, write };

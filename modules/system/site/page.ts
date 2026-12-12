// The page's own parts, acted on with only what each is given: finding an element the markup
// holds and writing the outline into its place, setting in place what changed where the rows
// drawn are the same rows, so a reading takes no selection, no press in flight and no word
// under the pointer with it. What any outline does with its rows, and where the cursor is and
// what is open, are the kit's: its outline.ts and its walk.ts.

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

/** The name a row is drawn under, which no other row has; none for what is no row. */
function rowName(node: Node): string | undefined {
  return node instanceof HTMLElement ? node.dataset["id"] : undefined;
}

/** Sets the attributes of `have` to those of `want`, touching only what differs. */
function setAttributes(have: Element, want: Element): void {
  for (const name of have.getAttributeNames()) {
    if (!want.hasAttribute(name)) {
      have.removeAttribute(name);
    }
  }
  for (const name of want.getAttributeNames()) {
    const value = want.getAttribute(name) ?? "";
    if (have.getAttribute(name) !== value) {
      have.setAttribute(name, value);
    }
  }
}

/**
 * Makes what `have` holds what `want` holds, keeping each node that is still drawn: a row is
 * known again by its name wherever it now stands, and anything else by its place and kind.
 * What is new is taken from `want`, and what is drawn no more is taken out.
 */
function setChildren(have: Node, want: Node): void {
  const rows = new Map<string, ChildNode>();
  for (const child of have.childNodes) {
    const name = rowName(child);
    if (name !== undefined) {
      rows.set(name, child);
    }
  }
  let at = have.firstChild;
  for (const next of [...want.childNodes]) {
    const name = rowName(next);
    const kept = name === undefined ? at : rows.get(name);
    const same =
      kept !== null &&
      kept !== undefined &&
      kept.nodeName === next.nodeName &&
      rowName(kept) === name;
    if (!same) {
      have.insertBefore(next, at);
    } else if (kept === at) {
      at = kept.nextSibling;
      set(kept, next);
    } else {
      have.insertBefore(kept, at);
      set(kept, next);
    }
  }
  while (at !== null) {
    const gone = at;
    at = gone.nextSibling;
    gone.remove();
  }
}

/** Makes `have` read as `want` does, both of one kind: its words, or its attributes and all it holds. */
function set(have: Node, want: Node): void {
  if (have instanceof Element && want instanceof Element) {
    setAttributes(have, want);
    setChildren(have, want);
  } else if (have.nodeValue !== want.nodeValue) {
    have.nodeValue = want.nodeValue;
  }
}

/**
 * Writes `html` into `outline` only when it differs from what was last written there, so a
 * record that changes nothing drawn leaves the page as it stood. When it does, each row drawn
 * before and again is left standing and only what changed in it is set, so a selection in it,
 * a press begun on it and the words the pointer rests on stay; a row drawn no more is taken
 * out, and a new one put in. Where focus was on a way out of a row that was drawn anew, focus
 * goes to the same way of the same row, so a redraw never drops the reader back to the top of
 * the page.
 */
function write(outline: HTMLElement, html: string): void {
  if (drawn.get(outline) === html) {
    return;
  }
  drawn.set(outline, html);
  const way = focusedWay(outline);
  const next = document.createElement("template");
  next.innerHTML = html;
  setChildren(outline, next.content);
  if (way !== undefined) {
    rowOf(outline, way[0])
      ?.querySelector<HTMLElement>(`:scope > [role=group] > .ways a[data-way="${way[1]}"]`)
      ?.focus({ preventScroll: true });
  }
}

export { element, write };

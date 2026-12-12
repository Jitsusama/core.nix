// The page's own parts, acted on with only what each is given: finding an
// element the markup holds, writing into one, the room the hull has and the
// names that fit it, the row a press landed on and the part of a row that
// steps back. What any outline does with its rows, and where the cursor is
// and what is open, are the kit's: its outline.ts and its walk.ts.

import type { Room } from "./hold.ts";

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the disk's page draws into`);
  }
  return found;
}

const written = new WeakMap<Element, string>();

/**
 * Writes `html` into `into` only when it differs from what was last written there, so a
 * reading that changes nothing on this part of the page leaves it as it stood. When it
 * does, and focus was on a way out inside, focus goes to the same way drawn again, so a
 * redraw never drops the reader back to the top of the page.
 */
function write(into: Element, html: string): void {
  if (written.get(into) === html) {
    return;
  }
  written.set(into, html);
  const focused = document.activeElement;
  const way =
    focused !== null && focused !== into && into.contains(focused)
      ? focused.getAttribute("data-way")
      : null;
  into.innerHTML = html;
  if (way !== null) {
    into.querySelector<HTMLElement>(`[data-way="${way}"]`)?.focus({ preventScroll: true });
  }
}

/**
 * The room the hull has once the hold is open in `outline`: from the names' edge to the
 * outline's far one, as a row's inside is laid, and the page's root size, which the hull's
 * height is set in.
 */
function roomIn(outline: HTMLElement): Room {
  const name = outline.querySelector(":scope > .node > .line > .name");
  const box = outline.getBoundingClientRect();
  const wide = name === null ? box.width : box.right - name.getBoundingClientRect().left;
  return { wide, rem: Number.parseFloat(getComputedStyle(document.documentElement).fontSize) };
}

/**
 * Takes away each name the hull of `outline` would cut. hold.ts names a crate where it
 * reckons the name fits, by its letters, and the faces as drawn have the last word: a
 * crate is named only where its name fits whole, and its row names it otherwise.
 */
function fitNames(outline: HTMLElement): void {
  for (const name of outline.querySelectorAll<HTMLElement>(".hull b")) {
    if (name.scrollWidth > name.clientWidth) {
      name.remove();
    }
  }
}

/** The row whose own line `target` is on or in, and nothing for what the row holds. */
function rowAt(target: EventTarget | null): HTMLElement | undefined {
  const line = target instanceof Element ? target.closest(".line") : null;
  const row = line?.parentElement;
  return row instanceof HTMLElement && row.dataset["id"] !== undefined ? row : undefined;
}

/** The drawing on a row's line, the part of it that steps back as another opens. */
function sapOf(row: HTMLElement): Element | null {
  return row.querySelector(":scope > .line > .sap");
}

export { element, fitNames, roomIn, rowAt, sapOf, write };

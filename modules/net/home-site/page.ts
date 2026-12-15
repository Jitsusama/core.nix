// The page's own parts, each acted on with only what it is given: an
// element the markup holds found, the outline written only where a drawing
// differs, its ages told again in place, and a press and the pointer on a
// row. Where the reader is and what is open are the kit's walk's; what the
// page watches and what its keys do are site.ts's.

import { ageless, ageSaid, momentsOf } from "./words.ts";

const MILLISECONDS = 1000;

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the home page draws into`);
  }
  return found;
}

// What the outline was last written with, less its ages' moments and what they said, so a
// drawing that differs only by the minute it was made in, or by when net last read what it
// draws, is never written over the one that stands.
let written: string | undefined;

/** Each age the outline holds, as words.ts's `age` draws one. */
const AGED = ".age[data-at]";

/**
 * Tells every age the outline holds again, in place and only where its words change, each
 * first given the moment `moments` holds for it, by its place, where a drawing moved it.
 */
function agesAgain(tree: HTMLElement, moments: readonly string[] = []): void {
  const now = Date.now() / MILLISECONDS;
  for (const [at, each] of [...tree.querySelectorAll<HTMLElement>(AGED)].entries()) {
    const moment = moments[at];
    if (moment !== undefined && each.dataset["at"] !== moment) {
      each.dataset["at"] = moment;
    }
    const form = each.dataset["for"] === undefined ? "ago" : "for";
    const said = ageSaid(Number(each.dataset["at"]), now, form);
    if (each.textContent !== said) {
      each.textContent = said;
    }
  }
}

/**
 * Writes `html` as the outline, only where it differs from what stands there by more than
 * its ages, so a round of net that only read the same things again, and a minute passing,
 * leave the page as it stood: a selection and focus outlast them. A way out that held focus
 * holds it again once drawn, found by the key it wears; where it is drawn no more the
 * outline takes focus, so the keys stay with it.
 */
function write(tree: HTMLElement, html: string): void {
  const bare = ageless(html);
  const moments = momentsOf(html);
  if (bare === written && moments.length === tree.querySelectorAll(AGED).length) {
    agesAgain(tree, moments);
    return;
  }
  written = bare;
  const held = document.activeElement;
  const way =
    held instanceof HTMLAnchorElement && tree.contains(held) ? held.dataset["way"] : undefined;
  tree.innerHTML = html;
  if (way !== undefined) {
    const again = [...tree.querySelectorAll<HTMLElement>("a[data-way]")].find(
      (each) => each.dataset["way"] === way,
    );
    (again ?? tree).focus({ preventScroll: true });
  }
}

/** The row whose own line `target` is on or in, by its name, and none for what a row holds. */
function rowAt(target: EventTarget | null): string | undefined {
  const line = target instanceof Element ? target.closest(".line, .kid") : null;
  return line?.parentElement?.dataset["id"];
}

/** Hears a press on a row's own line in `tree`, and hands `press` the row's name. */
function pressed(tree: HTMLElement, press: (id: string) => void): void {
  tree.addEventListener("click", (event) => {
    const id = rowAt(event.target);
    if (id === undefined || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) {
      return;
    }
    event.preventDefault();
    // The line pressed is drawn again, so the outline takes focus and the keys stay with it.
    tree.focus({ preventScroll: true });
    press(id);
  });
}

/**
 * Hears the pointer go onto a row of `tree`, and hands `onto` the row's name. A page
 * scrolling under a still pointer tells of a move too, and that gives no row the cursor:
 * only a pointer that went somewhere does, as a key would.
 */
function pointed(tree: HTMLElement, onto: (id: string) => void): void {
  let pointer: string | undefined;
  document.addEventListener("pointermove", (event) => {
    const at = `${event.clientX},${event.clientY}`;
    const moved = pointer !== undefined && at !== pointer;
    pointer = at;
    const id = tree.contains(event.target as Node | null) ? rowAt(event.target) : undefined;
    if (moved && id !== undefined) {
      onto(id);
    }
  });
}

export { agesAgain, element, pointed, pressed, write };

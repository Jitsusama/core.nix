// The page's own parts, each acted on with only what it is given: an
// element the markup holds found, the outline written only where a drawing
// differs and its ages told again in place. Where the reader is and what
// is open are the kit's walk's, and a press, the pointer on a row and the
// reader's own act the kit's pressed.ts's; what the page watches and what
// its keys do are site.ts's.

import { ageless, ageSaid, momentsOf } from "./words.ts";

const MILLISECONDS = 1000;

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the network page draws into`);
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
 * its ages, so a record that changes nothing drawn, a round of net that only read the same
 * things again, and a minute passing, leave the page as it stood: a selection, a press in
 * flight and focus all outlast them. Where only the ages differ, each is given its moment in
 * place and told again: by its place among them, so only where the drawing holds as many
 * moments as the outline holds ages, and it is written whole where it doesn't. What held
 * focus inside holds it again once drawn, a way out found by the key it wears and a row's
 * own line by its address; where it is drawn no more the outline takes focus, so the keys
 * stay with it.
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
  const inside = held instanceof HTMLAnchorElement && tree.contains(held) ? held : undefined;
  const [named, by] =
    inside?.dataset["way"] === undefined
      ? (["href", inside?.getAttribute("href")] as const)
      : (["data-way", inside.dataset["way"]] as const);
  tree.innerHTML = html;
  if (inside !== undefined) {
    const again = [...tree.querySelectorAll<HTMLElement>(`a[${named}]`)].find(
      (each) => each.getAttribute(named) === by,
    );
    (again ?? tree).focus({ preventScroll: true });
  }
}

export { agesAgain, element, write };

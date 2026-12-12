// The page's own parts, each acted on with only what it is given: an
// element the markup holds found, the outline written only where a drawing
// differs, its ages told again in place, and the list of keys made one
// stop for Tab. Where the reader is and what is open are the kit's walk's;
// what the page watches and what its keys do are site.ts's.

import { ageless, ageSaid } from "./words.ts";

const MILLISECONDS = 1000;

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the network page draws into`);
  }
  return found;
}

// What the outline was last written with, less what its ages said, so a drawing that differs
// only by the minute it was made in is never written over the one that stands.
let written: string | undefined;

/** Tells every age the outline holds again, in place and only where its words change. */
function agesAgain(tree: HTMLElement): void {
  const now = Date.now() / MILLISECONDS;
  for (const each of tree.querySelectorAll<HTMLElement>(".age[data-at]")) {
    const form = each.dataset["for"] === undefined ? "ago" : "for";
    const said = ageSaid(Number(each.dataset["at"]), now, form);
    if (each.textContent !== said) {
      each.textContent = said;
    }
  }
}

/**
 * Writes `html` as the outline, only where it differs from what stands there by more than
 * what its ages say, so a record that changes nothing drawn, and a minute passing, leave the
 * page as it stood: a selection, a press in flight and focus all outlast them. What held
 * focus inside holds it again once drawn, a way out found by the key it wears and a row's own
 * line by its address; where it is drawn no more the outline takes focus, so the keys stay
 * with it.
 */
function write(tree: HTMLElement, html: string): void {
  const bare = ageless(html);
  if (bare === written) {
    agesAgain(tree);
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

/**
 * Makes the keys the list of keys offers to a tap one stop for Tab: the arrows, Home and End
 * move among them and Tab comes back to the one last left, so the list is passed in a press.
 */
function oneStop(help: HTMLDialogElement): void {
  const taps = [...help.querySelectorAll<HTMLElement>("dt [role=button]")];
  const keep = (stop: HTMLElement | undefined): void => {
    for (const tap of taps) {
      tap.tabIndex = tap === stop ? 0 : -1;
    }
  };
  keep(taps[0]);
  help.addEventListener("focusin", (event) => {
    const on = taps.find((tap) => tap === event.target);
    if (on !== undefined) {
      keep(on);
    }
  });
  help.addEventListener("keydown", (event) => {
    const at = taps.findIndex((tap) => tap === event.target);
    const last = taps.length - 1;
    // Past either end an arrow comes round to the other.
    const steps: { readonly [key: string]: number } = {
      ArrowDown: at === last ? 0 : at + 1,
      ArrowRight: at === last ? 0 : at + 1,
      ArrowUp: at === 0 ? last : at - 1,
      ArrowLeft: at === 0 ? last : at - 1,
      Home: 0,
      End: last,
    };
    const to = Object.hasOwn(steps, event.key) ? steps[event.key] : undefined;
    // A chord is the browser's or the reader's, as Alt with an arrow goes back a page.
    const chord = event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
    if (at !== -1 && to !== undefined && !chord) {
      event.preventDefault();
      taps[to]?.focus();
    }
  });
}

export { agesAgain, element, oneStop, write };

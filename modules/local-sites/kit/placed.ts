// A document placed before the kit drew every page's list of keys wrote
// its own, a dialog by hand with its sheet beside it, and is never built
// again. As it loads, its rows are given to a card of the kit's that takes
// the dialog's place and its name (keylist.ts draws the rest), and the
// control that opened the dialog shows the card, so what was placed long
// ago shows the list every page does. Only document.ts asks for it: a page
// built with the kit writes the card itself.

import { make } from "./keylist.ts";

/**
 * The keys an older list spends a row on and the card doesn't say: the
 * list's own, which the head's control shows, and Escape, which every
 * list like it answers.
 */
const UNSAID: ReadonlySet<string> = new Set(["?", "F1", "Esc", "Escape"]);

/** What each key in `row` says. */
function keysOf(row: Element): string[] {
  return [...row.querySelectorAll("dt kbd")].map((key) => key.textContent.trim());
}

/** Whether `row` only names keys the card doesn't say. */
function unsaid(row: Element): boolean {
  const keys = keysOf(row);
  return keys.length > 0 && keys.every((key) => UNSAID.has(key));
}

/**
 * Writes a key pressed twice as the card does: one key saying it twice,
 * `gg`, where an older list wrote the key twice over, which reads as two
 * keys that do one thing as `j` and `k` do two.
 */
function writeTwice(row: Element): void {
  const [first, second, ...more] = [...row.querySelectorAll("dt kbd")];
  if (first && second && more.length === 0 && first.textContent === second.textContent) {
    first.textContent += second.textContent;
    first.parentElement?.replaceChildren(first);
  }
}

/**
 * An older list's keys as the card groups them: each of its lists of rows
 * under the label written before it, where it has one.
 */
function groupsOf(old: Element): HTMLElement {
  const groups = make("div", { class: "groups" });
  for (const rows of old.querySelectorAll(":scope > dl")) {
    const before = rows.previousElementSibling;
    const label = before?.matches("h3") ? [before] : [];
    for (const row of [...rows.children]) {
      if (unsaid(row)) {
        row.remove();
      } else {
        writeTwice(row);
      }
    }
    groups.append(make("section", {}, ...label, rows));
  }
  return groups;
}

/** Has each control that opened the dialog `card` stands for show the popover it is. */
function shownBy(card: HTMLElement): void {
  for (const control of document.querySelectorAll(`[commandfor="${CSS.escape(card.id)}"]`)) {
    control.removeAttribute("commandfor");
    control.removeAttribute("command");
    control.removeAttribute("aria-haspopup");
    control.setAttribute("popovertarget", card.id);
  }
}

/**
 * Gives the kit's card for `list`, the page's list of keys: itself where
 * the page wrote the card, and otherwise a card holding the dialog's rows,
 * standing where the dialog stood and answering to its name.
 */
function carded(list: HTMLElement): HTMLElement {
  if (list.classList.contains("keylist")) {
    return list;
  }
  const card = make("div", { class: "keylist", id: list.id }, groupsOf(list));
  list.replaceWith(card);
  shownBy(card);
  return card;
}

export { carded };

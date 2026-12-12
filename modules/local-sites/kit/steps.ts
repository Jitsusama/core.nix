// What a page that steps through a list of things shares with the others:
// a step held to the list's ends, g twice to go to the top as in less and
// vim, the keys its list of keys names made pressable, and where its keys
// answer. A document steps through its parts and the home through its sites.

import { HELP_KEYS } from "./keys.ts";

/** How soon a second g must follow the first to go to the top, as in less and vim. */
const TWICE_MS = 600;

/**
 * The place `by` on from `at`, held to the `count` places there are. An endless `by` lands on
 * an end, as an outline's G and g ask: a place and infinity make infinity, which is held to
 * the last place or the first as any step past them is.
 */
function stepped(at: number, by: number, count: number): number {
  return Math.max(0, Math.min(count - 1, at + by));
}

/** Whether a press at `now` follows one at `before` closely enough to count as twice. */
function twice(before: number, now: number): boolean {
  return now - before < TWICE_MS;
}

/**
 * A key's press that does `act` on its second press in a row, as g twice
 * goes to the top. A third press starts over, so ggg goes once, not twice.
 * `clock` says the time in milliseconds, the page's own unless a test's.
 */
function onTwice(act: () => void, clock: () => number = Date.now): () => void {
  let last = Number.NEGATIVE_INFINITY;
  return () => {
    const now = clock();
    if (twice(last, now)) {
      act();
      last = Number.NEGATIVE_INFINITY;
    } else {
      last = now;
    }
  };
}

/**
 * Whether a stepping page's keys answer at `target`: anywhere but a select
 * or a summary, whose own keys come first. A link or a button takes no
 * letters, and such a page is mostly links, its cursor one of them.
 */
function answersAt(target: Element): boolean {
  return target.closest("select, summary") === null;
}

/**
 * Makes each key the `kbd` elements matching `selector` name pressable, as
 * a button doing what typing it does, for a reader who taps or clicks, then
 * doing `afterwards`, such as giving the keys back to the list they step.
 * Return or Space on one does its act alone: the press goes no further,
 * where the page's own Return would open what its cursor is on.
 *
 * The keys are the ones a page's list of keys names, the dialog the head's
 * "?" opens, since no keycap stands in a head any more: a phone opens the
 * list and taps the key there. Each but the keys that only open that list
 * is marked data-tap, which head.css reads to make it a whole target for a
 * finger; a key marked so in the markup that does nothing when tapped
 * loses the mark here, so no finger is offered a dead target.
 */
function pressable(
  selector: string,
  taps: Readonly<Record<string, () => void>>,
  afterwards: () => void = () => undefined,
): void {
  for (const kbd of document.querySelectorAll<HTMLElement>(selector)) {
    const tap = Object.hasOwn(taps, kbd.textContent) ? taps[kbd.textContent] : undefined;
    if (!tap || HELP_KEYS.has(kbd.textContent)) {
      Reflect.deleteProperty(kbd.dataset, "tap");
    }
    if (tap) {
      const act = (): void => {
        tap();
        afterwards();
      };
      kbd.setAttribute("role", "button");
      if (!HELP_KEYS.has(kbd.textContent)) {
        kbd.dataset["tap"] = "";
      }
      kbd.tabIndex = 0;
      kbd.addEventListener("click", act);
      kbd.addEventListener("keydown", (event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          event.stopPropagation();
          act();
        }
      });
    }
  }
}

/**
 * What tapping each key in `help`, the page's list of keys, does: `taps`,
 * each after the list is closed. An open list is modal, so the page under
 * it takes no focus and a step made there would go unseen; closing first
 * lets the key's act land where typing it would. A list already closed,
 * as where the key stands outside it, is left as it is.
 */
function closing(
  help: HTMLDialogElement,
  taps: Readonly<Record<string, () => void>>,
): Record<string, () => void> {
  const closed: Record<string, () => void> = {};
  for (const [key, tap] of Object.entries(taps)) {
    closed[key] = (): void => {
      if (help.open) {
        help.close();
      }
      tap();
    };
  }
  return closed;
}

export { answersAt, closing, onTwice, pressable, stepped, twice };

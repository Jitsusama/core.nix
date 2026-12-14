// The list of a page's keys, as the kit draws it for every page: a card
// low in the window that the browser shows as a popover, so the page
// behind it is left as it was, holding the page's keys in groups and,
// as its last line, the switch between the looks. A page writes only its
// keys, `<div class="keylist" id="keys" popover><div class="groups">`
// and a section to a group; the look is built here, by the script that
// makes it act, so a page whose script never ran offers no switch that
// does nothing. A document placed before the card was drawn wrote its
// list as a dialog by hand, and is given the card in that dialog's
// place as it loads, so nothing placed is built again. keylist.css draws
// the card.

import { themeSwitch } from "./theme.ts";

/** What a list answers to once it is drawn, which `drawn` then leaves alone. */
const DRAWN = ".keylist[popover]:has(> .look)";

/**
 * What the card is headed, for a reader of the screen to find it by: a
 * heading that is heard and never drawn (keylist.css), which the groups'
 * labels stand under.
 */
const NAME = "Keys";

/** What is said, once, as a key shows the list: focus stays put, so nothing else tells. */
const SHOWN = "Keys listed. Tab reaches the look.";

/** The looks, in the order the switch says them, each with its word. */
const LOOKS = [
  ["light", "Light"],
  ["system", "System"],
  ["dark", "Dark"],
] as const;

/** An element `tag` with `attributes`, holding `children`. */
function make(
  tag: string,
  attributes: Readonly<Record<string, string>> = {},
  ...children: readonly (Node | string)[]
): HTMLElement {
  const made = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    made.setAttribute(name, value);
  }
  made.append(...children);
  return made;
}

/** The look's line: its name, then three words over real radios, whose keys are the browser's. */
function look(): HTMLElement {
  const words = LOOKS.map(([value, word]) =>
    make("label", {}, make("input", { type: "radio", name: "theme", value }), word),
  );
  const group = { class: "switch", role: "radiogroup", "aria-label": "Theme" };
  return make("div", { class: "look" }, make("h3", {}, "Look"), make("div", group, ...words));
}

/**
 * How wide the window leaves `card`'s groups: itself, less the card's
 * frame and the room keylist.css keeps either side of it, an em of the
 * card's own type.
 */
function room(card: HTMLElement, groups: HTMLElement): number {
  const em = Number.parseFloat(getComputedStyle(card).fontSize);
  const frame = card.offsetWidth - groups.clientWidth;
  return document.documentElement.clientWidth - 2 * em - frame;
}

/** How wide `groups` stand side by side: each as wide as its words, and the gaps between. */
function abreast(groups: HTMLElement): number {
  const gap = Number.parseFloat(getComputedStyle(groups).columnGap) || 0;
  const wide = [...groups.children].map((group) => group.getBoundingClientRect().width);
  return wide.reduce((sum, width) => sum + width, 0) + gap * Math.max(0, wide.length - 1);
}

/**
 * Keeps `card`'s groups side by side while every meaning there keeps one
 * line, and stacked under one another, the card as wide as its widest
 * row, once they wouldn't (keylist.css draws both). It is settled as the
 * card is laid out and before it is painted, which is when a browser
 * tells of a box's size, so the card never stands one way and then the
 * other; and again as the window changes with the card up.
 */
function fitted(card: HTMLElement): void {
  const groups = card.querySelector<HTMLElement>(":scope > .groups");
  if (!groups || typeof ResizeObserver === "undefined") {
    return;
  }
  // What the groups need side by side, which only they standing so can say.
  let needed = 0;
  const fit = (): void => {
    if (!card.matches(":popover-open")) {
      return;
    }
    if (!card.classList.contains("stacked")) {
      needed = abreast(groups);
    }
    card.classList.toggle("stacked", needed > room(card, groups));
  };
  new ResizeObserver(fit).observe(card);
  addEventListener("resize", fit);
}

/**
 * Says, to a reader of the screen, that a key showed `card`: focus stays
 * where it was, so nothing else would. A press of the head's control says
 * so itself, as a button that shows something does, and the list going
 * away is said by neither: what the reader was on is still under them.
 */
function told(card: HTMLElement): void {
  let line: HTMLElement | undefined;
  card.addEventListener("toggle", (event) => {
    line?.remove();
    line = undefined;
    const byControl = "source" in event && event.source instanceof Element;
    if (!card.matches(":popover-open") || byControl) {
      return;
    }
    // The line stands only while the list a key showed is up, so a page at
    // rest has the one line that speaks which it wrote itself, and is
    // given its words a frame after it stands, which is when a reader of
    // the screen hears a line that speaks.
    const said = make("p", { class: "keylist-said", role: "status" });
    line = said;
    card.after(said);
    requestAnimationFrame(() => {
      said.textContent = SHOWN;
    });
  });
}

/**
 * Draws what `card`, the page's list of keys as its markup wrote it, still
 * lacks: its name, the look as its last line, kept as the theme's switch
 * keeps it, and what tells a reader of the screen it is shown. A card
 * already drawn is left as it is. It is given back, for whoever listens.
 */
function drawn(card: HTMLElement): HTMLElement {
  if (card.matches(DRAWN)) {
    return card;
  }
  card.setAttribute("popover", "auto");
  card.setAttribute("role", "region");
  const name = make("h2", { id: `${card.id}-name` }, NAME);
  card.prepend(name);
  card.setAttribute("aria-labelledby", name.id);
  card.append(look());
  told(card);
  fitted(card);
  themeSwitch();
  return card;
}

export { drawn, make };

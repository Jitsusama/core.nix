// The list of a page's keys, as the kit draws it for every page: a card
// low in the window that the browser shows as a popover, so the page
// behind it is left as it was, holding the page's keys in groups and,
// as its last line, the switch between the looks. A page writes only its
// keys, `<div class="keylist" id="keys" popover><div class="groups">`
// and a section to a group; the look is built here, by the script that
// makes it act, so a page whose script never ran offers no switch that
// does nothing, and the groups are stood here in as many columns as
// fit. A document placed before the card was drawn wrote its list as a
// dialog by hand, and is given the card in that dialog's place as it
// loads, so nothing placed is built again. keylist.css draws the card.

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

/** How wide and how tall a group stands where nothing holds it narrower than its words. */
interface Size {
  readonly wide: number;
  readonly tall: number;
}

/** The room the card keeps between two columns, `across`, and two groups in one, `down`. */
interface Gaps {
  readonly across: number;
  readonly down: number;
}

/**
 * Every way to part `count` things, kept in their order, among `into`
 * columns that each hold one at least: each way says how many things
 * each column holds.
 */
function parted(count: number, into: number): readonly (readonly number[])[] {
  if (into === 1) {
    return [[count]];
  }
  const ways: number[][] = [];
  for (let first = 1; first <= count - into + 1; first += 1) {
    for (const rest of parted(count - first, into - 1)) {
      ways.push([first, ...rest]);
    }
  }
  return ways;
}

/** How wide and tall `groups` stand in the columns `held` counts out, with `gaps` between. */
function standing(groups: readonly Size[], held: readonly number[], gaps: Gaps): Size {
  let [wide, tall, next] = [gaps.across * (held.length - 1), 0, 0];
  for (const count of held) {
    const column = groups.slice(next, next + count);
    wide += Math.max(...column.map((group) => group.wide));
    const under = column.reduce((sum, group) => sum + group.tall, gaps.down * (count - 1));
    tall = Math.max(tall, under);
    next += count;
  }
  return { wide, tall };
}

/**
 * How much shorter, in px, a way to stand the groups must be than one the
 * page's order gives first, to be taken over it. Under this the two are
 * as short: a group's height is measured to a fraction of a pixel, and so
 * small a part of one must not choose how the groups stand.
 */
const HAIR = 1;

/**
 * How many of `groups` each column holds, in a card with `space` for
 * them: the most columns that fit it, the groups going down them in the
 * order the page wrote them, and of the ways to fill that many, the
 * shortest, or the first of two as short (`HAIR`). One column holding
 * them all says no two stand side by side; an empty list, that there are no
 * groups or that one is wider than that space by itself.
 */
function columns(groups: readonly Size[], space: number, gaps: Gaps): readonly number[] {
  for (let into = groups.length; into > 0; into -= 1) {
    let best: { held: readonly number[]; tall: number } | undefined;
    for (const held of parted(groups.length, into)) {
      const { wide, tall } = standing(groups, held, gaps);
      if (wide <= space && (!best || tall < best.tall - HAIR)) {
        best = { held, tall };
      }
    }
    if (best) {
      return best.held;
    }
  }
  return [];
}

/**
 * How wide `card`'s groups may stand: the card at the widest its sheet
 * lets it be, less its frame. The card is asked to fill what it stands
 * in and measured, since only the browser knows that width: the window
 * less the room the web kit's root keeps for a scrollbar, drawn or not,
 * which no measure of the window's tells of.
 */
function room(card: HTMLElement, groups: HTMLElement): number {
  const frame = card.offsetWidth - groups.clientWidth;
  card.style.inlineSize = "100%";
  const widest = card.offsetWidth;
  card.style.inlineSize = "";
  return widest - frame;
}

/**
 * Stands `card`'s groups, the `each` its `groups` hold, in columns that
 * hold `held` of them apiece (keylist.css draws each way). A column to
 * every group is how the page wrote them, and nothing is said; one
 * column, or none that fits, is said on the card as `stacked`. Between
 * the two the card is `columned` and each group is told its column. A
 * group with a column to itself runs the whole of it, and the last row
 * takes what room is over, so that groups under one another stand as
 * close beside a longer group as beside a shorter.
 */
function stand(
  card: HTMLElement,
  groups: HTMLElement,
  each: readonly HTMLElement[],
  held: readonly number[],
): void {
  const some = held.length > 1 && held.length < each.length;
  const rows = Math.max(0, ...held);
  card.classList.toggle("stacked", held.length < 2 && held.length < each.length);
  card.classList.toggle("columned", some);
  groups.style.gridTemplateRows = some ? `repeat(${rows - 1}, auto) 1fr` : "";
  const places = held.flatMap((count, column) =>
    Array.from({ length: count }, () => ({ column, alone: count === 1 })),
  );
  each.forEach((group, at) => {
    const place = some ? places[at] : undefined;
    group.style.gridColumn = place ? `${place.column + 1}` : "";
    group.style.gridRow = place?.alone ? `1 / span ${rows}` : "";
  });
}

/**
 * Keeps `card`'s groups in as many columns as hold every meaning on one
 * line: side by side where they all fit, under one another in one
 * column where no two do, and between the two the longest runs beside
 * the rest (`columns` reckons which, keylist.css draws each). The
 * groups are stood side by side to be measured, as wide and as tall as
 * their words, and then as they fit, all as the card is laid out and
 * before it is painted, which is when a browser tells of a box's size,
 * so the card never shows one way and then another; and again as the
 * window changes with the card up.
 */
function fitted(card: HTMLElement): void {
  const groups = card.querySelector<HTMLElement>(":scope > .groups");
  if (!groups || typeof ResizeObserver === "undefined") {
    return;
  }
  const fit = (): void => {
    if (!card.matches(":popover-open")) {
      return;
    }
    const each = [...groups.children].filter((group) => group instanceof HTMLElement);
    stand(
      card,
      groups,
      each,
      each.map(() => 1),
    );
    const { columnGap, rowGap } = getComputedStyle(groups);
    const gaps = {
      across: Number.parseFloat(columnGap) || 0,
      down: Number.parseFloat(rowGap) || 0,
    };
    // A width is counted up to a whole pixel, as the browser lays a box
    // out: a fraction under would be a column a hair too wide for the card.
    const sizes = each.map((group) => {
      const { width, height } = group.getBoundingClientRect();
      return { wide: Math.ceil(width), tall: height };
    });
    stand(card, groups, each, columns(sizes, room(card, groups), gaps));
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
 * Whether the browser can show `card`, a popover. One from before popovers
 * (Firefox under 125, Safari under 17) gives it no way to be shown, and
 * throws at a selector that asks whether it is up.
 */
function known(card: HTMLElement): boolean {
  return "togglePopover" in card;
}

/**
 * Draws what `card`, the page's list of keys as its markup wrote it, still
 * lacks: its name, the look as its last line, kept as the theme's switch
 * keeps it, and what tells a reader of the screen it is shown. A card
 * already drawn is left as it is. So is one its browser can't show, which
 * keylist.css keeps away there, though a switch the page wrote outside it
 * is still kept. It is given back, for whoever listens.
 */
function drawn(card: HTMLElement): HTMLElement {
  if (!known(card)) {
    themeSwitch();
    return card;
  }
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

export { columns, drawn, known, make };

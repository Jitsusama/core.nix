// The page's own parts, acted on with only what each is given: finding an
// element the markup holds, writing into one, marking where the cursor is,
// letting what opens arrive, and copying a folder. What the cursor is, and
// what is open, stays with site.ts.

import { closing, pressable } from "../../local-sites/kit/steps.ts";
import { UNDRAWN, waitBeforeDrawing } from "./pace.ts";
import { ago } from "./words.ts";

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which Code draws into`);
  }
  return found;
}

const written = new WeakMap<Element, string>();

// What names a thing the page draws again, in the order that names it most surely.
const NAMING = ["data-way", "data-path", "data-key", "href", "id"] as const;

/** The attribute naming `thing` and its value, by which it's found once drawn again. */
function namingOf(thing: Element): [string, string] | undefined {
  for (const name of NAMING) {
    const value = thing.getAttribute(name);
    if (value !== null) {
      return [name, value];
    }
  }
  return undefined;
}

/**
 * Writes `html` into `into` only when it differs from what was last written there, so a record
 * that changes nothing on this part of the page leaves focus where it stood. When it does, and
 * focus was on something inside, focus goes to the same thing drawn again, so a redraw never
 * drops the reader back to the top of the page.
 */
function write(into: Element, html: string): void {
  if (written.get(into) === html) {
    return;
  }
  written.set(into, html);
  const focused = document.activeElement;
  const naming =
    focused !== null && focused !== into && into.contains(focused) ? namingOf(focused) : undefined;
  // Two drawn things may share a name, as one cell's home links each folder it's at, so focus
  // comes back to the same one of them, by its place among them.
  const named = (): HTMLElement[] =>
    naming === undefined
      ? []
      : [...into.querySelectorAll<HTMLElement>(`[${naming[0]}]`)].filter(
          (each) => each.getAttribute(naming[0]) === naming[1],
        );
  const at = named().findIndex((each) => each === focused);
  into.innerHTML = html;
  if (naming !== undefined) {
    const again = named();
    (again[at] ?? again[0])?.focus({ preventScroll: true });
  }
}

/**
 * Makes `keys` one stop for Tab: the arrows, Home and End move between them, and Tab comes back
 * to the one last left, so a row of buttons is passed in one press rather than six.
 */
function roving(keys: readonly HTMLElement[]): void {
  const choose = (chosen: HTMLElement): void => {
    for (const each of keys) {
      each.tabIndex = each === chosen ? 0 : -1;
    }
  };
  keys.forEach((key, at) => {
    key.addEventListener("focus", () => choose(key));
    key.addEventListener("keydown", (event) => {
      const moves: Readonly<Record<string, number>> = {
        ArrowRight: at + 1,
        ArrowDown: at + 1,
        ArrowLeft: at - 1,
        ArrowUp: at - 1,
        Home: 0,
        End: keys.length - 1,
      };
      const to = moves[event.key];
      const next = to === undefined ? undefined : keys[(to + keys.length) % keys.length];
      if (
        next !== undefined &&
        (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      ) {
        // A chord is the browser's or the reader's, as Alt with an arrow goes back a page, and
        // never the page's, whose arrows would step the grove from a key.
        event.stopPropagation();
      } else if (next !== undefined) {
        // The page's own arrows step the list; on a key they step the keys alone.
        event.preventDefault();
        event.stopPropagation();
        next.focus();
      }
    });
  });
  const [first] = keys;
  if (first !== undefined) {
    choose(first);
  }
}

/**
 * Makes the keys `help`, the list of keys, names press as `taps` name them, the list closing
 * first, with one stop for Tab among them.
 */
function pressListed(
  help: HTMLDialogElement,
  taps: Readonly<Record<string, () => void>>,
  afterwards: () => void,
): void {
  pressable("#keys dt kbd", closing(help, taps), afterwards);
  roving([...help.querySelectorAll<HTMLElement>("dt [role=button]")]);
}

/** Every row the outline draws, in the order the keys step through them. */
function rowsOf(outline: HTMLElement): HTMLElement[] {
  return [...outline.querySelectorAll<HTMLElement>("[role=treeitem]")];
}

/** The row named `id` in `outline`, when it's drawn. */
function rowOf(outline: HTMLElement, id: string | null): HTMLElement | undefined {
  return id === null ? undefined : rowsOf(outline).find((each) => each.dataset["id"] === id);
}

/** The rows holding `row`, the outermost first, by the ids they're named by. */
function holdersOf(row: HTMLElement): string[] {
  const held: string[] = [];
  for (
    let at = row.parentElement?.closest<HTMLElement>("[role=treeitem]");
    at !== null && at !== undefined;
    at = at.parentElement?.closest<HTMLElement>("[role=treeitem]")
  ) {
    held.unshift(at.dataset["id"] ?? "");
  }
  return held;
}

/**
 * Marks the row named `cursor` in `outline` as the one the reader is on, its name in the
 * page's colour and the sprig in its margin, and tells a screen reader so; `arriving` lets the
 * sprig come in, as it does when a key or the pointer moved it, and `scroll` brings the row
 * into the window, only as far as it must. The cursor is never in the markup the outline is
 * written from, so moving it draws nothing.
 */
function markRows(
  outline: HTMLElement,
  cursor: string | null,
  { arriving, scroll }: { readonly arriving: boolean; readonly scroll: boolean },
): void {
  rowsOf(outline).forEach((each, at) => {
    const on = each.dataset["id"] === cursor;
    const was = each.classList.contains("here");
    each.id = `row-${at}`;
    each.setAttribute("aria-selected", String(on));
    each.classList.toggle("here", on);
    // A row already under the cursor keeps its sprig still, however it came.
    each.classList.toggle("still", on && (was ? each.classList.contains("still") : !arriving));
    if (on) {
      outline.setAttribute("aria-activedescendant", each.id);
      if (scroll) {
        each.firstElementChild?.scrollIntoView({ block: "nearest", inline: "nearest" });
      }
    }
  });
  if (rowOf(outline, cursor) === undefined) {
    outline.removeAttribute("aria-activedescendant");
  }
}

/** Whether the reader asks for less motion, so nothing travels or fades. */
function still(): boolean {
  return globalThis.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** How long a thing takes to arrive and on what curve, as the kit's theme says. */
function arrival(): KeyframeAnimationOptions {
  const theme = getComputedStyle(document.documentElement);
  const duration = Number.parseFloat(theme.getPropertyValue("--arrive"));
  const easing = theme.getPropertyValue("--ease").trim();
  return { duration: Number.isFinite(duration) ? duration : 0, easing: easing || "ease" };
}

/** How strongly each row of `outline` is drawn, by the id it's named by. */
function strengths(outline: HTMLElement): Map<string, string> {
  const drawn = new Map<string, string>();
  for (const each of rowsOf(outline)) {
    const line = each.firstElementChild;
    if (line !== null) {
      drawn.set(each.dataset["id"] ?? "", getComputedStyle(line).opacity);
    }
  }
  return drawn;
}

/**
 * Lets what an opening or a closing changed arrive, once `outline` is drawn again: the block
 * under the row named `opened` grows from nothing to its own height while its lines come to
 * full strength, and each row drawn stronger or fainter than `before` says goes there over
 * the same time. The page scrolls only where the opened row's first line or its ways out
 * would be outside the window, and only that far. With less motion asked for nothing travels
 * or fades, and a scroll that is needed jumps.
 */
function arrive(outline: HTMLElement, opened: string | null, before: Map<string, string>): void {
  const quiet = still();
  const row = rowOf(outline, opened);
  const block = row?.querySelector<HTMLElement>(":scope > [role=group]") ?? undefined;
  if (row !== undefined && block !== undefined) {
    const line = row.firstElementChild?.getBoundingClientRect();
    const last = (block.querySelector(":scope > .ways") ?? block).getBoundingClientRect();
    const under = Math.max(0, last.bottom - globalThis.innerHeight);
    const over = Math.max(0, line?.top ?? 0);
    if (under > 0) {
      globalThis.scrollBy({ top: Math.min(under, over), behavior: quiet ? "instant" : "smooth" });
    }
  }
  if (quiet) {
    return;
  }
  const timing = arrival();
  if (block !== undefined) {
    const tall = `${block.getBoundingClientRect().height}px`;
    block.animate(
      [
        { blockSize: "0px", opacity: 0, overflow: "clip" },
        { blockSize: tall, opacity: 1, overflow: "clip" },
      ],
      timing,
    );
  }
  for (const each of rowsOf(outline)) {
    const line = each.firstElementChild;
    const was = before.get(each.dataset["id"] ?? "");
    if (line !== null && was !== undefined && was !== getComputedStyle(line).opacity) {
      line.animate([{ opacity: was }, { opacity: getComputedStyle(line).opacity }], timing);
    }
  }
}

/**
 * Folds the block under `row` away, from its own height to nothing, then does `then`, which
 * draws the outline without it; at once where there is no block or less motion is asked for.
 */
function leave(row: HTMLElement | undefined, then: () => void): void {
  const block = row?.querySelector<HTMLElement>(":scope > [role=group]") ?? undefined;
  if (block === undefined || still()) {
    then();
    return;
  }
  const tall = `${block.getBoundingClientRect().height}px`;
  const going = block.animate(
    [
      { blockSize: tall, opacity: 1, overflow: "clip" },
      { blockSize: "0px", opacity: 0, overflow: "clip" },
    ],
    { ...arrival(), fill: "forwards" },
  );
  // A drawing that comes meanwhile takes the block away, which ends it as well.
  let ended = false;
  const end = (): void => {
    if (!ended) {
      ended = true;
      then();
    }
  };
  going.addEventListener("finish", end);
  going.addEventListener("cancel", end);
}

/**
 * Tells every age on the page again against `now`, in place, and only where its words change, so
 * the cursor, focus and a selection stay where they stood. What write last wrote is left as it
 * was: the markup holds each age's moment, so the next write that differs draws it anew.
 */
function agesAgain(now: number): void {
  for (const each of document.querySelectorAll<HTMLElement>(".when[data-at]")) {
    const said = ago(Number(each.dataset["at"]), now, each.dataset["words"] !== undefined);
    if (each.textContent !== said) {
      each.textContent = said;
    }
  }
}

/**
 * Each minute tells the ages again in place, and once the day turns calls `redraw`, since what
 * was written today is yesterday's then: the one time the page is drawn under a reader who did
 * nothing. A tree passing a week unwritten rests at the next move.
 */
function keepTime(redraw: () => void): void {
  let day = new Date().toDateString();
  setInterval(() => {
    const now = Date.now();
    agesAgain(now);
    const today = new Date(now).toDateString();
    if (today !== day) {
      day = today;
      redraw();
    }
  }, 60_000);
}

/**
 * `act`, on the next frame once asked for, then, once `pacing` says so, at most once each `gap`
 * milliseconds while asks keep coming, and never sooner than a few times what it last took, so a
 * burst of records draws a few times rather than every frame, its last record always lands, and
 * a slow draw leaves the reader most of the time. A page out of sight draws nothing until it's
 * back, since frames wait.
 */
function paced(act: () => void, gap: number, pacing: () => boolean): () => void {
  let drawn = UNDRAWN;
  let asked = false;
  // From a draw until the frame after it, while its cost is still being measured: an ask then
  // waits for the measure, so the next draw's rest counts the style and layout too.
  let measuring = false;
  let askedWhileMeasuring = false;
  const ask = (): void => {
    if (measuring) {
      askedWhileMeasuring = true;
      return;
    }
    if (asked) {
      return;
    }
    asked = true;
    const wait = waitBeforeDrawing(drawn, performance.now(), gap, pacing());
    setTimeout(() => {
      requestAnimationFrame(() => {
        asked = false;
        measuring = true;
        const start = performance.now();
        try {
          act();
        } finally {
          // The style, layout and paint the markup asks for follow this frame's callbacks, so
          // the cost runs to the next frame, a draw that throws counted all the same.
          requestAnimationFrame(() => {
            const painted = performance.now();
            drawn = { end: painted, cost: painted - start };
            measuring = false;
            if (askedWhileMeasuring) {
              askedWhileMeasuring = false;
              ask();
            }
          });
        }
      });
    }, wait);
  };
  return ask;
}

// How long the outline's room is held, so a feed that never answers, or a daemon away, leaves
// the page fitting what it holds, the trouble said where it's seen, rather than the last visit.
const ROOM_HELD_MS = 3000;
// What a draw had heard: every repository's kind, and every feed's too.
type Heard = { readonly repos: boolean; readonly everyFeed: boolean };
// Where the outline's room is kept between visits. Under a name of its own since the page
// became one outline, so a visit kept before then, its heights taken of parts the page no
// longer draws, is never put back; those are let go.
const ROOM_KEPT = "code-outline";
const ROOMS_BEFORE = ["code-rooms", "code-room"];

/**
 * Keeps the room the outline took when the page was left, at this width, so the next load
 * holds it from its first paint (index.html puts it back) and nothing shifts as the feeds
 * arrive. It keeps none, kept as null so the next load waits for it, where `forgets` says a
 * reload won't draw the outline as it stands (a name found, a fold opened that the address
 * doesn't open again), nor once the width changes. A visit with no room kept waits unseen
 * (index.html) until the repositories draw, or site.css's cap at most.
 * Returns what's told of each draw, which shows the page once the repositories have drawn and
 * lets the room go once every feed has, so the outline fits what it holds again.
 */
function keepRoom(outline: HTMLElement, forgets: () => boolean): (heard: Heard) => void {
  const show = (): void => document.documentElement.classList.remove("waits");
  const root = document.documentElement.style;
  let held = root.getPropertyValue("--room-outline") !== "";
  const letGo = (): void => {
    root.removeProperty("--room-outline");
    held = false;
  };
  setTimeout(letGo, ROOM_HELD_MS);
  // Room is kept for the width it was measured at, which a resize leaves.
  const width = innerWidth;
  globalThis.addEventListener("resize", () => {
    if (held && innerWidth !== width) {
      letGo();
    }
  });
  globalThis.addEventListener("pagehide", () => {
    // Room still held is the last visit's, not this one's, so it isn't kept again.
    if (held) {
      return;
    }
    const height = forgets() ? null : outline.offsetHeight;
    try {
      localStorage.setItem(ROOM_KEPT, JSON.stringify({ width: innerWidth, height }));
      for (const before of ROOMS_BEFORE) {
        localStorage.removeItem(before);
      }
    } catch {
      // A browser that keeps nothing draws the next load from nothing, shifting as it did.
    }
  });
  return ({ repos, everyFeed }) => {
    if (repos) {
      show();
    }
    if (everyFeed && held) {
      letGo();
    }
  };
}

/** Copies `path` and says so on `note`, or says it whole when it can't be copied. */
function copyFolder(path: string, note: HTMLElement): void {
  navigator.clipboard.writeText(path).then(
    () => {
      note.textContent = `Copied ${path}.`;
    },
    (error: unknown) => {
      note.textContent = `Couldn't copy (${String(error)}); the folder is ${path}.`;
    },
  );
}

export {
  arrive,
  copyFolder,
  element,
  holdersOf,
  keepRoom,
  keepTime,
  leave,
  markRows,
  paced,
  pressListed,
  rowOf,
  rowsOf,
  strengths,
  write,
};

// The page through time: what opens arrives over a moment and what closes
// leaves, the ages are told again each minute, a burst of records is drawn
// at a pace the reader can bear, and the last visit's room is held until
// this one's repositories draw. Nothing here knows what the cursor is or
// what is open, which stay with site.ts.
//
// A paced draw waits its turn. The grove is drawn whole from every record, which costs more
// the more trees there are, and records come faster than that while a reload reads them all and
// while cells write. So the next draw waits for the pacing gap once the feeds have arrived, and
// always for a few times what the last draw took, so the reader keeps most of each second.

import { rowOf, rowsOf } from "./page.ts";
import { ago } from "./words.ts";

/**
 * How many times a draw's own cost, to the frame after it, is left idle before the next, so a
 * draw takes about a fifth of the time while records keep coming.
 */
const IDLE_PER_DRAW = 4;

/**
 * The longest a draw's cost holds the next back, so one slow frame (a collection, a busy machine,
 * a laptop waking) leaves the grove a moment behind rather than a minute, while the page says
 * it's live.
 */
const MOST_IDLE_MS = 2000;

/** The last draw: when it ended and how long it took, in the page's milliseconds. */
interface Drawn {
  readonly end: number;
  readonly cost: number;
}

/** No draw yet, so the first comes at once. */
const UNDRAWN: Drawn = { end: Number.NEGATIVE_INFINITY, cost: 0 };

/**
 * How long to wait from `now` before drawing again after `drawn`: `gap` while `pacing`, and in
 * any case `IDLE_PER_DRAW` times the last draw's cost, up to `MOST_IDLE_MS`, whichever ends later.
 */
function waitBeforeDrawing(drawn: Drawn, now: number, gap: number, pacing: boolean): number {
  const rest = Math.max(pacing ? gap : 0, Math.min(drawn.cost * IDLE_PER_DRAW, MOST_IDLE_MS));
  return Math.max(0, drawn.end + rest - now);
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

export {
  arrive,
  type Drawn,
  IDLE_PER_DRAW,
  keepRoom,
  keepTime,
  leave,
  MOST_IDLE_MS,
  paced,
  strengths,
  UNDRAWN,
  waitBeforeDrawing,
};

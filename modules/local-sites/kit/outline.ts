// What a page drawn as one outline shares with the others of its rows:
// each found by the id it is named by, the one the reader is on marked
// with ink and a sprig, and what one opening or shutting lets arrive, its
// block growing or folding away while the rows off its way step back, and
// a press or the pointer on a row's own line heard and handed its name.
// Nothing here holds where the cursor is or what is open: the walk does
// (walk.ts), which a page makes of its outline and reads these through.
//
// The markup a page draws, which is all the kit reads of it:
// - the outline, one element that keeps the keys while its rows are walked;
// - each row a `[role=treeitem]` named by a `data-id` no other row has,
//   saying `aria-expanded`, "false" where the right arrow may open it; its
//   first element is its own line, the part the window is scrolled to show
//   and the part that steps back, unless the page hands another;
// - in an open row, as the row's own child, a `[role=group]`: its block,
//   which grows and folds away, so a box whose block-size can be moved. It
//   holds the rows the row holds, so a row's holders are the rows it is
//   drawn inside, and may hold as its own child the row's ways out, a
//   `.ways` of links each wearing its key as `data-way`, last in the block
//   or with more of what the row holds after them;
// - `deepest` on the row open deepest, the one whose ways out the keys
//   follow, and `fold` on a row its page opens itself (its `unfold`).
// What the kit sets, which the markup never writes and the sheet draws:
// - on each row the id `row-N`, `aria-selected`, `here` on the cursor's
//   row, and `still` beside `here` where a drawing put the cursor there
//   and no key or pointer: the sheet shows `.here` (focus stays on the
//   outline, so no row has a ring) and lets the cursor's mark arrive only
//   on `.here:not(.still)`;
// - on the outline `aria-activedescendant`, and `has-open` while a row is
//   open: the sheet steps back the rows off the way. A strength it changes
//   by opacity on a row's line, or on the part its page hands instead, is
//   eased by the kit over the theme's `--arrive` on its `--ease`. What it
//   changes otherwise, or elsewhere in the row, changes at once: a page
//   whose sheet fades something inside the line hands that as its part,
//   or its rows step back with no easing.

/** How the cursor's row is marked as an outline is drawn or walked. */
interface Marking {
  /** Whether the sprig comes in, as it does when a key or the pointer moved the cursor. */
  readonly arriving: boolean;
  /** Whether the row is brought into the window, only as far as it must. */
  readonly scroll: boolean;
}

/** The part of a row that is drawn stronger or fainter as rows step back, where it has one. */
type Part = (row: HTMLElement) => Element | null;

/** A row's own line, which steps back unless a page says another part of it does. */
const line: Part = (row) => row.firstElementChild;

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
  { arriving, scroll }: Marking,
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
function strengths(outline: HTMLElement, part: Part = line): Map<string, string> {
  const drawn = new Map<string, string>();
  for (const each of rowsOf(outline)) {
    const faded = part(each);
    if (faded !== null) {
      drawn.set(each.dataset["id"] ?? "", getComputedStyle(faded).opacity);
    }
  }
  return drawn;
}

/**
 * Lets what an opening or a closing changed arrive, once `outline` is drawn again: the block
 * under the row named `opened` grows from nothing to its own height while its lines come to
 * full strength, and each row drawn stronger or fainter than `before` says goes there over
 * the same time. The page scrolls only where the opened row's first line or the end of what
 * it opened to would be outside the window, and only that far: its ways out where they are
 * the last of its block, and the block's own end where the page sets more after them or the
 * row has none, so a row whose ways out come first is not left with the rest of it under
 * the window. With less motion asked for nothing travels or fades, and a scroll that is
 * needed jumps.
 */
function arrive(
  outline: HTMLElement,
  opened: string | null,
  before: Map<string, string>,
  part: Part = line,
): void {
  const quiet = still();
  const row = rowOf(outline, opened);
  const block = row?.querySelector<HTMLElement>(":scope > [role=group]") ?? undefined;
  if (row !== undefined && block !== undefined) {
    const first = row.firstElementChild?.getBoundingClientRect();
    const last = (
      block.querySelector(":scope > .ways:last-child") ?? block
    ).getBoundingClientRect();
    const under = Math.max(0, last.bottom - globalThis.innerHeight);
    const over = Math.max(0, first?.top ?? 0);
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
    const faded = part(each);
    const was = before.get(each.dataset["id"] ?? "");
    if (faded !== null && was !== undefined && was !== getComputedStyle(faded).opacity) {
      faded.animate([{ opacity: was }, { opacity: getComputedStyle(faded).opacity }], timing);
    }
  }
}

/** A block folding away, for whoever draws the outline before it has. */
interface Folding {
  /**
   * Lets the block fold on and does nothing once it has: a drawing that needs no wait came,
   * or the row holding it folds away round it. It may still be undone. Left so, the block
   * stays folded to nothing for as long as its element lives.
   */
  readonly forget: () => void;
  /** Stands the block back whole and does nothing more, forgotten or not: its row is open. */
  readonly undo: () => void;
}

/**
 * Folds the block under `row` away, from its own height to nothing, then does `then`, which
 * draws the outline without it; at once where there is no block or less motion is asked for.
 * Gives the folding while it lasts, and nothing where `then` is already done.
 */
function leave(row: HTMLElement | undefined, then: () => void): Folding | null {
  const block = row?.querySelector<HTMLElement>(":scope > [role=group]") ?? undefined;
  if (block === undefined || still()) {
    then();
    return null;
  }
  const tall = `${block.getBoundingClientRect().height}px`;
  const going = block.animate(
    [
      { blockSize: tall, opacity: 1, overflow: "clip" },
      { blockSize: "0px", opacity: 0, overflow: "clip" },
    ],
    { ...arrival(), fill: "forwards" },
  );
  // Calling the folding off ends it as well as its finishing does, and either comes once.
  let ended = false;
  const end = (): void => {
    if (!ended) {
      ended = true;
      then();
    }
  };
  going.addEventListener("finish", end);
  going.addEventListener("cancel", end);
  return {
    forget: () => {
      ended = true;
    },
    undo: () => {
      ended = true;
      going.cancel();
    },
  };
}

/**
 * The row whose own line `target` is on or in, by its name, and none for what a row holds: a
 * row's line is its first child, drawn as `.line` at the top level and `.kid` below it.
 */
function rowAt(target: EventTarget | null): string | undefined {
  const own = target instanceof Element ? target.closest(".line, .kid") : null;
  return own?.parentElement?.dataset["id"];
}

/** Hears a press on a row's own line in `tree`, and hands `press` the row's name. */
function pressed(tree: HTMLElement, press: (id: string) => void): void {
  tree.addEventListener("click", (event) => {
    const id = rowAt(event.target);
    // A press with a key held is the browser's own, which opens a link's address in a tab.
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
 * Hears the pointer go onto a row of `tree`, and hands `onto` the row's name. Where the
 * pointer last was, anywhere on the page, is kept: a page scrolling under a still pointer
 * tells of a move too, and that gives no row the cursor: only a pointer that went somewhere
 * does, as a key would. The first move told has nowhere to have come from, as one parked over
 * the outline since the page loaded has none, so it only says where the pointer is.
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

export type { Folding, Marking, Part };
export { arrive, holdersOf, leave, markRows, pointed, pressed, rowOf, rowsOf, strengths };

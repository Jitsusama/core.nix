// What a page drawn as one outline shares with the others of its rows:
// each found by the id it is named by, the one the reader is on marked
// with ink and a sprig, and what one opening or shutting lets arrive, its
// block growing or folding away while the rows off its way step back.
// Nothing here holds where the cursor is or what is open: the walk does
// (walk.ts), which a page makes of its outline and reads these through.
//
// An outline is drawn as a tree: each row a treeitem named by its data-id,
// its own line its first element, and what it holds a group under that,
// which may end with the row's ways out (.ways).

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
 * the same time. The page scrolls only where the opened row's first line or its ways out
 * would be outside the window, and only that far. With less motion asked for nothing travels
 * or fades, and a scroll that is needed jumps.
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
    const last = (block.querySelector(":scope > .ways") ?? block).getBoundingClientRect();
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

export type { Marking, Part };
export { arrive, holdersOf, leave, markRows, rowOf, rowsOf, strengths };

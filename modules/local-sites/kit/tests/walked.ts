// A page standing in for one drawn as an outline, which walk.test.ts tries
// the walk on: it draws the rows there are as the walk says they stand,
// each on the way down open with a block under it and the rows it holds in
// that block, and keeps in order what the walk told it to do.

import type { Marking } from "../outline.ts";
import { Walk, type Walking } from "../walk.ts";
import { Drawn, holderOf, Row } from "./outlined.ts";

/** A drawing that moves nothing: no sprig coming in, the window left where it is. */
const AT_REST: Marking = { arriving: false, scroll: false };

/** What a case has its page hand the walk, a thing named as undefined left unsaid. */
type Said = { readonly [Each in keyof Walking]?: Walking[Each] | undefined };

/**
 * A walk of rows named `ids`, one named `a/b` held by the row named `a`, on a page that draws
 * a row only where the row holding it is open, and each row off the way fainter while anything
 * is open; `said` is what else the page hands the walk, and what it leaves unsaid, as a page
 * with no find does `hides`. A case takes a row away by taking its name from `there`, hides one
 * as a find does by naming it in `hidden`, leaves the page with nothing to draw from by
 * unsetting `state.heard`, and draws `again`. `told` keeps, in order, each time the page drew
 * and each time the way was followed.
 */
function walked(ids: readonly string[], said: Said = {}) {
  const drawn = new Drawn();
  const there = [...ids];
  const hidden = new Set<string>();
  const kept = new Map<string, Row>();
  const told: string[] = [];
  const state: { heard: boolean } = { heard: true };
  const row = (id: string): Row => {
    const known = kept.get(id) ?? new Row(id);
    kept.set(id, known);
    return known;
  };
  const draw = (): boolean => {
    const { path } = walk;
    if (!state.heard) {
      return false;
    }
    for (const each of kept.values()) {
      each.remove();
    }
    for (const id of there) {
      const each = row(id);
      const holder = holderOf(id);
      const on = path.includes(id);
      each.setAttribute("aria-expanded", String(on));
      each.classList.toggle("deepest", path.at(-1) === id);
      // A block is the one it was while its row stays open, as it is on a page that writes
      // only what changed, so a way it was asked to move outlasts the drawing.
      const block = on ? (each.block ?? new Drawn()) : null;
      block?.empty();
      each.block = block;
      each.line.opacity = path.length > 0 && !on ? "0.45" : "1";
      each.drawing.opacity = path.length > 0 && !on ? "0.3" : "0.6";
      if (!hidden.has(id)) {
        (holder === undefined ? drawn : row(holder).block)?.append(each);
      }
    }
    told.push(`draws ${path.join(" ")}`);
    return true;
  };
  const all = {
    draw,
    hides: () => hidden.size > 0,
    follows: () => {
      told.push(`follows ${walk.path.join(" ")}`);
    },
    ...said,
  };
  // What a case names as undefined is handed under no name at all, as a page leaves it.
  const handed = Object.fromEntries(Object.entries(all).filter(([, each]) => each !== undefined));
  const walk: Walk = new Walk(drawn as unknown as HTMLElement, handed as unknown as Walking);
  /** Draws the page again as it stands, the cursor marked as `marking` says. */
  const again = (marking: Marking = AT_REST): void => walk.redraw(marking);
  /** Which rows are drawn open, by the ids they're named by, in the order a reader meets them. */
  const open = (): string[] =>
    drawn
      .querySelectorAll("[role=treeitem]")
      .filter((each) => each.said.get("aria-expanded") === "true")
      .map((each) => each.dataset["id"] ?? "");
  again();
  told.length = 0;
  const page = { there, hidden, state, row, again, open, said: drawn.said, marks: drawn.marks };
  return { walk, told, ...page };
}

export { AT_REST, walked };

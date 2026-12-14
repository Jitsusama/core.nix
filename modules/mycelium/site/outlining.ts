// The outline view as the page carries it out. Where the reader is, what
// they have opened and each step they take are the kit's walk (walk.ts
// there), as on every page drawn as one outline, so this one is walked as
// Code's is: one thing open at each level, a fold opening to rows at its
// own level. Here is only what the map alone knows: which folds are open,
// the machine or builder a link named, the next cell that needs him, and
// the rows the walk asks to have written. What the rows are is outline.ts's,
// and their markup rows.ts's.

import type { Actions } from "../../local-sites/kit/keys.ts";
import { type Marking, rowsOf } from "../../local-sites/kit/outline.ts";
import { type Layer, minus, Walk } from "../../local-sites/kit/walk.ts";
import type { Now } from "./model.ts";
import { openedOf } from "./opened.ts";
import { flat, foldOf, type Line, outlineOf } from "./outline.ts";
import { outline } from "./rows.ts";
import { Strips } from "./strip.ts";
import { lineOf, markOf, write } from "./tree.ts";
import { needing, type Web } from "./web.ts";

/** What the outline is drawn of. */
interface Drawn {
  readonly now: Now;
  readonly web: Web;
  /** What the find holds. */
  readonly query: string;
  /** The cells of the one network held, which lead each list, or none held. */
  readonly own: ReadonlySet<string> | null;
}

/** A drawing that moves nothing under the reader, as a reading's is. */
const AS_IT_STANDS: Marking = { arriving: false, scroll: false };

/** The fold a pick names while no group lists its cell: none, so no group's line takes it. */
const UNLISTED = "";

/** The outline view: its rows, the folds opened in it, and the walk of them. */
class Outlining {
  /** Where the reader is and what they have open, and the keys that step them. */
  readonly walk: Walk;
  readonly #tree: HTMLElement;
  readonly #find: Layer;
  readonly #unfolded = new Set<string>();
  readonly #strips: Strips;
  #named: string | null = null;
  // The cell a mark on a group's line was pressed for: its row, and the fold it is listed in.
  #picked: { readonly id: string; readonly fold: string } | null = null;
  #lines: readonly Line[] = [];
  #drawn: Drawn | undefined;

  /** Writes into `tree`; `find` is the name being found, the last layer stepped out of. */
  constructor(tree: HTMLElement, find: Layer) {
    this.#tree = tree;
    this.#find = find;
    const [held, letGo] = find;
    this.walk = new Walk(tree, {
      draw: () => this.#write(),
      hides: () => this.#drawn?.query.trim() !== "",
      unfold: (id) => this.#unfold(id),
      part: markOf,
      // With nothing open, stepping out lets go of the cell picked by its mark, then of what
      // `find` holds, and of nothing where it holds nothing: letting go says so at the foot.
      letGo: () => {
        if (this.#letPicked()) {
          return true;
        }
        const was = held();
        if (was) {
          letGo();
        }
        return was;
      },
    });
    this.#strips = new Strips(tree, {
      nameOf: (cell) => this.#drawn?.web.marks.get(cell)?.cell?.short,
      open: (cell) => this.#pick(cell),
    });
    this.#hear(tree);
  }

  /** Hears the pointer on the outline: a press opens a row or shuts it, and a move gives the cursor. */
  #hear(tree: HTMLElement): void {
    tree.addEventListener("click", (event) => {
      const row = lineOf(event.target);
      if (row !== undefined) {
        event.preventDefault();
        // The line pressed is drawn again, so the outline keeps focus for the keys.
        tree.focus({ preventScroll: true });
        this.walk.toggle(row.dataset["id"] ?? "");
      }
    });
    // The pointer gives the outline's cursor as a key does, once it has moved: rows scrolling
    // under a still pointer tell of a move too, and that moves no cursor.
    let hovered = "";
    tree.addEventListener("pointermove", (event) => {
      const at = `${event.clientX} ${event.clientY}`;
      const id = lineOf(event.target, true)?.dataset["id"];
      if (at !== hovered && id !== undefined) {
        this.pointAt(id);
      }
      hovered = at;
    });
  }

  /**
   * The keys that walk the outline. Minus steps out a layer a press: of `first`, then of a row
   * open, then of the cell picked by its mark, then of the name being found, and goes up only
   * with none of them there.
   */
  keys(first: Layer): Actions {
    const row: Layer = [() => this.walk.path.length > 0, () => this.walk.stepOut()];
    const picked: Layer = [() => this.#lone() !== null, () => this.#letPicked()];
    return { ...this.walk.keys(), "-": minus(first, row, picked, this.#find) };
  }

  /**
   * The cell picked by its mark while it stands alone under its group's line: none once its
   * group is opened, which lists it with the rest, nor while a name is found, nor while no
   * group lists it.
   */
  #lone(): { readonly id: string; readonly fold: string } | null {
    const [picked, drawn] = [this.#picked, this.#drawn];
    if (picked === null || drawn === undefined || drawn.query.trim() !== "") {
      return null;
    }
    const listed = foldOf(drawn.web, picked.id.slice(2), drawn.own)?.fold === picked.fold;
    return listed && !this.#unfolded.has(picked.fold) ? picked : null;
  }

  /**
   * The picked cell in the group `drawn` lists it in, which a reading may have moved it to,
   * so what lets it go follows it there. A cell that asks or is stuck is a row of its own
   * and in no group: it stays picked while that row is open, naming no group, so the row
   * doesn't shut under the reader once the cell is back in one, whatever group was opened
   * or shut meanwhile.
   */
  #followed(drawn: Drawn): { readonly id: string; readonly fold: string } | null {
    const picked = this.#picked;
    if (picked === null) {
      return null;
    }
    const at = foldOf(drawn.web, picked.id.slice(2), drawn.own);
    if (at === undefined) {
      return this.walk.path.includes(picked.id) ? { id: picked.id, fold: UNLISTED } : null;
    }
    return { id: picked.id, fold: at.fold };
  }

  /**
   * Lets go of the cell picked by its mark, so its row goes from under its group's line,
   * the cursor going to that line where it stood on the row; false where none stands so.
   */
  #letPicked(): boolean {
    const lone = this.#lone();
    this.#picked = null;
    if (lone === null) {
      return false;
    }
    if (this.walk.cursor === lone.id) {
      this.walk.putOn(lone.fold);
    }
    this.walk.redraw({ arriving: true, scroll: true });
    return true;
  }

  /**
   * Opens the cell a mark on a group's line stands for, the keys back in the outline. Under
   * a group that is shut its row stands alone under the group's line, and opens there; in
   * one that is open it opens where it is listed, the rest of a long list unfolded for it.
   */
  #pick(cell: string): void {
    const drawn = this.#drawn;
    const at = drawn === undefined ? undefined : foldOf(drawn.web, cell, drawn.own);
    if (at === undefined) {
      return;
    }
    const id = `c:${cell}`;
    this.#picked = { id, fold: at.fold };
    if (at.rest && this.#unfolded.has(at.fold)) {
      this.#unfolded.add(`more:${at.fold}`);
    }
    this.#tree.focus({ preventScroll: true });
    this.walk.redraw(AS_IT_STANDS);
    if (this.walk.path.at(-1) === id) {
      this.walk.putOn(id);
      this.walk.mark({ arriving: true, scroll: true });
    } else {
      this.walk.toggle(id);
    }
  }

  /** The cell open deepest, by its address, or none. */
  get openCell(): string | null {
    const deepest = this.walk.path.at(-1);
    return flat(this.#lines).find((each) => each.id === deepest)?.cell ?? null;
  }

  /**
   * Draws the outline of `drawn` as the reader left it, the cursor marked as `marking` says.
   * The walk orders it: a row that has gone takes what it held open with it, but for a name
   * being found, which hides rows that are still there, so nothing shuts for one.
   */
  draw(drawn: Drawn, marking: Marking = AS_IT_STANDS): void {
    this.#drawn = drawn;
    this.#picked = this.#followed(drawn);
    this.walk.redraw(marking);
  }

  /** Writes the rows of what was last drawn with what the walk has open; false before any. */
  #write(): boolean {
    const drawn = this.#drawn;
    if (drawn === undefined) {
      return false;
    }
    const { path } = this.walk;
    // A pick no group lists is held by its open row alone: shut, it is let go here, at the
    // press, and not by whichever reading comes next.
    if (this.#picked?.fold === UNLISTED && !path.includes(this.#picked.id)) {
      this.#picked = null;
    }
    this.#lines = outlineOf(drawn.now, drawn.web, {
      path,
      unfolded: this.#unfolded,
      query: drawn.query,
      own: drawn.own,
      named: this.#named,
      picked: this.#picked?.id ?? null,
    });
    const rows = outline(this.#lines, {
      opened: (cell) => openedOf(drawn.web, cell),
      deepest: path.at(-1),
    });
    // What was written anew has every mark of each group: they are fitted to their lines,
    // and the keys stay on the mark that had them.
    const held = this.#strips.held;
    if (write(this.#tree, rows)) {
      this.#strips.fit(held);
    }
    return true;
  }

  /**
   * Opens the fold named `id` to the rows it stands for, after it at its level, or shuts it.
   * A group opened or shut lists the cell picked by its mark with the rest, and alone no more.
   */
  #unfold(id: string): void {
    if (!this.#unfolded.delete(id)) {
      this.#unfolded.add(id);
    }
    if (this.#picked?.fold === id) {
      this.#picked = null;
    }
    this.walk.redraw({ arriving: false, scroll: true });
  }

  /** Puts the cursor on the row named `id`, as a pointer moved onto it does. */
  pointAt(id: string): void {
    // A pointer moved onto the row the cursor already stands on makes it the reader's too.
    if (!(this.walk.put && id === this.walk.cursor)) {
      this.walk.putOn(id);
      this.walk.mark({ arriving: true, scroll: false });
    }
  }

  /** Puts the cursor on the first row drawn, as Return in the find does. */
  toFirst(): void {
    const first = rowsOf(this.#tree)[0]?.dataset["id"];
    if (first !== undefined) {
      this.walk.putOn(first);
    }
    this.walk.mark({ arriving: true, scroll: true });
  }

  /**
   * Opens the row named `id`, the cursor on it: a machine's or a builder's
   * that another page's link names is drawn for it though it is well.
   */
  landOn(id: string): void {
    this.#named = id.startsWith("m:") || id.startsWith("b:") ? id : this.#named;
    this.walk.path = [id];
    this.walk.putOn(id);
    this.walk.redraw({ arriving: false, scroll: true });
  }

  /** Opens the next cell that needs him after the one the cursor is on, round and round. */
  nextNeeding(): void {
    const ids = this.#drawn === undefined ? [] : needing(this.#drawn.web).map((id) => `c:${id}`);
    const at = this.walk.cursor === null ? -1 : ids.indexOf(this.walk.cursor);
    const next = ids[(at + 1) % Math.max(1, ids.length)];
    if (next === undefined) {
      return;
    }
    if (this.walk.path.at(-1) === next) {
      this.walk.putOn(next);
      this.walk.mark({ arriving: true, scroll: true });
    } else {
      this.walk.toggle(next);
    }
  }
}

export { Outlining };

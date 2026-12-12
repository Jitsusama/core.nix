// The walk of an outline, said once for every page drawn as one: the row
// the reader is on, whether a hand of theirs put them there, and the way
// down to what is open, with each step that moves them: a row opened in
// place or shut, a level stepped out, the cursor stepped, and the keys that
// do so. The rows themselves are outline.ts's, whose opening says the
// markup a page draws them in and what its sheet gives each mark.
//
// The port a page keeps to, the README beside this saying it at length:
// - It makes one walk of its outline's element and what only it knows
//   (Walking, below), and keeps no cursor and no way down of its own: it
//   reads `cursor` and `path` here as it draws.
// - Its `draw` writes the outline's markup, whole, before it returns, and
//   does nothing else: it marks no row, follows no address and asks
//   nothing of the walk but `path` and `cursor`. It says false where it
//   has nothing to draw from yet, and the walk then leaves all as it was.
// - It never calls `draw` itself. Whatever moved (a record, an address
//   landed on, a fold, a name found), it calls `redraw`, and the walk holds
//   the order: `draw`; where a row on the way is drawn no more and the page
//   hides none, the way cut short of it, `draw` again, then `follows`;
//   each block still folding away settled; has-open said; the cursor
//   settled, then marked.
// - A press, a step and every walking key go through the walk, which
//   follows a way a press changed before it draws it. `follows`, `unfold`
//   and `letGo` are the page's own; of them only `unfold` and `letGo` may
//   call `redraw`.
// - Minus goes a layer out at a press and, with nothing left to step out
//   of, up to the sites' home (`minus`, below, which a page with keys of
//   its own for stepping out makes its minus from too), though never as a
//   key held: going up takes a press of its own. Escape and the left
//   arrow step out and never leave the page.
// - One outline to a document: the rows are named row-0, row-1 and on in
//   the document's one space of ids, so a second outline would repeat them.

import type { Action, Actions, Pressed } from "./keys.ts";
import {
  arrive,
  type Folding,
  holdersOf,
  leave,
  type Marking,
  markRows,
  type Part,
  rowOf,
  rowsOf,
  strengths,
} from "./outline.ts";
import { stepped } from "./steps.ts";

/** What a page hands the walk of its outline: its own drawing, and what only it knows. */
interface Walking {
  /**
   * Writes the outline's markup as the way down and the page's own state stand, at once and
   * nothing more. False where the page has nothing to draw from yet, which leaves the outline,
   * the way and the cursor as they were.
   */
  readonly draw: () => boolean;
  /** Whether rows still there may be drawn no more, as while a name is found: none is gone. */
  readonly hides?: () => boolean;
  /** What a press on the fold named does; without it a fold opens in place as any row does. */
  readonly unfold?: (id: string) => void;
  /** What follows the way down once a press or a row's going changed it, as an address does. */
  readonly follows?: () => void;
  /** The part of a row that steps back as another opens: its line, unless the page says. */
  readonly part?: Part;
  /**
   * What stepping out does with nothing open, as letting go of a name being found, answering
   * whether there was anything to let go of: minus goes up only once there is not.
   */
  readonly letGo?: () => boolean;
}

/** The way home a redrawn page's head draws; a folder carried off alone has none. */
const WAY_HOME = ".page-head a.way-home";

/** The page's way home, or nothing where it has none or there is no page. */
function wayHome(): HTMLElement | null {
  return typeof document === "undefined" ? null : document.querySelector<HTMLElement>(WAY_HOME);
}

/** One layer a reader can step out of: whether it is there now, and the step out of it. */
type Layer = readonly [there: () => boolean, out: () => unknown];

/**
 * Follows the page's way home, up to the sites' home, as minus in an editor's view of a folder
 * goes up to the folder holding it. A key held goes nowhere: minus held to shut every level
 * would else leave the page by the repeat after the last. Where a page has no way home it
 * does nothing.
 */
function goUp(pressed?: Pressed): void {
  if (pressed?.repeat !== true) {
    wayHome()?.click();
  }
}

/**
 * What minus does, a layer at a press: the first of `layers` that is there is stepped out of,
 * and with none there the page goes up (`goUp`).
 */
function minus(...layers: readonly Layer[]): Action {
  return (pressed) => {
    const out = layers.find(([there]) => there())?.[1];
    if (out === undefined) {
      goUp(pressed);
    } else {
      out();
    }
  };
}

// The way home is told the key that follows it, which the head's sheet draws on it, here and
// not in the page's markup: where no script runs to answer the key, none is promised.
wayHome()?.setAttribute("aria-keyshortcuts", "-");

/** One outline's walk: where its reader is, what they have open, and each step they take. */
class Walk {
  readonly #outline: HTMLElement;
  readonly #page: Walking;
  #cursor: string | null = null;
  #put = false;
  #path: readonly string[] = [];
  /** Each row whose block still folds away, in the order shut, until the outline is drawn. */
  readonly #folding: { readonly id: string; readonly block: Folding }[] = [];

  /** The walk of `outline`, on no row and with nothing open, drawn and followed as `page` says. */
  constructor(outline: HTMLElement, page: Walking) {
    this.#outline = outline;
    this.#page = page;
  }

  /** The row the reader is on, by the id it's named by, whichever hand put them there. */
  get cursor(): string | null {
    return this.#cursor;
  }

  /** Whether a hand has put the cursor anywhere yet: until one does it stands on the first row. */
  get put(): boolean {
    return this.#put;
  }

  /** The rows opened in place, the outermost first: one way down, each row holding the next. */
  get path(): readonly string[] {
    return this.#path;
  }

  /** Sets what is open without a press, as landing on an address does; the page redraws after. */
  set path(rows: readonly string[]) {
    this.#path = rows;
  }

  /** Puts the cursor on the row named `id` by the reader's own hand, where it then stays. */
  putOn(id: string): void {
    this.#cursor = id;
    this.#put = true;
  }

  /** Starts over, as on another outline's rows: nothing open, the cursor no hand's. */
  startOver(): void {
    this.#path = [];
    this.#cursor = null;
    this.#put = false;
  }

  /** Marks the cursor's row as `marking` says, the outline drawn as it stands. */
  mark(marking: Marking): void {
    markRows(this.#outline, this.#cursor, marking);
  }

  /**
   * Draws the outline as it stands, in the one order every page needs. The page writes its
   * rows. A row on the way down that is drawn no more is shut, with what it held open, so the
   * row holding it is the one open deepest again: the page writes its rows without it and the
   * way is followed. Each block still folding away is stood back whole where its row is open
   * again. One left to fold is known no more, and stays folded to nothing while its element
   * lives, so a page draws no block under a row shut. Then the outline says whether anything
   * is open, and the cursor is marked as `marking` says: it stays on its row, or goes to the
   * innermost open row still drawn, or the first, when its row is gone or no hand has put it.
   */
  redraw(marking: Marking): void {
    const { draw, hides, follows } = this.#page;
    if (!draw()) {
      return;
    }
    const drawn = (id: string): boolean => rowOf(this.#outline, id) !== undefined;
    const gone = hides?.() === true ? -1 : this.#path.findIndex((each) => !drawn(each));
    if (gone !== -1) {
      this.#path = this.#path.slice(0, gone);
      draw();
      follows?.();
    }
    for (const { id, block } of this.#folding.splice(0)) {
      if (this.#path.includes(id)) {
        block.undo();
      } else {
        block.forget();
      }
    }
    this.#outline.classList.toggle("has-open", this.#path.length > 0);
    if (!this.put || this.#cursor === null || !drawn(this.#cursor)) {
      this.#cursor = this.#path.findLast(drawn) ?? rowsOf(this.#outline)[0]?.dataset["id"] ?? null;
    }
    this.mark(marking);
  }

  /**
   * Opens the row named `id` in place, or shuts it when it's the one open deepest; the cursor
   * goes to it. Opening sets the way down to the rows holding it and itself, so one thing is
   * open at each level and what was open beside it shuts, the rows off the way stepping back.
   * A row pressed while its block folds away opens again, whole, as does each row holding it.
   * A fold is the page's to open, where it says how.
   */
  toggle(id: string): void {
    const row = rowOf(this.#outline, id);
    if (row === undefined) {
      return;
    }
    this.putOn(id);
    const { unfold, follows, part } = this.#page;
    if (unfold !== undefined && row.classList.contains("fold")) {
      unfold(id);
    } else if (this.#path.at(-1) === id) {
      this.#shut(id);
    } else {
      const before = strengths(this.#outline, part);
      this.#path = [...holdersOf(row), id];
      follows?.();
      this.redraw({ arriving: false, scroll: true });
      arrive(this.#outline, id, before, part);
    }
  }

  /**
   * Shuts the row open deepest, named `id`: the way is followed at once, its block folds away
   * where it's drawn, and only then is the outline drawn without it, the window left where it
   * is and the rows that stepped back coming forward. Each block already folding away inside
   * it folds on, nothing done at its end, and is kept with it until that drawing.
   */
  #shut(id: string): void {
    const { follows, part } = this.#page;
    const before = strengths(this.#outline, part);
    this.#path = this.#path.slice(0, -1);
    follows?.();
    for (const { block } of this.#folding) {
      block.forget();
    }
    const block = leave(rowOf(this.#outline, id), () => {
      this.redraw({ arriving: false, scroll: false });
      arrive(this.#outline, null, before, part);
    });
    if (block !== null) {
      this.#folding.push({ id, block });
    }
  }

  /**
   * Shuts the row open deepest, the cursor going to it, so each press steps one level out. A
   * row drawn no more, as one a find hides, is shut all the same, the cursor going to the
   * nearest row above it still drawn, or staying where none is. With nothing open it's the
   * page's own way out, where it has one. Answers whether there was anything to step out of.
   */
  stepOut(): boolean {
    const deepest = this.#path.at(-1);
    const drawn = (id: string): boolean => rowOf(this.#outline, id) !== undefined;
    if (deepest === undefined) {
      return this.#page.letGo?.() === true;
    }
    if (drawn(deepest)) {
      this.toggle(deepest);
    } else {
      const above = this.#path.findLast(drawn);
      if (above !== undefined) {
        this.putOn(above);
      }
      this.#shut(deepest);
    }
    return true;
  }

  /**
   * Steps the cursor by `by` through the rows drawn, in the order the eye reads them, held to
   * the first and the last, which an endless step goes to, as g and G ask. From no row, or
   * from one drawn no more, a step lands on the first.
   */
  step(by: number): void {
    const ids = rowsOf(this.#outline).map((each) => each.dataset["id"] ?? "");
    const from = this.#cursor === null ? -1 : ids.indexOf(this.#cursor);
    const next = ids[stepped(from, by, ids.length)];
    if (next !== undefined) {
      this.putOn(next);
      this.mark({ arriving: true, scroll: true });
    }
  }

  /** Opens the row the cursor is on, or shuts it, as a press on it does. */
  press(): void {
    if (this.#cursor !== null) {
      this.toggle(this.#cursor);
    }
  }

  /** Opens the row the cursor is on, when it's shut. */
  open(): void {
    const row = rowOf(this.#outline, this.#cursor);
    if (this.#cursor !== null && row?.getAttribute("aria-expanded") === "false") {
      this.toggle(this.#cursor);
    }
  }

  /**
   * Follows the way out wearing `key` on the row open deepest, when it has one. The key is
   * matched by its value, as a row's id is, so one no selector could hold is found too.
   */
  way(key: string): void {
    const ways = ".deepest > [role=group] > .ways a[data-way]";
    [...this.#outline.querySelectorAll<HTMLAnchorElement>(ways)]
      .find((each) => each.dataset["way"] === key)
      ?.click();
  }

  /**
   * The keys every outline answers alike: j, k and the arrows step a row, g and Home go to the
   * first and G and End to the last, Return opens or shuts the cursor's row, the right arrow
   * opens it, and minus, the left arrow and Escape step out; minus alone, with nothing open
   * and nothing the page holds to let go of, goes up to the sites' home. A page spreads them
   * into its actions beside the keys that are its own.
   */
  keys(): Actions {
    const down: Action = () => this.step(1);
    const up: Action = () => this.step(-1);
    const first: Action = () => this.step(Number.NEGATIVE_INFINITY);
    const last: Action = () => this.step(Number.POSITIVE_INFINITY);
    const press: Action = () => this.press();
    const open: Action = () => this.open();
    const out: Action = () => {
      this.stepOut();
    };
    const goesUp: Action = (pressed) => {
      if (!this.stepOut()) {
        goUp(pressed);
      }
    };
    return {
      j: down,
      ArrowDown: down,
      k: up,
      ArrowUp: up,
      g: first,
      Home: first,
      G: last,
      End: last,
      Enter: press,
      ArrowRight: open,
      "-": goesUp,
      ArrowLeft: out,
      Escape: out,
    };
  }
}

export type { Layer, Walking };
export { minus, Walk };

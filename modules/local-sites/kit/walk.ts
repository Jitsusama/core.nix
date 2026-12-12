// The walk of an outline, said once for every page drawn as one: the row
// the reader is on, whether a hand of theirs put them there, and the way
// down to what is open, with each step that moves them: a row opened in
// place or shut, a level stepped out, the cursor stepped, and the keys that
// do so. A page makes one of its outline's element and what only it knows,
// reads the cursor and the way from it as it draws, and tells it once it
// has drawn. The rows themselves are outline.ts's.

import type { Action, Actions } from "./keys.ts";
import {
  arrive,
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
  /** Draws the outline again as it stands, ending in the walk's `drawn` with this marking. */
  readonly redraw: (marking: Marking) => void;
  /** What a press on the fold named does; without it a fold opens in place as any row does. */
  readonly unfold?: (id: string) => void;
  /** What follows the way down as a press changes it, as an address does, before the drawing. */
  readonly follows?: () => void;
  /** The part of a row that steps back as another opens: its line, unless the page says. */
  readonly part?: Part;
  /** What stepping out does with nothing open, as letting go of a name being found. */
  readonly letGo?: () => void;
}

/** One outline's walk: where its reader is, what they have open, and each step they take. */
class Walk {
  readonly #outline: HTMLElement;
  readonly #page: Walking;
  #cursor: string | null = null;
  #put = false;
  #path: readonly string[] = [];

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

  /** Sets what is open without a press, as landing on an address does; the page draws after. */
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
   * Shuts the first row on the way down that is drawn no more, and with it what it held open,
   * so the row holding it is the one open deepest again. Says whether one was, for the page to
   * draw again without it.
   */
  shutGone(): boolean {
    const gone = this.#path.findIndex((each) => rowOf(this.#outline, each) === undefined);
    if (gone !== -1) {
      this.#path = this.#path.slice(0, gone);
    }
    return gone !== -1;
  }

  /**
   * Takes the outline as the page has just drawn it: says on it whether anything is open, and
   * marks the cursor as `marking` says, which stays on its row, or goes to the innermost open
   * row still drawn, or the first, when its row is drawn no more or no hand has put it anywhere.
   */
  drawn(marking: Marking): void {
    this.#outline.classList.toggle("has-open", this.#path.length > 0);
    if (!this.put || rowOf(this.#outline, this.#cursor) === undefined) {
      const kept = this.#path.toReversed().find((each) => rowOf(this.#outline, each) !== undefined);
      this.#cursor = kept ?? rowsOf(this.#outline)[0]?.dataset["id"] ?? null;
    }
    this.mark(marking);
  }

  /**
   * Opens the row named `id` in place, or shuts it when it's the one open deepest; the cursor
   * goes to it. Opening sets the way down to the rows holding it and itself, so one thing is
   * open at each level and what was open beside it shuts, the rows off the way stepping back.
   * A fold is the page's to open, where it says how.
   */
  toggle(id: string): void {
    const row = rowOf(this.#outline, id);
    if (row === undefined) {
      return;
    }
    this.putOn(id);
    const { redraw, unfold, follows, part } = this.#page;
    if (unfold !== undefined && row.classList.contains("fold")) {
      unfold(id);
      return;
    }
    const before = strengths(this.#outline, part);
    if (this.#path.at(-1) === id) {
      this.#path = this.#path.slice(0, -1);
      follows?.();
      leave(row, () => {
        redraw({ arriving: false, scroll: false });
        arrive(this.#outline, null, before, part);
      });
      return;
    }
    this.#path = [...holdersOf(row), id];
    follows?.();
    redraw({ arriving: false, scroll: true });
    arrive(this.#outline, id, before, part);
  }

  /**
   * Shuts the row open deepest, the cursor going to it, so each press steps one level out; with
   * nothing open it's the page's own way out, where it has one.
   */
  stepOut(): void {
    const deepest = this.#path.at(-1);
    if (deepest === undefined) {
      this.#page.letGo?.();
    } else {
      this.toggle(deepest);
    }
  }

  /**
   * Steps the cursor by `by` through the rows drawn, in the order the eye reads them, held to
   * the first and the last, which an endless step goes to. From no row, or from one drawn no
   * more, a step lands on the first.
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

  /** Follows the way out wearing `key` on the row open deepest, when it has one. */
  way(key: string): void {
    this.#outline
      .querySelector<HTMLAnchorElement>(`.deepest > [role=group] > .ways a[data-way="${key}"]`)
      ?.click();
  }

  /**
   * The keys every outline answers alike: j, k and the arrows step a row, g and Home go to the
   * first and G and End to the last, Return opens or shuts the cursor's row, the right arrow
   * opens it, and minus, the left arrow and Escape step out. A page spreads them into its
   * actions beside the keys that are its own.
   */
  keys(): Actions {
    const down: Action = () => this.step(1);
    const up: Action = () => this.step(-1);
    const first: Action = () => this.step(Number.NEGATIVE_INFINITY);
    const last: Action = () => this.step(Number.POSITIVE_INFINITY);
    const press: Action = () => this.press();
    const open: Action = () => this.open();
    const out: Action = () => this.stepOut();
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
      "-": out,
      ArrowLeft: out,
      Escape: out,
    };
  }
}

export type { Walking };
export { Walk };

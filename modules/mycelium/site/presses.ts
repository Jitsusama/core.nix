// What the pointers held down on the map come to: a press, which stays the
// page's own; a drag, which moves the web; two fingers' pinch; and a double
// press on open ground. Kept apart from the listeners that hear the
// pointers (gestures.ts), and decided from where each pointer was and the
// view alone, so each refusal is tried by itself: a press that wanders
// where the web has nowhere to go is still a press, a pointer that moves
// with nothing held drags nothing, one whose lift was never heard begins
// its next press afresh, and a double press counts only where both its
// presses fell on open ground and neither was spent on work of its own.

import type { Place } from "./layout.ts";
import type { View } from "./view.ts";
import { about, type Ground, moved } from "./zoom.ts";

/** How far a pointer may wander, in px, and its press still be a press and no drag. */
const SLOP = 4;

/** Whether two views are one: as near, and the web in the same place. */
function same(one: View, other: View): boolean {
  return one.z === other.z && one.dx === other.dx && one.dy === other.dy;
}

/** The pointers held down on the map, and what the press under way has become. */
class Presses {
  /** Each pointer held down, and where it last was, in the map's own px. */
  readonly #down = new Map<number, Place>();
  /** Where the press under way began, and what it has become: still a press, or a drag. */
  #began: Place | undefined;
  #kind: "press" | "drag" = "press";
  /** Whether the press before this one, and this one, began on open ground. */
  #open = [false, false];

  /** Whether a pointer is held down on the map. */
  get held(): boolean {
    return this.#down.size > 0;
  }

  /** Whether the press under way, or the last to lift, became a drag. */
  get dragged(): boolean {
    return this.#kind === "drag";
  }

  /** Whether the last two presses both began on open ground, as a double press there does. */
  get twice(): boolean {
    return this.#open.every(Boolean);
  }

  /**
   * The last press was spent on something else than the ground it fell on, as on letting
   * go of a network held: it is half of no double press.
   */
  spent(): void {
    this.#open = [false, false];
  }

  /**
   * The pointer `id` goes down at `at`: a press begins, or a second finger
   * joins the first. `open` says it fell on open ground where the view may
   * move. A pointer that is down already was never heard to lift, off the
   * map or under a menu, so the press it left is dropped and this one
   * begins afresh.
   */
  down(id: number, at: Place, open: boolean): void {
    this.#down.delete(id);
    if (this.#down.size === 0) {
      this.#began = at;
      this.#kind = "press";
      this.#open = [this.#open[1] ?? false, open];
    }
    this.#down.set(id, at);
  }

  /**
   * The pointer `id` moves to `now`, with a button or a finger down as
   * `pressed` says: the view the web is moved to, or nothing where nothing
   * moves. `on` is the web where the view may move, nothing while a cell
   * is open. One pointer drags the web once it is past a press's slop and
   * the web has moved with it; where the web has nowhere to go, as at the
   * whole web, its press is still a press. Two pinch the web about their
   * middle, which it then follows. A pointer moving with nothing pressed
   * was let go where the map never heard it, and is lifted.
   */
  move(id: number, now: Place, on: Ground | undefined, pressed = true): View | undefined {
    if (!pressed) {
      this.up(id);
      return undefined;
    }
    const was = this.#down.get(id);
    if (was === undefined || this.#began === undefined || on === undefined) {
      return undefined;
    }
    const [other] = [...this.#down].filter(([each]) => each !== id).map(([, at]) => at);
    if (other === undefined) {
      const far = Math.hypot(now.x - this.#began.x, now.y - this.#began.y);
      const to = moved(on, { x: now.x - was.x, y: now.y - was.y });
      if (this.#kind === "press" && (far < SLOP || same(to, on.view))) {
        return undefined;
      }
      this.#down.set(id, now);
      this.#kind = "drag";
      return to;
    }
    this.#down.set(id, now);
    this.#kind = "drag";
    // Closer by how far apart the two have come, about their middle.
    const middle = (one: Place): Place => ({ x: (one.x + other.x) / 2, y: (one.y + other.y) / 2 });
    const apart = (one: Place): number => Math.hypot(one.x - other.x, one.y - other.y) || 1;
    const [from, to] = [middle(was), middle(now)];
    const pinched = about(on, from, apart(now) / apart(was));
    return moved({ ...on, view: pinched }, { x: to.x - from.x, y: to.y - from.y });
  }

  /** The pointer `id` lifts, or the browser takes it away. */
  up(id: number): void {
    this.#down.delete(id);
  }

  /**
   * Whether the click now heard is the one a drag ends in, which is no
   * press of the page's: asked once for each click, since the next is a
   * press again.
   */
  strays(): boolean {
    const dragged = this.#kind === "drag";
    this.#kind = "press";
    return dragged;
  }
}

export { Presses, SLOP };

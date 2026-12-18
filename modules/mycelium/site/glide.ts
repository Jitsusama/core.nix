// The map going in to a cell and back out: the view glides from where it is
// to where it is going, eased so it neither starts nor stops at a jerk, and
// is there at once where the reader asks for less motion. One step is one
// glide: asked again for the view it is already going to, a glide goes on
// as it was, since one begun again from where it stands slows and starts
// anew, which reads as a stutter. Nothing else on the page moves by itself.

import { still } from "./page.ts";
import { between, type View, WHOLE } from "./view.ts";

/** How long the map takes to go in to a cell, or back out, in milliseconds. */
const GLIDE_MS = 240;

/** How long past its time a glide may run before it is set where it was going. */
const LATE_MS = 80;

/** The view the map is drawn in, and the glide between two views under way. */
class Glide {
  #view: View = WHOLE;
  /** Where the glide under way is going, and how far along it is, eased, from 0 to 1. */
  #to: View | undefined;
  #share = 0;
  #frame: number | undefined;
  #late: number | undefined;
  readonly #draw: (settled: boolean) => void;

  /** Draws through `draw`, told whether the view has come to rest. */
  constructor(draw: (settled: boolean) => void) {
    this.#draw = draw;
  }

  /** The view as it stands. */
  get view(): View {
    return this.#view;
  }

  /** Whether a glide is under way. */
  get moving(): boolean {
    return this.#frame !== undefined;
  }

  /** Where the glide under way is going and how far along it is; nothing at rest. */
  get going(): { readonly to: View; readonly share: number } | undefined {
    return this.#to === undefined ? undefined : { to: this.#to, share: this.#share };
  }

  /**
   * Sets the view to `to` at once, as a reading does where nothing was asked to move, and
   * as the wheel and a drag do, which end a glide under way where they find one.
   */
  set(to: View): void {
    this.#end();
    this.#view = to;
  }

  /** Ends the glide under way, if one is, where it stands. */
  #end(): void {
    if (this.#frame !== undefined) {
      cancelAnimationFrame(this.#frame);
      this.#frame = undefined;
    }
    globalThis.clearTimeout(this.#late);
    this.#late = undefined;
    this.#to = undefined;
  }

  /**
   * Glides the view to `to`, drawing each frame, the last one settled. A glide already on
   * its way there goes on as it was.
   */
  to(to: View): void {
    const at = (view: View): boolean => view.z === to.z && view.dx === to.dx && view.dy === to.dy;
    if (this.#to !== undefined && at(this.#to)) {
      return;
    }
    const from = this.#view;
    const began = performance.now();
    this.#end();
    // Where it already is, there is nothing to glide through: it is drawn at rest at once.
    if (still() || at(from)) {
      this.#view = to;
      this.#draw(true);
      return;
    }
    this.#to = to;
    const frame = (): void => {
      const share = Math.min(1, (performance.now() - began) / GLIDE_MS);
      const eased = share < 0.5 ? 2 * share * share : 1 - (-2 * share + 2) ** 2 / 2;
      this.#share = eased;
      this.#view = between(from, to, eased);
      if (share < 1) {
        this.#frame = requestAnimationFrame(frame);
      } else {
        this.#end();
      }
      this.#draw(share >= 1);
    };
    // A tab that draws no frames, as a hidden one, would leave the map mid-glide with no
    // name on it, so a glide past its time is set where it was going.
    this.#late = globalThis.setTimeout(() => {
      this.#end();
      this.#view = to;
      this.#draw(true);
    }, GLIDE_MS + LATE_MS);
    frame();
  }
}

export { Glide };

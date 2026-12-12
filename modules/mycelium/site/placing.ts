// The places the page keeps for the web's marks while it is up. The web is
// laid out whole once, in slices between frames so the page never freezes,
// and after that a reading moves no mark: one that comes is settled alone,
// one that goes frees its place, and a window resized keeps the picture. A
// reload lays it out afresh, to the same picture while the record is the
// same.

import { refitted, withComers } from "./kept.ts";
import { type Frame, Laying, type Place } from "./layout.ts";
import { bodiesOf, springsOf, type Web } from "./web.ts";

/** How long a slice of the laying may run before it gives the page a frame, in milliseconds. */
const SLICE_MS = 8;

/** Whether two frames are one window: the same size, and the head's words in the same place. */
function sameFrame(one: Frame, other: Frame): boolean {
  return (
    one.width === other.width &&
    one.height === other.height &&
    one.phone === other.phone &&
    one.words.left === other.words.left &&
    one.words.right === other.words.right &&
    one.words.bottom === other.words.bottom
  );
}

/** The web's places, kept. */
class Placing {
  #places: Map<string, Place> | undefined;
  #frame: Frame | undefined;
  #laying: Laying | undefined;
  /** The web and frame last asked for, which a laying under way takes up once it ends. */
  #asked: { readonly web: Web; readonly frame: Frame } | undefined;
  readonly #placed: () => void;

  /** Tells `placed` each time the places are ready or have changed. */
  constructor(placed: () => void) {
    this.#placed = placed;
  }

  /** Where each mark sits, or nothing until the web is first laid out. */
  get places(): ReadonlyMap<string, Place> | undefined {
    return this.#places;
  }

  /** The window the places were laid out in. */
  get frame(): Frame | undefined {
    return this.#frame;
  }

  /**
   * Takes `web` as it stands in `frame`: lays it out whole where it never
   * was, and otherwise keeps every place, settles what came and refits the
   * rest where the window changed.
   */
  take(web: Web, frame: Frame): void {
    this.#asked = { web, frame };
    if (this.#laying !== undefined) {
      return;
    }
    if (this.#places === undefined || this.#frame === undefined) {
      this.#lay(web, frame);
      return;
    }
    const bodies = bodiesOf(web, frame.phone);
    const kept = sameFrame(this.#frame, frame)
      ? this.#places
      : refitted(this.#places, bodies, this.#frame, frame);
    this.#places = withComers(kept, bodies, springsOf(web), frame);
    this.#frame = frame;
    this.#placed();
  }

  /** Lays `web` out whole in `frame`, a slice at a time. */
  #lay(web: Web, frame: Frame): void {
    const laying = new Laying(bodiesOf(web, frame.phone), springsOf(web), frame);
    this.#laying = laying;
    const slice = (): void => {
      const began = performance.now();
      while (!laying.done && performance.now() - began < SLICE_MS) {
        laying.step();
      }
      if (!laying.done) {
        globalThis.setTimeout(slice, 0);
        return;
      }
      this.#laying = undefined;
      this.#places = laying.places;
      this.#frame = frame;
      // What came, went or was resized while it was laid out is taken up now.
      const asked = this.#asked;
      if (asked !== undefined && (asked.web !== web || !sameFrame(asked.frame, frame))) {
        this.take(asked.web, asked.frame);
      } else {
        this.#placed();
      }
    };
    slice();
  }
}

export { Placing };

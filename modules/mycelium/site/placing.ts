// The places the page keeps for the web's marks while it is up. The web is
// laid out whole once, in slices between frames so the page never freezes,
// and after that a reading moves no mark: one that comes is settled alone,
// one that goes frees its place, and a window resized keeps the picture. A
// reload lays it out afresh, to the same picture while the record is the
// same.
//
// A web of another moment is drawn on these same places (playing.ts): the
// marks it holds that the web now doesn't, cells that ended since, are lent
// places beside the kept ones (lent.ts), each clear of every mark it is ever
// drawn with and kept by nothing, so the web's own places stand as they
// were when the lending ends. A day's ended cells are several hundred, so
// they are lent places in slices as the laying is, and a place once lent is
// lent again as it was while the window stands.

import { refitted, withComers } from "./kept.ts";
import { type Frame, Laying, type Place } from "./layout.ts";
import { Lending } from "./lent.ts";
import type { Lived } from "./talked.ts";
import { bodiesOf, springsOf, type Web } from "./web.ts";

/** How long a slice of the laying may run before it gives the page a frame, in milliseconds. */
const SLICE_MS = 8;

/** How many marks are lent places at once whatever the clock says: the few of a quiet day. */
const FEW = 8;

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
  /** A web whose marks are lent places beside the kept ones. */
  #beside: Web | undefined;
  /** When each of its marks that stood only a while did; one it says nothing of, throughout. */
  #stood: ReadonlyMap<string, Lived> | undefined;
  /** The places last lent, with the kept ones among them, and a lending under way. */
  #lent: Map<string, Place> | undefined;
  #lending: Lending | undefined;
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
    return (this.#beside === undefined ? undefined : this.#lent) ?? this.#places;
  }

  /**
   * Lends a place to each mark of `beside` the web's own places hold none for, clear of
   * them and of each other lent one that stood while it did, as `stood` says, for as long
   * as it is lent; with none, the web's own places alone stand again, as they were.
   * Whoever lends draws, and `placed` is told only where the marks were too many to lend
   * places at once, when the last of them has its place.
   */
  lend(beside: Web | undefined, stood?: ReadonlyMap<string, Lived>): void {
    if (beside !== this.#beside) {
      [this.#beside, this.#stood] = [beside, stood];
      this.#settle();
    }
  }

  /**
   * Settles the places lent, of the places kept as they now stand. A mark lent a place
   * before keeps it, so a reading of now under an earlier moment, or the day played a
   * second time, settles only what it never placed; until a lending ends, the places
   * lent before it stand.
   */
  #settle(): void {
    const [beside, places, frame] = [this.#beside, this.#places, this.#frame];
    this.#lending = undefined;
    if (beside === undefined || places === undefined || frame === undefined) {
      return;
    }
    const held = new Map([...(this.#lent ?? []), ...places]);
    const bodies = bodiesOf(beside, frame.phone);
    // A mark the web holds now is drawn at every moment, whatever is said of when it
    // stood: the husk of a maker that ended is, long after its last talk.
    const stood = new Map([...(this.#stood ?? [])].filter(([id]) => !places.has(id)));
    const lending = new Lending(held, { bodies, springs: springsOf(beside), stood }, frame);
    this.#lending = lending;
    const slice = (told: boolean): void => {
      if (this.#lending !== lending) {
        return;
      }
      const began = performance.now();
      for (let settled = 0; !lending.done; settled += 1) {
        if (settled >= FEW && performance.now() - began >= SLICE_MS) {
          globalThis.setTimeout(slice, 0, true);
          return;
        }
        lending.step();
      }
      [this.#lent, this.#lending] = [lending.places, undefined];
      if (told) {
        this.#placed();
      }
    };
    slice(false);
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
    const same = sameFrame(this.#frame, frame);
    const kept = same ? this.#places : refitted(this.#places, bodies, this.#frame, frame);
    // A place lent in another window is no place in this one.
    this.#lent = same ? this.#lent : undefined;
    this.#places = withComers(kept, bodies, springsOf(web), frame);
    this.#frame = frame;
    this.#settle();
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
      this.#settle();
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

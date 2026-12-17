// What holds a cell on the map, and what lets it go. The keys hold none
// until a key or a press takes one, so a first visit and a reload draw
// nothing ringed, named whole or lit: a walking key then takes the cell
// the page rests on, and the next walks from it. Escape, or a press on
// open ground with nothing open, lets it go again, and the foot says so.
// The pointer holds none either: the mark it is on is drawn as the keys'
// own only while it is there, and moving off it gives the map back as the
// keys left it. A key pressed meanwhile acts on that mark and so keeps it,
// and the keys then have the map: a pointer left resting on a mark points
// at it again only once it has moved onto another. A touch has no hover:
// its tap is a press.

import { restOf, type Web } from "./web.ts";

/** What the foot says as the keys let go, which a screen reader hears. */
const LET_GO = "No cell held.";

/**
 * The cell a key acts on: the mark `pointed` at, else the one the keys
 * `held`, else the cell the page rests on, so a key pressed with nothing
 * held starts where the page would have had him look.
 */
function actedOn(pointed: string | null, held: string | null, web: Web | undefined): string | null {
  return pointed ?? held ?? (web === undefined ? null : restOf(web));
}

/** The pointer on the map: the mark it points at, while it is on one the keys haven't taken. */
class Pointer {
  /** The mark the pointer is over, and the one it points at: none once the keys take a cell. */
  #over: string | null = null;
  #on: string | null = null;
  /** The cell the keys held as the map was last drawn, by which they are seen to take another. */
  #held: string | null = null;

  /**
   * Hears the pointer on `map`, and tells `moved` as it comes to point at a mark or at
   * none: `markAt` says which mark an event of it is on. The map says while it is on one,
   * since a mark that is painted has no element to say it can be pressed.
   */
  constructor(map: HTMLElement, moved: () => void, markAt: (event: Event) => string | undefined) {
    const to = (id: string | null): void => {
      const [was, same] = [this.#on, id === this.#over];
      [this.#over, this.#on] = [id, same ? was : id];
      map.toggleAttribute("data-pointed", id !== null);
      if (this.#on !== was) {
        moved();
      }
    };
    map.addEventListener("pointermove", (event) => {
      if (event.pointerType !== "touch") {
        to(markAt(event) ?? null);
      }
    });
    map.addEventListener("pointerleave", () => to(null));
  }

  /** The mark the pointer points at, or none. */
  get on(): string | null {
    return this.#on;
  }

  /**
   * The mark drawn as held while the keys hold `held`: the one pointed at, until the keys
   * take another cell or let theirs go, which is theirs to show.
   */
  shown(held: string | null): string | null {
    if (held !== this.#held) {
      [this.#held, this.#on] = [held, null];
    }
    return this.#on ?? held;
  }

  /** The cell a key acts on (`actedOn`), which the pointer gives up to the keys. */
  taken(held: string | null, web: Web | undefined): string | null {
    const on = actedOn(this.#on, held, web);
    this.#on = null;
    return on;
  }
}

export { actedOn, LET_GO, Pointer };

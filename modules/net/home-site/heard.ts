// What net's watches couldn't read, for the foot to say, how the watch of
// the consoles away stands, and when an address lands on the device it
// names, which may be a console that watch has yet to draw. The kit's
// feed says what it couldn't read of an answer before handing over the
// rest of it in the same turn, so those records mustn't clear what was
// lost from them. Only a whole answer
// makes the watch's records complete again (the kit's records.ts), so only
// one in a later turn clears it, as the network page's hearing.ts does for
// each of its watches. The reader's cursor goes back to its row once a
// gap that took the row away ends. Nothing here touches the page, so each
// case is proven in node.

import { STRAY, type Standing } from "../../local-sites/kit/feed.ts";
import type { Marking } from "../../local-sites/kit/outline.ts";
import type { Record } from "../../local-sites/kit/records.ts";
import type { House, Place } from "./model.ts";
import { namedBy } from "./words.ts";

/** A sentence's own stop, which a refusal's reason may end with. */
const STOP = /\.$/u;

class Heard {
  // What the watch is of, after "what net said", where it isn't the devices'.
  readonly #of: string;
  // The last thing the watch couldn't read, in a sentence, said until a whole answer comes.
  #said = "";
  // Whether an unread line may have held a record, until a whole answer comes.
  #hiding = false;
  // Whether the answer being handed over is the one that raised what was said.
  #raising = false;

  /** A watch's hearing, `of` naming what it watches where it isn't the devices. */
  constructor(of = "") {
    this.#of = of;
  }

  /** The watch handed over records, all of them when `whole`. */
  moved(whole: boolean): void {
    if (whole && !this.#raising) {
      this.#said = "";
      this.#hiding = false;
    }
  }

  /** The watch couldn't read `what`. */
  problem(what: string): void {
    const stray = what.startsWith(STRAY);
    // A stray answer hid no record, so it never takes the place of a line that may have.
    if (stray && this.#hiding) {
      return;
    }
    this.#said = `Couldn't read what net said${this.#of}: ${what}.`;
    if (!stray) {
      this.#hiding = true;
    }
    this.#raising = true;
    queueMicrotask(() => {
      this.#raising = false;
    });
  }

  /** What the watch last couldn't read, in a sentence, or nothing. */
  said(): string {
    return this.#said;
  }
}

/**
 * The watch of the consoles off the network, which the page draws without. What it holds is
 * drawn only while it stands live and has told its records whole since it last broke: what it
 * held before may be a console switched on since. The sites' server tells a page joining a
 * watch already followed its records and then that it's live, and one it first reaches the
 * other way round (modules/local-sites/src/upstream.rs), so a whole answer counts in either
 * order. While it can't be read the foot says the consoles away aren't shown, and what it
 * couldn't read is said as the devices' watch's is, naming it.
 */
class Away {
  readonly heard = new Heard(" of the consoles away");
  #standing: Standing | undefined;
  // Whether it has told its records whole since it last went stale or broke.
  #whole = false;

  /** The watch stands as `standing` now, answering whether that changed what's drawn of it. */
  stands(standing: Standing): boolean {
    const was = this.drawn();
    this.#standing = standing;
    if (standing.state === "stale" || standing.state === "broken") {
      this.#whole = false;
    }
    return was !== this.drawn();
  }

  /** The watch handed over records, all of them when `whole`. */
  moved(whole: boolean): void {
    this.heard.moved(whole);
    this.#whole ||= whole;
  }

  /** Whether what the watch holds is drawn: only while it's live and told whole since. */
  drawn(): boolean {
    return this.#standing?.state === "live" && this.#whole;
  }

  /** `held`, the watch's records, as the house draws them: none while they aren't drawn. */
  now(held: readonly Record[]): readonly Record[] {
    return this.drawn() ? held : [];
  }

  /**
   * Whether a device open, `open` of the places drawn, `ids`, is kept open though its row isn't
   * drawn: only while what the watch holds isn't drawn, as the device may be a console away
   * that comes back once it is. Once it is drawn, a device it doesn't hold either is gone.
   */
  holds(open: string | undefined, ids: readonly string[]): boolean {
    return !this.drawn() && open !== undefined && !ids.includes(open);
  }

  /**
   * Whether a row may be away a while and come back: while the house holds no place, `places`
   * none, as in net's first minute, or while what the watch holds isn't drawn.
   */
  gap(places: number): boolean {
    return places === 0 || !this.drawn();
  }

  /**
   * What the foot says of the watch: that the consoles away aren't shown while it can't be
   * read, and why, then what it last couldn't read. A watch still connecting, or live and
   * about to tell, says nothing, as it will draw in a moment.
   */
  said(): string {
    const state = this.#standing?.state;
    const why = this.#standing?.reason;
    const shown =
      state === "stale" || state === "broken"
        ? `Consoles away aren't shown${why === undefined ? "" : `: ${why.replace(STOP, "")}`}.`
        : "";
    return [shown, this.heard.said()].filter(Boolean).join(" ");
  }
}

/**
 * The address the page was opened at or moved to, kept until it lands on the place it names or
 * is spent. It waits while it names no device and the consoles away aren't drawn, at the
 * page's opening as through a break, since it may name a console away that comes once they
 * are; drawn and naming none, or naming a device that is no place, it's spent on nothing. The
 * reader's own key or press spends it too, so it never opens a place under them later, as the
 * network page's arrival.ts gives one up; a record taking a row away is no act of theirs.
 */
class Landing {
  #hash: string;

  /** An address, `hash`, the page opened at. */
  constructor(hash: string) {
    this.#hash = hash;
  }

  /** The page moved to the address `hash`, as Back or a typed fragment does. */
  asked(hash: string): void {
    this.#hash = hash;
  }

  /** The reader acted: what still waits is theirs no more. */
  walked(): void {
    this.#hash = "";
  }

  /**
   * The place to open in `house` now, the consoles away drawn or not as `drawn` says, spending
   * the address; nothing while it waits, once it's spent, or while the house holds no place, as
   * a round telling none leaves it to try again.
   */
  lands(house: House, drawn: boolean): Place | undefined {
    if (this.#hash === "" || house.places.length === 0) {
      return undefined;
    }
    const device = namedBy(house, this.#hash);
    if (device === undefined && !drawn) {
      return undefined;
    }
    this.#hash = "";
    return house.places.find((each) => each.id === device?.id);
  }
}

/** A walk as the cursor's keeping needs it: its cursor, whether a hand put it, and a drawing. */
interface Cursor {
  readonly cursor: string | null;
  readonly put: boolean;
  putOn(id: string): void;
  redraw(marking: Marking): void;
}

/**
 * The row the reader put the cursor on, kept through a gap that may take it away (`Away.gap`).
 * While its row isn't drawn the walk moves the cursor to one that is, and left there, Return
 * would open that row and shut a console that came back open. It goes back once the gap ends,
 * unless the reader's own key, press or pointer acted meanwhile, as the network page's
 * arrival.ts keeps its cursor through a gap: only their act says they moved, since one that
 * leaves the cursor where the walk put it moves nothing that can be seen.
 */
class Kept {
  // The row the cursor goes back to, or none while no gap is on or the reader acted in it.
  #waits: string | null = null;

  /**
   * Draws `walk` again, keeping the cursor's row while `gap` is on and putting the cursor back
   * on it once it ends, the window following it there or to a device an address opened,
   * `landed`. A cursor no hand put is left where the walk stands it.
   */
  draw(walk: Cursor, gap: boolean, landed: boolean): void {
    let back = false;
    if (gap) {
      this.#waits ??= walk.put ? walk.cursor : null;
    } else if (this.#waits !== null) {
      back = walk.cursor !== this.#waits;
      walk.putOn(this.#waits);
      this.#waits = null;
    }
    walk.redraw({ arriving: false, scroll: landed || back });
  }

  /** The reader acted: the row the cursor waits to go back to is theirs no more. */
  walked(): void {
    this.#waits = null;
  }
}

export { Away, Heard, Kept, Landing };

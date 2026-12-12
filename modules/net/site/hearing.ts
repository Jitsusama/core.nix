// What net's watches couldn't read, for the foot to say. The kit's feed says
// what it couldn't read of an answer before handing over the rest of it in
// the same turn, so those records mustn't clear what was lost from them.
// Only a whole answer makes a watch's records complete again (the kit's
// records.ts), so only one clears what it couldn't read.

import { type Hearing as Heeding, STRAY, type Standing } from "../../local-sites/kit/feed.ts";

class Hearing {
  // The last thing each watch couldn't read, said until a whole answer comes.
  readonly #problems = new Map<string, string>();
  // The watches whose unread lines may have held a record, until a whole answer comes.
  readonly #hiding = new Set<string>();
  readonly #raising = new Set<string>();

  /** The watch of `kind` handed over records, all of them when `whole`. */
  moved(kind: string, whole: boolean): void {
    if (whole && !this.#raising.has(kind)) {
      this.#problems.delete(kind);
      this.#hiding.delete(kind);
    }
  }

  /** The watch of `kind` couldn't read `what`. */
  problem(kind: string, what: string): void {
    const stray = what.startsWith(STRAY);
    // A stray answer hid no record, so it never takes the place of a line
    // that may have.
    if (stray && this.#hiding.has(kind)) {
      return;
    }
    this.#problems.set(kind, `${kind}: ${what}`);
    if (!stray) {
      this.#hiding.add(kind);
    }
    this.#raising.add(kind);
    queueMicrotask(() => this.#raising.delete(kind));
  }

  /** What each watch last couldn't read. */
  problems(): string[] {
    return [...this.#problems.values()];
  }
}

/** What the page does as one of net's watches is heard. */
interface Page {
  /** Notes that the watch's records have come. */
  readonly told: () => void;
  /** Notes how the watch stands now. */
  readonly stood: (stands: Standing) => void;
  /** Draws the page once in the next frame. */
  readonly drawSoon: () => void;
  /** Says again how net's feeds stand, at the foot and where nothing is drawn. */
  readonly sayStands: () => void;
}

/**
 * What the watch of `kind` does as its feed goes: `hearing` is told
 * first, so the drawing or the saying that follows counts what it heard.
 * Records moved draw the page; a feed that never answers moves nothing,
 * so its standing is said as it comes; and what it couldn't read is said
 * with the next drawing.
 */
function heeding(hearing: Hearing, kind: string, page: Page): Heeding {
  return {
    moved: (_held, change) => {
      page.told();
      hearing.moved(kind, change.whole);
      page.drawSoon();
    },
    stands: (stands) => {
      page.stood(stands);
      page.sayStands();
    },
    problem: (what) => {
      hearing.problem(kind, what);
      page.drawSoon();
    },
  };
}

export type { Page };
export { Hearing, heeding };

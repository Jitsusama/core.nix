// What net's device watch couldn't read, for the foot to say. The kit's
// feed says what it couldn't read of an answer before handing over the
// rest of it in the same turn, so those records mustn't clear what was
// lost from them. Only a whole answer makes the watch's records complete
// again (the kit's records.ts), so only one in a later turn clears it, as
// the network page's hearing.ts does for each of its watches.

import { STRAY } from "../../local-sites/kit/feed.ts";

class Heard {
  // The last thing the watch couldn't read, in a sentence, said until a whole answer comes.
  #said = "";
  // Whether an unread line may have held a record, until a whole answer comes.
  #hiding = false;
  // Whether the answer being handed over is the one that raised what was said.
  #raising = false;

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
    this.#said = `Couldn't read what net said: ${what}.`;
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

export { Heard };

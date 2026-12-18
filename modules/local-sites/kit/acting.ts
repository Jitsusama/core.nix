// Where a page may act, found: what it asks the server it may do, and
// what it does where the answer is nothing yet. The server lets only a
// page it served under its acting name act, so one opened under another
// name is told where that is at its hello and goes there once, the same
// path and the same place: every older link to the page still acts. It
// goes once a load. The address it goes to says it moved, and a page that
// moved follows no second word to move, so no two servers can pass it
// back and forth; it stays, and draws no act it would be refused.
//
// The server lets a page act only in a browser proven as his, since a
// command on the machine can say any page's name (../src/proof.rs). A
// page told its browser isn't follows the link that proves it, by itself
// and once a load: the desktop lays a ticket and opens it in a tab of
// this browser, which then holds the proof for every page. Meanwhile the
// page asks the server what it may do again each second, for a minute,
// and draws the acts once it is told them.

import { offered, type Offered } from "./act.ts";
import { browserClock, type Reaching } from "./feed.ts";

/** What the address of a page that moved to the acting name says, so it moves no more. */
const MOVED = "moved";

/** The one link a page follows to have its browser proven, as the server names it. */
const PROVE = "sites-prove:";

/** How long a page waits on the prover, and how often it asks whether it is done. */
const PROVING_MS = 60_000;
const ASKS_MS = 1000;

/** What a page lends the search for where it may act. */
interface Seeking {
  /** The page's address, and a way to go to another in its place. */
  readonly here: () => string;
  readonly go: (to: string) => void;
  /** Follows `link` as a press on it would, the page staying where it is. */
  readonly follow: (link: string) => void;
  /** The time now, in milliseconds. */
  readonly now: () => number;
  /** Says `words` where the page says what it does. */
  readonly say: (words: string) => void;
  /** Takes the acts the page may ask now, each time it is told them. */
  readonly heard: (acts: ReadonlySet<string>) => void;
}

/**
 * What a page says, in its own words, while its browser is being proven,
 * once it is, and where it wasn't in time.
 */
interface ProvingWords {
  readonly proving: string;
  readonly proven: string;
  readonly unproven: string;
}

/**
 * Where the page at `here` goes to act, told the origin `acting` that may:
 * the same path, query and fragment there, marked as moved; or null where
 * it stays, which is where it was told none, is there already, has moved
 * once this load, or was told something that is no web origin.
 */
function movedTo(here: string, acting: string | null): string | null {
  if (acting === null || !URL.canParse(acting)) {
    return null;
  }
  const to = new URL(acting);
  const at = new URL(here);
  const web = to.protocol === "http:" || to.protocol === "https:";
  if (!web || to.origin === at.origin || at.searchParams.has(MOVED)) {
    return null;
  }
  at.searchParams.set(MOVED, "");
  return `${to.origin}${at.pathname}${at.search}${at.hash}`;
}

/** Follows `link` in the browser as a press on it would: the page stays for a link it hands on. */
function followed(link: string): void {
  const way = document.createElement("a");
  way.href = link;
  way.click();
}

/**
 * Asks the server what this page may ask of `feed`: it goes where it may
 * act, once, or stays and hands `seeking` the acts it may ask, or none;
 * and where only its browser bars it, has that proven, once, and asks
 * again, saying how that stands in `words`.
 */
function seekActs(
  feed: string,
  seeking: Seeking,
  words: ProvingWords,
  reaching: Reaching = {},
): void {
  // When the page gives up on its browser being proven; null until it asks for that.
  let until: number | null = null;
  const clock = reaching.clock ?? browserClock;
  const ask = (): void => offered(feed, hear, reaching);
  const hear = (heard: Offered): void => {
    const to = movedTo(seeking.here(), heard.acting);
    if (to !== null) {
      seeking.go(to);
      return;
    }
    seeking.heard(new Set(heard.acts));
    // Only the link the server is known to name is followed, and once a load.
    if (heard.prove !== PROVE) {
      if (until !== null) {
        seeking.say(words.proven);
      }
    } else if (until === null) {
      until = seeking.now() + PROVING_MS;
      seeking.say(words.proving);
      seeking.follow(PROVE);
      clock.later(ASKS_MS, ask);
    } else if (seeking.now() < until) {
      clock.later(ASKS_MS, ask);
    } else {
      seeking.say(words.unproven);
    }
  };
  ask();
}

export type { ProvingWords, Seeking };
export { ASKS_MS, followed, movedTo, PROVE, PROVING_MS, seekActs };

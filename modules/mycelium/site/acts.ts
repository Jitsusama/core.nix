// What Joel can do to a session from the cell the map opens: the acts the
// sites' server takes for one (modules/local-sites/src/act.rs), each
// with its word and its key, and which of them a cell is
// offered by how it stands, among those the server lets this page ask.
// Reckoned from the cell and that list alone, so it can be tried alone;
// acting.ts asks the server which and the node for one, and rows.ts
// draws them.

import type { Cell } from "./words.ts";

/** What the sites' server takes for a session (modules/local-sites/src/act.rs). */
type ActName = keyof typeof ACT_WORDS;

/**
 * A thing he can do to a session from the cell it opens: the act asked of
 * the node's feed for the session at `address`, the word for it, the key
 * that asks it, and whether it is asked only at a second press, as the
 * launcher asks what ends a session's turn or the session.
 */
interface Act {
  readonly act: ActName;
  readonly address: string;
  readonly words: string;
  readonly key: string;
  readonly twice: boolean;
}

/**
 * The word for each act on a session, the launcher's own for the same act
 * (modules/quickshell/launcher/words/agents.json), since one act has one
 * name wherever he meets it. The table of what Joel can do on each surface
 * reads these names too.
 */
const ACT_WORDS = {
  talk: "Talk",
  pause: "Pause",
  resume: "Resume",
  park: "Park",
  wake: "Wake",
  stop: "Stop",
  close: "Close",
} as const;

/** The key that asks each act: a paused cell's p resumes it, a parked one's z wakes it. */
const ACT_KEYS: Readonly<Record<ActName, string>> = {
  talk: "t",
  pause: "p",
  resume: "p",
  park: "z",
  wake: "z",
  stop: "x",
  close: "w",
};

/** The acts asked only at a second press, as the launcher asks them: what ends something. */
const TWICE: ReadonlySet<ActName> = new Set(["stop", "close"]);

/**
 * The acts the sites' server lets this page ask: none until it has said
 * (acting.ts), and none ever on a page it bars or of a feed that names
 * none, so a cell is offered only what a press on it could do.
 */
let may: ReadonlySet<string> = new Set();

/** Takes `acts` as those this page may ask from now on. */
function allow(acts: Iterable<string>): void {
  may = new Set(acts);
}

/**
 * What he can do to a session where it is, of what this page may ask.
 * One out of reach is offered nothing, since no steer reaches it; one
 * parked can be woken or closed, and has no turn to pause or stop; any
 * other can be paused, or resumed where it is paused, parked, stopped
 * and closed. Each can be talked to first but one that asks him, which
 * reads no talk while it asks: what it asks is answered, not talked over.
 */
function actsOf(cell: Cell): Act[] {
  if (cell.out !== undefined) {
    return [];
  }
  const hold: ActName = cell.paused === true ? "resume" : "pause";
  const steers: readonly ActName[] =
    cell.standing === "dormant" ? ["wake", "close"] : [hold, "park", "stop", "close"];
  const names: readonly ActName[] = cell.standing === "asks" ? steers : ["talk", ...steers];
  return names
    .filter((act) => may.has(act))
    .map((act) => ({
      act,
      address: cell.address,
      words: ACT_WORDS[act],
      key: ACT_KEYS[act],
      twice: TWICE.has(act),
    }));
}

export type { Act, ActName };
export { actsOf, allow };

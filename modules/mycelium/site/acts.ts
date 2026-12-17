// What Joel can do to a session from the cell the map opens: the acts the
// sites' server takes for one (modules/local-sites/src/act.rs), each
// with its word and its key, and which of them a cell is
// offered by how it stands, among those the server lets this page ask.
// A cell that asks him is offered its answers too, each choice a press.
// Reckoned from the cell and that list alone, so it can be tried alone;
// acting.ts asks the server which and the node for one, and rows.ts
// draws them.

import type { Picked } from "../../local-sites/kit/act.ts";
import { brief } from "./names.ts";
import type { Cell } from "./words.ts";

/** What the sites' server takes for a session (modules/local-sites/src/act.rs). */
type ActName = keyof typeof ACT_WORDS;

/**
 * The choice an answer picks: what the kit asks of it, what the cell calls
 * it, whole, which a first press says, and whether the cell's question
 * says more than the one line the map shows.
 */
type Pick = Picked & { readonly label: string; readonly more: boolean };

/** The acts that are a steer of their own name: every one but an answer, which picks a choice. */
type Steer = Exclude<ActName, "answer">;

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
  /** Of an answer: the choice it picks, by what the cell calls it, whole. */
  readonly picks?: Pick;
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
  answer: "Answer",
} as const;

/**
 * The key that asks each act: a paused cell's p resumes it, a parked one's
 * z wakes it. An answer's key is its choice's place, from 1.
 */
const ACT_KEYS: Readonly<Record<Steer, string>> = {
  talk: "t",
  pause: "p",
  resume: "p",
  park: "z",
  wake: "z",
  stop: "x",
  close: "w",
};

/** The acts asked only at a second press, as the launcher asks them: what ends something. */
const TWICE: ReadonlySet<Steer> = new Set(["stop", "close"]);

/** The most letters of a choice's label a press wears: a longer one is cut, and says so. */
const LABEL = 28;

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

/** Whether this page may ask `act` now. */
function allowed(act: ActName): boolean {
  return may.has(act);
}

/**
 * What he can do to a session where it is, of what this page may ask.
 * One out of reach is offered nothing, since no steer reaches it; one
 * parked can be woken or closed, and has no turn to pause or stop; any
 * other can be paused, or resumed where it is paused, parked, stopped
 * and closed. Each can be talked to first but one that asks him, which
 * reads no talk while it asks: what it asks is answered, not talked over,
 * and is offered its answers first.
 */
function actsOf(cell: Cell): Act[] {
  if (cell.out !== undefined) {
    return [];
  }
  const hold: Steer = cell.paused === true ? "resume" : "pause";
  const held: readonly Steer[] =
    cell.standing === "dormant" ? ["wake", "close"] : [hold, "park", "stop", "close"];
  const names: readonly Steer[] = cell.standing === "asks" ? held : ["talk", ...held];
  const steers = names
    .filter((act) => may.has(act))
    .map((act) => ({
      act,
      address: cell.address,
      words: ACT_WORDS[act],
      key: ACT_KEYS[act],
      twice: TWICE.has(act),
    }));
  return [...picksOf(cell), ...steers];
}

/**
 * The answers a cell that asks offers, each choice a press of its place's
 * digit, asked twice: a pick is his say and is not taken back. His own
 * words are no pick, and are answered in the launcher.
 */
function picksOf(cell: Cell): Act[] {
  const answers = cell.answers;
  if (answers === undefined || !may.has("answer")) {
    return [];
  }
  const { want, raised, more } = answers;
  return answers.choices.map(({ value, label }, place) => ({
    act: "answer",
    address: cell.address,
    words: brief(label, LABEL),
    key: String(place + 1),
    twice: true,
    picks: { want, raised, value, label, more },
  }));
}

export type { Act, ActName, Pick };
export { actsOf, allow, allowed };

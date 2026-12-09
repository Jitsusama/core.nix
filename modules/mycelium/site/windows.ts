// Whether anybody has a terminal on a cell. Its holder counts the
// terminals joined to it (`joined`) and says when the last left
// (`unjoined_since`), and the node says both on the cell's record, of a
// session held on another machine too. Joel, 9 December 2026: two
// sessions of his held elsewhere lost their windows, and nothing said
// which they were. What the map reads of the two words is decided here,
// apart from the drawing, so each case is proven without a browser
// (tests/windows.test.ts).
//
// A record that says no count is not known, never nobody there: a
// session no holder keeps, one whose holder started before it counted,
// and one held elsewhere that is out of reach say neither word.
//
// The count can't say whose terminal it was or why it left: an agent's
// own counts as Joel's does, and a window he shut himself reads as one
// that quit.

/** What a cell's record says of the terminals joined to it. */
export interface Counted {
  readonly joined?: unknown;
  readonly unjoined_since?: unknown;
  /** When the cell's session first started. */
  readonly since?: unknown;
}

/** What the map knows of the terminals joined to a cell. */
export interface Windows {
  /** How many its holder counts joined, an agent's own among them. */
  readonly joined: number;
  /** Since when none is joined, where none is and its record says when. */
  readonly since: string | null;
  /** That time as milliseconds, to order by; none where `since` is. */
  readonly at: number | null;
  /**
   * Whether one was joined and has left: none is joined since a time
   * later than the session's start.
   */
  readonly lost: boolean;
  /**
   * Whether none has been joined since it last started: none is
   * joined, and its record says no time one left, or a time no later
   * than the session's start. A hold nobody has joined says its
   * holder's start as that time, which is no later than the session's
   * own unless the session was taken up again under a new holder. So
   * the many that run with no terminal by design are never told as
   * having lost one, save a session taken up again and not joined
   * since, which reads as lost whether or not it had a window before:
   * its start is its first, and the two words can't tell the two
   * apart. Neither this nor `lost` where none is joined and a time
   * the map can't read is said: whether one has been is then not
   * known.
   */
  readonly never: boolean;
}

/** A time as milliseconds, or none where the word is no time. */
const timeOf = (word: unknown): number | null => {
  const at = typeof word === "string" ? Date.parse(word) : Number.NaN;
  return Number.isFinite(at) ? at : null;
};

/**
 * What a cell's record says of the terminals joined to it, or none
 * where it says no count the map can read: left out, or a newer node's
 * word of another kind.
 */
export function windowsOf(cell: Counted): Windows | null {
  const { joined } = cell;
  if (typeof joined !== "number" || !Number.isInteger(joined) || joined < 0) {
    return null;
  }
  if (joined > 0) {
    return { joined, since: null, at: null, lost: false, never: false };
  }
  const said = cell.unjoined_since;
  const left = timeOf(said);
  const started = timeOf(cell.since);
  const both = left !== null && started !== null;
  return {
    joined,
    since: left === null ? null : (said as string),
    at: left,
    lost: both && left > started,
    never: said === undefined || said === null || (both && left <= started),
  };
}

/** Orders two cells that lost their windows: the one whose last left latest goes first. */
export const latestLeftFirst = (a: Windows, b: Windows): number => (b.at ?? 0) - (a.at ?? 0);

/** What a cell's drawer says of its terminals, as `when` says a time. */
export function windowWords(windows: Windows | null, when: (iso: string) => string): string {
  if (windows === null) {
    return "not known: its record says no count";
  }
  if (windows.joined > 0) {
    return windows.joined === 1 ? "one terminal joined" : `${windows.joined} terminals joined`;
  }
  if (windows.lost && windows.since !== null) {
    return `none joined since its last left, ${when(windows.since)}`;
  }
  if (windows.never) {
    return "none joined, and none has been since it last started";
  }
  return "none joined; whether one has been is not known";
}

// New work Joel starts from the map, said as the link the desktop hands the
// launcher (modules/quickshell/mycelium-link): `mycelium:sprout` opens Start
// New Work with his words filled in, from the cell it is started from
// where one is open. The node's feed names no act that starts work, so the
// map can't ask it to sprout; the launcher's own Return, pressed by him, is
// what starts anything, as it is when he types there himself. What follows
// shapes only the links this page writes: any page can write one, so
// mycelium-link and the launcher hold their own bounds on what a link may
// carry.

// A cell's address, as mycelium-link lets one through: 1 to 12 capitals
// and digits.
const ADDRESS = /^[A-Z0-9]{1,12}$/u;
// Any run of spaces, tabs or line breaks, which a line of words reads as
// one: Unicode's White_Space, as Rust's `char::is_whitespace` splits
// plain.rs's words, so U+0085 parts words and U+FEFF is left out below.
const GAPS = /\p{White_Space}+/u;
// What mycelium-link leaves out of words, as its plain.rs does: control and
// format characters, what else draws nothing, and the braille blank.
const UNSEEN = /[\p{Cc}\p{Cf}\p{Default_Ignorable_Code_Point}\u2800]/gu;

/**
 * The most letters new work's line takes: a few paragraphs, ample for a
 * task said in words, and well short of what a link can carry, since every
 * other part of a mycelium link is bounded too.
 */
export const LONGEST_WORDS = 1000;

/** Whether `from` is a cell's address as mycelium-link lets one through. */
export const isAddress = (from: string | null): from is string =>
  from !== null && ADDRESS.test(from);

/** Words last handed on, and the cell they went from. */
export interface Kept {
  readonly words: string;
  readonly from: string | null;
}

/** What the line is asked to offer as it opens, or as words are typed on it. */
export interface Asked {
  /** The cell asked from: the one open now. */
  readonly from: string | null;
  /** The words kept to send again, or null. */
  readonly kept: Kept | null;
  /** The words on the line now. */
  readonly typed: string;
}

/** The cell the line offers, and whether it is the kept words'. */
export interface Offer {
  readonly from: string | null;
  readonly kept: boolean;
}

/**
 * What the line offers, `stands` saying whether a cell is still on the
 * map. Kept words come back from the cell they went from while it is still
 * on the map, else from the one open now. Words typed over the kept ones
 * offer afresh: the cell open now, where it is one a link can name and the
 * map still holds.
 */
export const offered = (asked: Asked, stands: (address: string) => boolean): Offer => {
  const { kept } = asked;
  const fresh = isAddress(asked.from) && stands(asked.from) ? asked.from : null;
  if (kept !== null && asked.typed === kept.words) {
    return { from: kept.from === null || stands(kept.from) ? kept.from : fresh, kept: true };
  }
  return { from: fresh, kept: false };
};

/**
 * The words as one line, spaces between them, or "" when there are none,
 * with what the launcher leaves out left out here too, so words it would
 * refuse as empty are never said as sent, and cut at LONGEST_WORDS as the
 * line's own field is. A half of a pair of
 * UTF-16 halves left alone, pasted or by the cut, becomes the replacement
 * character, since encoding it as a link would throw.
 */
export const sproutWords = (typed: string): string =>
  typed
    .split(GAPS)
    .map((word) => word.replace(UNSEEN, ""))
    .filter((word) => word !== "")
    .join(" ")
    .slice(0, LONGEST_WORDS)
    .trimEnd()
    .toWellFormed();

/** What the map says when asked to start work with no words. */
export const NO_WORDS = "Say what the new work is first; the Launcher needs its words.";

/**
 * The link that hands the launcher new work: its words, percent-encoded,
 * and the cell it comes from when `from` is an address, or null when no
 * words were typed, since Start New Work opened empty asks nothing of it.
 * An address that isn't one is left out rather than sent for the launcher
 * to refuse, so the work still starts, from nowhere.
 */
export const sproutLink = (typed: string, from: string | null): string | null => {
  const words = sproutWords(typed);
  if (words === "") {
    return null;
  }
  const link = `mycelium:sprout?words=${encodeURIComponent(words)}`;
  return isAddress(from) ? `${link}&from=${from}` : link;
};

/**
 * What Return on the line comes to: no link can be given, and why; or the
 * link that hands the words on, with what to keep to send again.
 */
export type Returned =
  | { readonly kind: "refused"; readonly why: string }
  | { readonly kind: "link"; readonly href: string; readonly kept: Kept };

/**
 * What Return does with `typed` from `from`, already left out where its
 * tick is cleared: why no link can be given, so the map says it rather
 * than hand on nothing; else the link, keeping the words as typed, since
 * offered brings them back only while the line reads so.
 */
export const returned = (typed: string, from: string | null): Returned => {
  const href = sproutLink(typed, from);
  return href === null
    ? { kind: "refused", why: NO_WORDS }
    : { kind: "link", href, kept: { words: typed, from } };
};

/**
 * What the map says once it has sent the work on, `from` its cell's name.
 * A page can't know whether the launcher opened, and mycelium-link lets go
 * of a link that follows another within a few seconds, so it says how to
 * send the words again. Said in few words, since the foot says it after
 * its counts and never cuts what it says.
 */
export const handedWords = (from: string | null): string =>
  `Sent to the Launcher${from === null ? "" : `, from ${from}`}; Return there starts it. ` +
  "If it didn't open, wait a moment, then s brings the words back.";

/** What the map says once the line holds as many letters as it takes. */
export const FULL_WORDS = `The line holds ${LONGEST_WORDS} letters; any past that were left off.`;

// What each cell is called on the map, and the group a cell in no network
// gathers in, decided from the cell's record apart from the drawing
// (view.js), so each can be tried on its own.

/** Words that never end a cut, since each leads into what was cut off. */
const SMALL: ReadonlySet<string> = new Set([
  "a",
  "an",
  "and",
  "as",
  "at",
  "by",
  "for",
  "from",
  "in",
  "into",
  "of",
  "on",
  "or",
  "the",
  "to",
  "with",
]);

/** How many characters of a title a cell's short name keeps. */
const NAME_ROOM = 26;

/** A window's title cut short, with an ellipsis written as three stops. */
const CUT_SHORT = /\u2026|\.\.\./u;
const CUT_SHORT_EVERY = /\u2026|\.\.\./gu;

/** What splits a title into words, and the stop a cut never ends on. */
const SPACES = /\s+/u;
const TRAILING_STOP = /[:,;]$/u;

/**
 * What a window's title is split by, and the fewest parts one has when it
 * names the session between the program and the folder ("π - name - dir").
 */
const WINDOW_SPLIT = " - ";
const WINDOW_NAMED = 3;

/**
 * Words of `text` up to `room` characters, cut at a whole word and never
 * ending on a small one.
 */
const cut = (text: string, room: number): string => {
  const kept: string[] = [];
  let length = 0;
  for (const word of text.split(SPACES)) {
    if (length + word.length > room && kept.length > 0) {
      break;
    }
    kept.push(word);
    length += word.length + 1;
  }
  while (kept.length > 1 && SMALL.has((kept.at(-1) ?? "").toLowerCase())) {
    kept.pop();
  }
  return kept.join(" ").replace(TRAILING_STOP, "");
};

/** What a cell's short name was read from. */
type NamedFrom = "window" | "purpose" | "place";

/** A cell's short name, and what it was read from. */
interface Name {
  readonly short: string;
  readonly from: NamedFrom;
}

/** A cell as the drawing holds it, of what its name is read from. */
interface Nameable {
  readonly window?: string | null | undefined;
  readonly purpose?: string | null | undefined;
  readonly machine?: string | null | undefined;
}

/**
 * A session's short name: the one its window goes by ("Git upkeep" of
 * "π - Git upkeep - kestrel"), else its project's title cut short where
 * the window's own was cut mid-word. A cell that has said nothing of itself
 * yet goes by where it runs, never by its code.
 */
const nameOf = (cell: Nameable): Name => {
  const parts = (cell.window ?? "").split(WINDOW_SPLIT);
  const middle = parts.length >= WINDOW_NAMED ? parts.slice(1, -1).join(WINDOW_SPLIT) : "";
  if (middle && !CUT_SHORT.test(middle)) {
    return { short: middle, from: "window" };
  }
  if (cell.purpose) {
    return { short: cut(cell.purpose, NAME_ROOM), from: "purpose" };
  }
  const kept = middle.replace(CUT_SHORT_EVERY, "").trim();
  return kept
    ? { short: kept, from: "window" }
    : { short: `Unnamed cell on ${cell.machine || "no machine"}`, from: "place" };
};

/** The name of the page's own group of cells in no network. */
const ALONE = "Working alone";

/** A group of cells in no network, as the drawing gathers them. */
interface Gathering {
  readonly key: string;
  readonly name: string;
  readonly carries: string;
}

/** The group a cell in no network gathers in, by the machine it runs on. */
const gatheringOf = (cell: { readonly machine?: string | null | undefined }): Gathering => {
  const on = cell.machine || "";
  return {
    key: on ? `#loose.${on}` : "#loose",
    name: on ? `${ALONE} on ${on}` : ALONE,
    carries: "cells that work alone, in no network",
  };
};

export type { Gathering, Name, NamedFrom };
export { ALONE, cut, gatheringOf, nameOf, SMALL };

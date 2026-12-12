// What the cells spent today, as the outline's Spent Today row opens it: the
// cells in spend order, what each says it spent, how many of them the row
// lists, and what the cells past its end spent between them. The sums are
// the sessions' own, as words.ts reads them.

import { AT_LIST, type Cell, money, plural, spentBy, spentOf } from "./words.ts";

/** How many cells the row lists before it counts the rest. */
export const SPEND_SHOWN = 10;

// The order is kept per list, and each reading brings new lists.
const BY_SPEND = new WeakMap<readonly Cell[], readonly Cell[]>();

/** The cells that spent anything today, the most first. */
export const bySpend = (cells: readonly Cell[]): readonly Cell[] => {
  let ordered = BY_SPEND.get(cells);
  if (ordered === undefined) {
    ordered = cells.filter((s) => spentBy(s) > 0).sort((a, b) => spentBy(b) - spentBy(a));
    BY_SPEND.set(cells, ordered);
  }
  return ordered;
};

/** A list cut where the row stops listing: those it shows, and the rest it counts. */
export const shownAndRest = <T>(rows: readonly T[]): readonly [readonly T[], readonly T[]] => [
  rows.slice(0, SPEND_SHOWN),
  rows.slice(SPEND_SHOWN),
];

/** What one cell spent, and in how many turns where its session says. */
export const cellSpendWords = (s: Cell): string => {
  const turns = s.usage?.turns_today;
  return [money(spentBy(s)), turns === null || turns === undefined ? "" : plural(turns, "turn")]
    .filter(Boolean)
    .join(", ");
};

/**
 * What the cells past the list's end spent between them, or nothing where
 * none are: a sentence read below the rows, so it says what its sum is.
 */
export const restWords = (rest: readonly Cell[]): string =>
  rest.length === 0
    ? ""
    : `${plural(rest.length, "more cell")} spent ${money(spentOf(rest))} ${AT_LIST} between them.`;

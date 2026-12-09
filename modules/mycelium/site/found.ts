// Who a cell's node found asking for it (`asked_by`, lineage.ts) lays
// out nothing, so the map draws it as a line of its own where one says
// something its made lines don't. Which cells that joins is decided
// here, apart from the drawing, so each case is proven without a
// browser (tests/found.test.ts).

/** What a cell stands by, and how: made by it, split from it, or talking with it. */
export interface Stood {
  readonly from: string;
  readonly by: string;
}

/**
 * The found askings the map joins by a line, each as the cell and the
 * one found asking for it, in the order told. A line is drawn where
 * both cells are drawn and the cell doesn't already hang from that one
 * on a made line, a split's among them, which would say the same twice.
 * A cell standing by that one through talk alone is joined, since talk
 * says nothing of who asked.
 */
export function joinedOf(
  found: Iterable<readonly [string, string]>,
  stemOf: (cell: string) => Stood | null | undefined,
  drawn: (cell: string) => boolean,
): [string, string][] {
  const joined: [string, string][] = [];
  for (const [cell, by] of found) {
    const stem = stemOf(cell);
    const hangs = stem?.from === by && stem.by !== "talks";
    if (drawn(cell) && drawn(by) && !hangs) {
      joined.push([cell, by]);
    }
  }
  return joined;
}

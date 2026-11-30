// Which ties a network of ties draws between its cells, apart from the
// records they come from (model.ts), so the map can hold thousands of
// cells: each reading indexes its ties by cell once, and each network then
// reads only its own cells' ties.

/** A tie as this reads one: its two ends and how strong it is now. */
interface Ranked {
  readonly ends: readonly [string, string];
  readonly strength: number;
}

/**
 * The most ties the map draws from a cell of a network of ties, past one
 * each for cells they'd leave out. The node caps none, and many cells all
 * talking hold a tie each pair, so the strongest say whom a cell works with.
 */
const TIES_PER_CELL = 8;

/**
 * Which of `ties`, the strongest first, join two of `cells`, each cell
 * by its TIES_PER_CELL strongest at most: a tie is drawn only while both
 * its ends have room, so no cell's lines crowd out its network's. A cell
 * that cap leaves with none keeps its strongest tie in the network, past
 * the other end's cap, so a spoke of a busy hub still reads as in it.
 */
function tiesWithin(cells: ReadonlySet<string>, ties: TiesByCell): [string, string][] {
  const joined: [string, string][] = [];
  const held = new Map<string, number>();
  const room = (cell: string): boolean => (held.get(cell) ?? 0) < TIES_PER_CELL;
  const inside = [...new Set([...cells].flatMap((cell) => ties.byCell.get(cell) ?? []))]
    .sort((one, other) => one - other)
    .flatMap((at) => ties.all[at] ?? [])
    .map(({ ends }) => ends)
    .filter(([a, b]) => cells.has(a) && cells.has(b));
  const take = (may: (one: string, other: string) => boolean): void => {
    for (const [one, other] of inside) {
      if (may(one, other)) {
        joined.push([one, other]);
        held.set(one, (held.get(one) ?? 0) + 1);
        held.set(other, (held.get(other) ?? 0) + 1);
      }
    }
  };
  take((one, other) => room(one) && room(other));
  take((one, other) => !(held.has(one) && held.has(other)));
  return joined;
}

/** The ties, the strongest first, and where each cell's stand among them. */
interface TiesByCell {
  readonly all: readonly Ranked[];
  readonly byCell: ReadonlyMap<string, readonly number[]>;
}

/**
 * `ties` indexed by cell, once a reading, so each network reads only its
 * own cells' ties rather than every tie the node sends, which with
 * thousands of cells would be read once for each network of them.
 */
function tiesByCell(all: readonly Ranked[]): TiesByCell {
  const byCell = new Map<string, number[]>();
  for (const [at, { ends }] of all.entries()) {
    for (const end of ends) {
      const its = byCell.get(end) ?? [];
      its.push(at);
      byCell.set(end, its);
    }
  }
  return { all, byCell };
}
export type { TiesByCell };
export { tiesByCell, tiesWithin };

// Who made each cell, as far as the node knows it: the cell whose ask
// started it, from the book of starts kept by the node that started it; the
// cell its own record says asked for it; and the cell its purpose split
// from. Each cell's own record says the first two on every machine, since
// links carry it; a node too old to say them there says a start only in its
// forages (the node's `forage` kind), which never cross a link, so only this
// machine's cells are known that way, as what each split from is. The map
// draws one gold line for each, and lays nothing out by it.

import { type Fields, type Held, object, text } from "../../local-sites/kit/records.ts";

/**
 * A cell and the cell that made it, or that its purpose split from. One
 * `asked` is a making by word alone: the cell its start said asked for
 * it, which the node keeps as said and proves nothing of.
 */
interface Made {
  readonly cell: string;
  readonly by: string;
  readonly split?: true;
  readonly asked?: true;
}

/**
 * Whether `copy` of a cell stands over `had`, the copy held so far, when
 * two machines list one cell while it moves between them: only a copy
 * started strictly later does, a start not said as words reading as none,
 * so of two started alike the copy told first stands. Only oneCopyEach
 * asks it, so that nothing else can choose a copy by a rule of its own.
 */
function isLaterCopy(copy: Fields, had: Fields): boolean {
  return (text(copy, "since") ?? "") > (text(had, "since") ?? "");
}

/**
 * Each cell of `cells` once, by name, in the order each name was first
 * told: of two copies, the one that stands by isLaterCopy, since it is one
 * cell under one address. A record with no name is no cell. The drawing,
 * its reach and its makers all take a cell's copy from here, so none can
 * say a copy another doesn't.
 */
function oneCopyEach<Cell extends Fields>(cells: readonly Cell[]): Cell[] {
  const once = new Map<string, Cell>();
  for (const cell of cells) {
    const name = text(cell, "name");
    const had = name ? once.get(name) : undefined;
    if (name && (had === undefined || isLaterCopy(cell, had))) {
      once.set(name, cell);
    }
  }
  return [...once.values()];
}

/** Where the node's book says a start was read, which alone names the cell whose hand started it. */
const BOOK = "book";

/**
 * The name the cell an address says is drawn under among `cells`: the
 * cell of exactly that name, else, since the node says an address in
 * capitals and a cell's name as written, the first told whose name is
 * the same but for its case, and none where no record here is of it.
 */
function drawnAs(cells: readonly Fields[]): (address: string | undefined) => string | undefined {
  const drawn = new Set<string>();
  const folded = new Map<string, string>();
  for (const record of cells) {
    const name = text(record, "name");
    if (name) {
      drawn.add(name);
    }
    if (name && !folded.has(name.toUpperCase())) {
      folded.set(name.toUpperCase(), name);
    }
  }
  return (address) =>
    address === undefined || drawn.has(address) ? address : folded.get(address.toUpperCase());
}

/**
 * The cell each cell's record says asked for it, its `made_by`, by the
 * name that cell is drawn under: the cell of exactly that name, else,
 * since the node says the asker's address in capitals and a cell's name
 * as written, the first told whose name is the same but for its case.
 * One said to be asked for by a person, by itself or by a cell no record
 * here is of names nobody, as does anything but the shape the node says.
 */
function askedOf(cells: readonly Fields[]): Map<string, string> {
  const named = drawnAs(cells);
  const by = new Map<string, string>();
  for (const record of cells) {
    const cell = text(record, "name");
    const asker = named(text(object(record, "made_by") ?? {}, "cell"));
    if (cell && asker && asker !== cell) {
      by.set(cell, asker);
    }
  }
  return by;
}

/** What each cell with a forage here says it split from, in its own split_from alone. */
function saidSplitFrom(forages: Held | undefined): Map<string, string> {
  const from = new Map<string, string>();
  for (const record of forages?.all() ?? []) {
    const cell = text(record, "cell");
    const own = text(object(record, "lineage") ?? {}, "split_from");
    if (cell && own && own !== cell && !from.has(cell)) {
      from.set(cell, own);
    }
  }
  return from;
}

/**
 * The cell that made each cell, as far as the node knows it: the one its
 * book says started it, read off the cell's own record, else its
 * forage's; then the one the cell's record says asked for it, where that
 * names another cell drawn than its starter; and the cell its purpose
 * split from. The node says a starter and an asker apart because a cell
 * that starts cells for others is the hand of each and the maker of
 * none. An asking is a word a start carried, which the node keeps and
 * proves nothing of, so it is said `asked` and the page says it as that;
 * where the book names the same cell it is said once, as the book's. A
 * cell asked for by a person draws to no cell. A starter read from a
 * cell's presence is left out, since that names the orchestrator its quest
 * hangs under, which made nothing. So is a starter a node says without
 * saying where it read it, as an older node does. A split naming the cell
 * that started it or asked for it is said once, as that. `cells` are the
 * records the map draws as cells, and only a making of one of them is
 * said; its maker may have ended, and is then drawn as a husk. A split is
 * not the node's own knowledge as a start in its book is: it is what a
 * cell's presence says it split from, so the page says it as the cell's
 * word. Only the cell's own word makes it one here: what another cell
 * says it split into moves nothing, or a cell could draw to its side
 * every cell the book names no maker for.
 */
function madeOf(cells: readonly Fields[], forages: Held | undefined): Made[] {
  const by = new Map<string, string>();
  const say = (cell: string | undefined, maker: string | undefined, from: unknown): void => {
    if (cell && maker && maker !== cell && from === BOOK && !by.has(cell)) {
      by.set(cell, maker);
    }
  };
  const once = oneCopyEach(cells);
  for (const record of once) {
    say(text(record, "name"), text(record, "started_by"), record["started_by_from"]);
  }
  for (const record of forages?.all() ?? []) {
    const lineage = object(record, "lineage") ?? {};
    say(text(record, "cell"), text(lineage, "started_by"), lineage["started_by_from"]);
  }
  // Only of a cell drawn: a forage can outlast its cell, and a making
  // counted of a cell the map doesn't draw would be one it can't show.
  const drawn = new Set(once.map((record) => text(record, "name")));
  const asked = askedOf(once);
  const askings = [...asked].filter(([cell, asker]) => by.get(cell) !== asker);
  const said = [...saidSplitFrom(forages)].map(([cell, from]) => ({ cell, from }));
  const split = said.filter(
    (each) => by.get(each.cell) !== each.from && asked.get(each.cell) !== each.from,
  );
  return [
    ...[...by].map(([cell, maker]) => ({ cell, by: maker })),
    ...askings.map(([cell, asker]) => ({ cell, by: asker, asked: true as const })),
    ...split.map((each) => ({ cell: each.cell, by: each.from, split: true as const })),
  ].filter((each) => drawn.has(each.cell));
}

export type { Made };
export { isLaterCopy, madeOf, oneCopyEach };

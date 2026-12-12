// The outline drawn: the hold as its first row, each row past its line
// after it, the classes held to no line after those, as rows or behind a
// fold of their own, the rows inside their lines folded into one row that
// opens at the same level, and the drive last; each row its drawing on the
// page's one left edge, its name, one phrase and one figure, and under a
// row on the open path what it holds (inside.ts). Which rows there are and what
// each says is outline.ts's, the drawings marks.ts's. The cursor is never
// in the markup: the kit's outline.ts marks it on the rows drawn, so moving
// it draws nothing. Beside the outline, what stands under it of a disk the rows
// alone would misreport: one not judged, not counted, or with classes told
// no name.

import { type Log, logOf } from "./drive.ts";
import { escaped } from "./hold.ts";
import { type Context, classInside, driveInside, holdInside, storeInside } from "./inside.ts";
import { crate, driveMark, hullMark, LINK, LOOK, STOWED, small } from "./marks.ts";
import { type Account, type Cargo, pastALine } from "./model.ts";
import {
  DRIVE,
  driveLife,
  driveSaid,
  foldedHolds,
  foldedSaid,
  type Group,
  HOLD,
  holdSaid,
  largestOf,
  listedOf,
  moreSaid,
  type Phrase,
  RESTS,
  type Shown,
  STORE,
  UNHELD,
  WITHIN,
} from "./outline.ts";
import {
  addressOf,
  capital,
  counted,
  inWords,
  missedSaid,
  share,
  size,
  standingSaid,
} from "./words.ts";

/** Where the count's own words are, which the daemon leaves out for the paths in them. */
const COMMAND = "<code>disk-guard account</code> in a terminal";

/** What a row is, for `node` to draw. */
interface Row {
  readonly id: string;
  readonly classes: string;
  /** Its drawing, its name, its phrase and its figure, as markup. */
  readonly cells: string;
  /** What it holds once open; a fold holds nothing, and opens the rows that follow it. */
  readonly inside?: (deepest: boolean) => string;
}

/** A row's four cells: its drawing, its name, its phrase and its figure. */
interface Cells {
  readonly mark: string;
  /** Its name, already markup. */
  readonly name: string;
  readonly says: Phrase;
  readonly figure: string;
}

/** A row's cells as markup, what asks in gold after the diamond and apart from the rest. */
function cellsOf(cells: Cells): string {
  const { asks, rest } = cells.says;
  const said = [
    escaped(rest),
    asks === "" ? "" : `<span class="asks">${LOOK}${escaped(asks)}</span>`,
  ]
    .filter(Boolean)
    .join(" · ");
  return `<span class="sap">${cells.mark}</span><span class="name">${cells.name}</span><span class="says">${said}</span><span class="when">${escaped(cells.figure)}</span>`;
}

/** One row of the outline, and under it what it holds when it's on the open path. */
function node(row: Row, { path, unfolded }: Shown): string {
  const folds = row.inside === undefined;
  const open = folds ? unfolded.has(row.id) : path.includes(row.id);
  const deepest = path.at(-1) === row.id;
  const classes = `node ${row.classes}${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  const held =
    open && row.inside !== undefined
      ? `<div class="in" role="group">${row.inside(deepest)}</div>`
      : "";
  return `<div class="${classes}" role="treeitem" data-id="${escaped(row.id)}" aria-level="1" aria-expanded="${open}" aria-selected="false"><button type="button" class="line" tabindex="-1">${row.cells}</button>${held}</div>`;
}

/** The hold: the hull as full as the disk is, how it stands to Joel's line, and what it holds. */
function holdNode(account: Account, shown: Shown, context: Context): string {
  return node(
    {
      id: HOLD,
      classes: "hold",
      cells: cellsOf({
        mark: hullMark(account),
        name: "The hold",
        says: holdSaid(account),
        figure: size(account.used),
      }),
      inside: (deepest) => holdInside(account, deepest, context),
    },
    shown,
  );
}

/**
 * One class, or one of the three lines beside them: past a line, its crate with what is
 * past in gold and its phrase in gold too; past none, a row a size smaller whose small
 * crate is filled as far as its line, or is its cargo alone where it is held to none.
 */
function cargoNode(row: Cargo, account: Account, shown: Shown, context: Context): string {
  const past = pastALine(row);
  const said = standingSaid(row, account.unjudged);
  return node(
    {
      id: row.key,
      classes: past ? "cargo" : "cargo resting",
      cells: cellsOf({
        mark: past ? crate(row, largestOf(account)) : small(row),
        name: `<span translate="no">${escaped(row.name)}</span>`,
        says: past ? { asks: said, rest: "" } : { asks: "", rest: said },
        figure: size(row.holds),
      }),
      inside: () => classInside(row, account, context.now),
    },
    shown,
  );
}

/**
 * What each fold of rows is called, by the one thing true of every class behind it: within
 * the line it is held to, held to none, or, where the lines went unread, not judged, since
 * its classes are then held to lines the page couldn't read and none is said to have none.
 * No row judged against no line stands behind a name that judges it.
 */
const CALLED = {
  within: "Within their lines",
  unheld: "Held to no line",
  unjudged: "Not judged",
} as const;

/** The row of the fold named `id`, standing for `rows`, by the name `called`. */
function foldNode(id: string, called: string, rows: readonly Cargo[], shown: Shown): string {
  return node(
    {
      id,
      classes: "fold group",
      cells: cellsOf({
        mark: STOWED,
        name: called,
        says: { asks: "", rest: foldedSaid(rows) },
        figure: size(foldedHolds(rows)),
      }),
    },
    shown,
  );
}

/** The second fold named `id`, standing for the rows of a fold past the nine listed. */
function moreNode(id: string, said: string, shown: Shown): string {
  return node(
    {
      id,
      classes: "fold more resting",
      cells: `<span class="sap"></span><span class="rest">${escaped(said)}</span>`,
    },
    shown,
  );
}

/**
 * A group of rows past no line: each a row of its own where it doesn't fold, and else the
 * row of the fold `fold` names, with those it lists after it once it is open and the rest
 * behind its second fold.
 */
function groupNodes(
  group: Group,
  fold: { readonly id: string; readonly called: string },
  shown: Shown,
  cargo: (row: Cargo) => string,
): readonly string[] {
  if (!group.folds) {
    return group.listed.map(cargo);
  }
  const rest = RESTS.get(fold.id) ?? "";
  const more = group.more > 0 ? moreNode(rest, moreSaid(group), shown) : "";
  const open = shown.unfolded.has(fold.id) ? [...group.listed.map(cargo), more] : [];
  return [foldNode(fold.id, fold.called, group.rows, shown), ...open];
}

/** What keeps the Nix store, as a row of its own where no class opens on it. */
function storeNode(account: Account, shown: Shown, context: Context): string {
  const { store } = account;
  if (store === null) {
    return "";
  }
  return node(
    {
      id: STORE,
      classes: "store resting",
      cells: cellsOf({
        mark: LINK,
        name: "The Nix store",
        says: { asks: "", rest: `${counted(store.paths)} paths, unpacked` },
        figure: size(store.bytes),
      }),
      inside: () => storeInside(store, context.now),
    },
    shown,
  );
}

/** The drive, or the drives: what was written a day, how worn, and what was written in all. */
function driveNode(log: Log, shown: Shown): string {
  const life = driveLife(log);
  const [first] = log.drives;
  return node(
    {
      id: DRIVE,
      classes: "drive",
      cells: cellsOf({
        mark: driveMark(first?.worn?.usedPercent ?? null),
        name: log.drives.length > 1 ? "The drives" : "The drive",
        says: { asks: "", rest: driveSaid(log) },
        figure: life === undefined ? "" : size(life),
      }),
      inside: () => driveInside(log),
    },
    shown,
  );
}

/**
 * The outline of `account`: the hold, the rows past a line, the rows held to no line as
 * they are or, where more than a few classes are among them, behind their fold, the rows
 * inside their lines behind theirs or, where no class is among them, as they are, what
 * keeps the Nix store where no class opens on it, and the drive where a day of its writes
 * is kept. No row is read as one a fold has opened to: the rows held to no line come
 * before the fold of those within theirs, and where no class is within a line, so that
 * fold is none, the lines held to one come before the rows or the fold of those held to
 * none.
 */
function outline(account: Account, shown: Shown, context: Context): string {
  const listed = listedOf(account, shown);
  const cargo = (row: Cargo): string => cargoNode(row, account, shown, context);
  const log = logOf(account.days, context.now);
  const unheld = account.unjudged ? CALLED.unjudged : CALLED.unheld;
  const loose = groupNodes(listed.unheld, { id: UNHELD, called: unheld }, shown, cargo);
  const within = groupNodes(listed.within, { id: WITHIN, called: CALLED.within }, shown, cargo);
  return [
    holdNode(account, shown, context),
    ...listed.past.map(cargo),
    ...(listed.within.folds ? [...loose, ...within] : [...within, ...loose]),
    listed.store ? storeNode(account, shown, context) : "",
    log === undefined ? "" : driveNode(log, shown),
  ].join("");
}

/**
 * That the classes can't be judged or aren't counted, or nothing. Why budgets went
 * unread is the command's to say: it opens on a file's path, which the daemon never
 * tells.
 */
function unjudgedSaid(account: Account): string {
  if (account.unjudged) {
    return `What this machine holds the disk to couldn't be read, so nothing here is judged against it. ${COMMAND} says why.`;
  }
  if (account.countedAt !== null) {
    return "";
  }
  // The guard counts a Btrfs disk and no other, so no other is told a count is to come.
  return account.btrfs
    ? "The guard hasn't counted this disk's classes yet. It counts a Btrfs disk by night, once its machine declares classes."
    : "The guard counts the classes of a Btrfs disk, and this disk isn't one, so its use isn't divided by class.";
}

/**
 * That classes are told with no name, and budgets with them, said once for them all, or
 * nothing where each has its name. The daemon tells a word holding a slash as nothing,
 * lest a path stand under a word's name, so a class named with one is a row called by
 * the page's words, the budget on it is matched to no row, and the command names both.
 */
function unnamedSaid(account: Account): string {
  const { classes, budgets } = account.unnamed;
  if (classes === 0 && budgets === 0) {
    return "";
  }
  const lines = `${inWords(budgets)} budget${budgets === 1 ? "" : "s"}`;
  const one = classes === 1;
  if (classes === 0) {
    // A budget alone, where its class says no size and so is no row.
    return `${capital(lines)} ${budgets === 1 ? "is" : "are"} told with no class, because the class's name holds a slash. ${COMMAND} names ${budgets === 1 ? "it" : "them"}.`;
  }
  const told = `${capital(inWords(classes))} ${one ? "class is" : "classes are"} told with no name, because ${one ? "its name holds" : "their names hold"} a slash`;
  const held =
    budgets === 0
      ? ""
      : `, and ${lines} with ${one ? "it" : "them"}, so ${one ? "it is" : "they are"} judged against no line`;
  return `${told}${held}. ${COMMAND} names ${one ? "it" : "them"}.`;
}

/**
 * What stands under the outline, or nothing: that the classes can't be judged or aren't
 * counted, that their count has missed a night, that some are told with no name, and that
 * no day of the drive's writes is kept yet, which is why no row is the drive's.
 */
function caveatOf(account: Account, now: number): string {
  const undrawn =
    logOf(account.days, now) === undefined
      ? "The guard keeps each day's writes here once it has run a day."
      : "";
  return [unjudgedSaid(account), missedSaid(account.countedAt, now), unnamedSaid(account), undrawn]
    .filter((said) => said !== "")
    .join(" ");
}

/**
 * The disks as places to go, each its mount, how full it is and the digit that shows it,
 * the one `shown` marked as where the reader is. A mount is its owner's words, so each is
 * isolated: whatever direction its letters set ends where the mount ends.
 */
function placesOf(accounts: readonly Account[], shown: Account | undefined): string {
  return accounts
    .map((each, at) => {
      const here = each === shown ? ' aria-current="page"' : "";
      const full = share(each.used, each.size);
      return `<a href="${addressOf(each.mount)}"${here}><bdi><code>${escaped(each.mount)}</code></bdi> <span class="figure">${full}</span> <kbd>${at + 1}</kbd></a>`;
    })
    .join("");
}

export { caveatOf, outline, placesOf };

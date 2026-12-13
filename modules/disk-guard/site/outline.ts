// What the outline lists of a disk, before anything is drawn: the hold
// first; then each row past its line, the furthest past first, and after
// them each row that is past none with a folder past the line its folders
// are held to; then the classes held to no line, which are within none, as
// rows of their own where they are few and behind a fold of their own past
// that; then the rows inside their lines, folded into one row where a
// class is among them, the largest first and nine listed before the rest
// fold again; then what keeps the Nix store, where no class is the store's
// to open on it; and the drive last. And what each of those rows says before
// it's opened, and the name each is known by, so the cursor and what's
// open find it again in the next drawing. Nothing here touches the page,
// so every case is tried in Node (tests/outline.test.ts).

import { folded } from "../../local-sites/kit/fold.ts";
import type { Drive, Log } from "./drive.ts";
import { type Account, atLine, type Cargo, overOf, pastALine } from "./model.ts";
import { counted, keptDay, setPoint, share, size } from "./words.ts";

/** The names the rows that are no class are known by. */
const HOLD = "hold";
const WITHIN = "fold:within";
const MORE = "fold:more";
const UNHELD = "fold:unheld";
const UNHELD_MORE = "fold:unheld:more";
/** Each fold of rows, with the second fold that holds the rest of them past the nine listed. */
const RESTS: ReadonlyMap<string, string> = new Map([
  [WITHIN, MORE],
  [UNHELD, UNHELD_MORE],
]);
const STORE = "store";
const DRIVE = "drive";

/** The class whose row opens on what keeps the Nix store, as its machine names it. */
const NIX_STORE = "class:Nix store";
/** How many rows a fold lists once open, before the rest fold again. */
const LISTED = 9;
/**
 * How many classes held to no line stand as rows of their own before they fold: as many as
 * the lines beside the classes, which stand so where no class is, so the outline at rest is
 * never longer for them than a disk with no class already is.
 */
const LOOSE = 3;
const GIB = 2 ** 30;

/** What a row says after its name: what asks, in gold, apart from the rest. */
interface Phrase {
  /** What is past a line, drawn in gold after the diamond; empty where nothing is. */
  readonly asks: string;
  /** What follows it, or stands alone. */
  readonly rest: string;
}

/** Rows past no line that stand together, as the outline lists them. */
interface Group {
  /** Whether they stand behind a fold's row, or as rows of their own. */
  readonly folds: boolean;
  /** Every one of them, the largest first. */
  readonly rows: readonly Cargo[];
  /** Those listed once the fold is open, and how many more wait behind the second fold. */
  readonly listed: readonly Cargo[];
  readonly more: number;
}

/** A disk as the outline lists it. */
interface Listed {
  /** The rows past a line: past their own, the furthest first, then with a folder past its. */
  readonly past: readonly Cargo[];
  /** The rows inside their lines, behind their fold where a class is among them. */
  readonly within: Group;
  /** The rows held to no line, behind their fold where more than a few classes are. */
  readonly unheld: Group;
  /** Whether what keeps the Nix store is a row of its own, no class opening on it. */
  readonly store: boolean;
}

/** What the reader has made of the outline, which a drawing shows. */
interface Shown {
  /** The rows opened in place, the outermost first: each holds the next. */
  readonly path: readonly string[];
  /** The folds opened: the rows inside their lines, and the rest of those behind the second. */
  readonly unfolded: ReadonlySet<string>;
}

/**
 * `rows` as a group of the outline: behind the fold named `fold` where `folds` says, nine
 * listed and the rest behind its second fold with what `shown` keeps listed, or else every
 * one a row of its own.
 */
function groupOf(rows: readonly Cargo[], folds: boolean, fold: string, shown: Shown): Group {
  const kept = folded({
    rows,
    open: !folds || shown.unfolded.has(RESTS.get(fold) ?? ""),
    shown: LISTED,
    kept: (row) => shown.path.includes(row.key),
  });
  return { folds, rows, listed: kept.rows, more: kept.more };
}

/**
 * `account`'s rows as the outline lists them, with what `shown` keeps listed. A row past
 * no line is within its own or held to none, and the two are never said as one: a class
 * with no line is no row of the fold of those within theirs, and is not counted by it. The
 * lines beside the classes, which are no class, stand behind that fold with the classes,
 * each saying how it stands, so its rows and those past a line still sum to the disk's
 * use. Where no class is within a line there is no such fold: those lines then stand with
 * the rows held to none where they are held to none, and as rows of their own otherwise.
 */
function listedOf(account: Account, shown: Shown): Listed {
  const over = overOf(account);
  const folders = account.cargo.filter((row) => row.over === 0 && pastALine(row));
  const rest = account.cargo.filter((row) => !pastALine(row));
  const held = rest.some((row) => row.kind === "class" && row.may !== null);
  const apart = (row: Cargo): boolean => row.may === null && (row.kind === "class" || !held);
  const loose = rest.filter(apart);
  return {
    past: [...over, ...folders],
    within: groupOf(
      rest.filter((row) => !apart(row)),
      held,
      WITHIN,
      shown,
    ),
    unheld: groupOf(
      loose,
      loose.filter((row) => row.kind === "class").length > LOOSE,
      UNHELD,
      shown,
    ),
    store: account.store !== null && !account.cargo.some((row) => row.key === NIX_STORE),
  };
}

/**
 * The folds the row `key` stands behind in `account` that `shown` hasn't opened, the outer
 * first: none where it is a row of its own, where its folds are open, or where it is no
 * row of the disk's. A reading that regroups the rows opens these for the row the reader
 * has open and the one under the cursor, so neither is folded away unasked.
 */
function behind(account: Account, shown: Shown, key: string): readonly string[] {
  const listed = listedOf(account, shown);
  for (const [fold, group] of [
    [WITHIN, listed.within],
    [UNHELD, listed.unheld],
  ] as const) {
    if (group.folds && group.rows.some((row) => row.key === key)) {
      const rest = group.listed.some((row) => row.key === key) ? [] : [RESTS.get(fold) ?? ""];
      return [fold, ...rest].filter((id) => !shown.unfolded.has(id));
    }
  }
  return [];
}

/** The most any row of `account` holds, which every crate is drawn against. */
function largestOf(account: Account): number {
  return Math.max(0, ...account.cargo.map((row) => row.holds));
}

/**
 * What the hold's row says: how full the disk is, then how it stands against Joel's line,
 * in gold once it is past it. A disk held to no line says so.
 */
function holdSaid(account: Account): Phrase {
  const full = `${share(account.used, account.size)} full`;
  const { line, used } = account;
  if (line === null) {
    return { asks: "", rest: `${full} · held to no line` };
  }
  if (line.over > 0) {
    return { asks: `${size(line.over)} past your line`, rest: full };
  }
  // Nearer the line than a tenth can say, to either side, is at it: never "0 B under".
  return atLine(used, line.may)
    ? { asks: "", rest: `${full} · at your line` }
    : { asks: "", rest: `${full} · ${size(line.may - used)} under your line` };
}

/** What Joel's line is set at, as the row under the hull says it: "at 70%". */
function lineSet(account: Account): string {
  return account.line === null ? "" : `at ${setPoint(account.line.may, account.size)}`;
}

/** What a fold's row says of the rows behind it: how many classes, and the largest of those. */
function foldedSaid(rows: readonly Cargo[]): string {
  const classes = rows.filter((row) => row.kind === "class");
  const [largest] = classes;
  const named = largest === undefined ? "" : `, the largest ${largest.name}`;
  return `${counted(classes.length)} class${classes.length === 1 ? "" : "es"}${named}`;
}

/** What a fold's row weighs: all that the rows behind it hold. */
function foldedHolds(rows: readonly Cargo[]): number {
  return rows.reduce((bytes, row) => bytes + row.holds, 0);
}

/**
 * What a second fold says of the rows behind it: how many, and the whole GiB each is
 * under, which the largest of them sets.
 */
function moreSaid(group: Group): string {
  const hidden = group.rows.filter((row) => !group.listed.includes(row));
  const most = Math.max(0, ...hidden.map((row) => row.holds));
  const under = Math.floor(most / GIB) + 1;
  return `and ${counted(group.more)} more, each under ${counted(under)} GiB`;
}

/**
 * The one day a drive with no whole day kept was there, as what it was written is said of:
 * "on 10 Dec UTC, the one day kept". That day is still being written, so it is no day's writes.
 */
function oneDaySaid(drive: Drive): string {
  const held = drive.days.length === 1 ? "" : " that held it";
  return `on ${keptDay(drive.newest.day)}, the one day kept${held}`;
}

/**
 * What the drive's row says: what it was written a day, then how much of its rated life is
 * used where it has said. Several drives are counted, with what all were written a day. A
 * drive whose one day is still being written has no day's writes to say, so that day's are
 * said as that day's.
 */
function driveSaid(log: Log): string {
  const [first, ...others] = log.drives;
  if (first === undefined) {
    return "";
  }
  const means = log.drives.flatMap((drive) => (drive.aDay === undefined ? [] : [drive.aDay]));
  const written =
    means.length > 0
      ? `${size(means.reduce((bytes, aDay) => bytes + aDay, 0))} a day`
      : `${size(log.drives.reduce((bytes, drive) => bytes + drive.newest.bytes, 0))} ${oneDaySaid(first)}`;
  if (others.length > 0) {
    return `${counted(log.drives.length)} drives · ${written}`;
  }
  const worn =
    first.worn === undefined ? "" : ` · ${inAHundred(first.worn.usedPercent)} of its life`;
  return `${written}${worn}`;
}

/** A share of a hundred as a drive says its wear: "11 in 100". */
function inAHundred(percent: number): string {
  return `${counted(percent)} in 100`;
}

/** What the drives were written in their lives, all told, where any has said. */
function driveLife(log: Log): number | undefined {
  const lives = log.drives.flatMap((drive) =>
    drive.worn === undefined ? [] : [drive.worn.writtenInLife],
  );
  return lives.length === 0 ? undefined : lives.reduce((bytes, life) => bytes + life, 0);
}

export type { Group, Listed, Phrase, Shown };
export {
  behind,
  DRIVE,
  driveLife,
  driveSaid,
  foldedHolds,
  foldedSaid,
  HOLD,
  holdSaid,
  inAHundred,
  largestOf,
  lineSet,
  listedOf,
  MORE,
  moreSaid,
  NIX_STORE,
  oneDaySaid,
  RESTS,
  STORE,
  UNHELD,
  UNHELD_MORE,
  WITHIN,
};

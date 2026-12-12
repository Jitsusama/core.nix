// What the outline lists of a disk, before anything is drawn: the hold
// first; then each row past its line, the furthest past first, and after
// them each row that is within its own line with a folder past the line
// its folders are held to; then the rows inside their lines, folded into
// one row where a class is among them, the largest first and nine listed
// before the rest fold again; then what keeps the Nix store, where no
// class is the store's to open on it; and the drive last. And what each of
// those rows says before it's opened, and the name each is known by, so
// the cursor and what's open find it again in the next drawing. Nothing
// here touches the page, so every case is tried in Node
// (tests/outline.test.ts).

import { folded } from "../../local-sites/kit/fold.ts";
import type { Log } from "./drive.ts";
import { type Account, atLine, type Cargo, overOf, pastALine } from "./model.ts";
import { counted, setPoint, share, size } from "./words.ts";

/** The names the rows that are no class are known by. */
const HOLD = "hold";
const WITHIN = "fold:within";
const MORE = "fold:more";
const STORE = "store";
const DRIVE = "drive";

/** The class whose row opens on what keeps the Nix store, as its machine names it. */
const NIX_STORE = "class:Nix store";
/** How many rows inside their lines are listed before the rest fold again. */
const LISTED = 9;
const GIB = 2 ** 30;

/** What a row says after its name: what asks, in gold, apart from the rest. */
interface Phrase {
  /** What is past a line, drawn in gold after the diamond; empty where nothing is. */
  readonly asks: string;
  /** What follows it, or stands alone. */
  readonly rest: string;
}

/** The rows inside their lines, as the outline lists them. */
interface Within {
  /** Whether they stand behind the fold's row, which they do where a class is among them. */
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
  readonly within: Within;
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

/** `account`'s rows as the outline lists them, with what `shown` keeps listed. */
function listedOf(account: Account, shown: Shown): Listed {
  const over = overOf(account);
  const folders = account.cargo.filter((row) => row.over === 0 && pastALine(row));
  const rows = account.cargo.filter((row) => !pastALine(row));
  const kept = folded({
    rows,
    open: shown.unfolded.has(MORE),
    shown: LISTED,
    kept: (row) => shown.path.includes(row.key),
  });
  return {
    past: [...over, ...folders],
    within: {
      folds: rows.some((row) => row.kind === "class"),
      rows,
      listed: kept.rows,
      more: kept.more,
    },
    store: account.store !== null && !account.cargo.some((row) => row.key === NIX_STORE),
  };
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

/** What the fold's row says of the rows behind it: how many classes, and the largest row. */
function withinSaid(rows: readonly Cargo[]): string {
  const classes = rows.filter((row) => row.kind === "class").length;
  const [largest] = rows;
  const named = largest === undefined ? "" : `, the largest ${largest.name}`;
  return `${counted(classes)} class${classes === 1 ? "" : "es"}${named}`;
}

/** What the fold's row weighs: all that the rows behind it hold. */
function withinHolds(rows: readonly Cargo[]): number {
  return rows.reduce((bytes, row) => bytes + row.holds, 0);
}

/**
 * What the second fold says of the rows behind it: how many, and the whole GiB each is
 * under, which the largest of them sets.
 */
function moreSaid(within: Within): string {
  const hidden = within.rows.filter((row) => !within.listed.includes(row));
  const most = Math.max(0, ...hidden.map((row) => row.holds));
  const under = Math.floor(most / GIB) + 1;
  return `and ${counted(within.more)} more, each under ${counted(under)} GiB`;
}

/**
 * What the drive's row says: what it was written a day, then how much of its rated life is
 * used where it has said. Several drives are counted, with what all were written a day.
 */
function driveSaid(log: Log): string {
  const [first, ...others] = log.drives;
  if (first === undefined) {
    return "";
  }
  if (others.length > 0) {
    const sum = log.drives.reduce((bytes, drive) => bytes + drive.aDay, 0);
    return `${counted(log.drives.length)} drives · ${size(sum)} a day`;
  }
  const worn =
    first.worn === undefined ? "" : ` · ${inAHundred(first.worn.usedPercent)} of its life`;
  return `${size(first.aDay)} a day${worn}`;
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

export type { Listed, Phrase, Shown, Within };
export {
  DRIVE,
  driveLife,
  driveSaid,
  HOLD,
  holdSaid,
  inAHundred,
  largestOf,
  lineSet,
  listedOf,
  MORE,
  moreSaid,
  NIX_STORE,
  STORE,
  WITHIN,
  withinHolds,
  withinSaid,
};

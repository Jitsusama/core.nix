// What each row of the outline opens on, under itself: the hold on the
// whole disk drawn to one scale, what is open, where Joel's line is and
// how the filesystem itself counts; a class on how far it is past its
// line, its folders as bars to one scale, who makes it and what it holds;
// the Nix store on each kind of root that keeps it, with what no root
// keeps first; and the drive on what it was written each day and how worn
// it is. What is data is drawn, as a meter, a strip of bars or a label and
// its value, and never said in a sentence; the daemon tells no folder's
// name, so a folder is said by its size alone. Every word read from a
// record is escaped before it reaches the page.

import type { Drive, Log } from "./drive.ts";
import { escaped, holdOf, type Room } from "./hold.ts";
import type { Peak, Store } from "./kept.ts";
import {
  type Bar,
  bars,
  FOLDER,
  HEART,
  LINK,
  LOOK,
  load,
  PEN,
  SCALE,
  SWAP,
  shareOf,
  TABLE,
  WATER,
} from "./marks.ts";
import { type Account, atLine, type Cargo, type Mark, TWENTIETH } from "./model.ts";
import { inAHundred, lineSet, NIX_STORE, oneDaySaid } from "./outline.ts";
import { capital, counted, countedSaid, dayOf, inWords, moment, sinceSaid, size } from "./words.ts";

/** The class the guard counts swap files in, and the one for files under no class's root. */
const SWAP_FILES = "swap files";
const NO_CLASS = "in no class";
/** Where the count's own words are, which the daemon leaves out for the paths in them. */
const COMMAND = "<code>disk-guard account</code> in a terminal";
/** All of a drive's rated life, which its wear is a share of. */
const RATED = 100;

/**
 * A kind of root by fewer words than its machine says it is for, so its name and its figure
 * read together; a kind not among these is said as its machine says it. A map, since what
 * a kind is for is a record's word: one every object answers to, as `constructor`, names
 * no kind here. Each sentence is one the machine's module declares
 * (modules/disk-guard/nixos.nix), which the day the tests read says after it: a check
 * holds that day to the module (disk-day-says-what-the-machine-declares) and a case holds
 * these to that day, so a sentence reworded there can't leave its shorter name behind.
 */
const SHORTER: ReadonlyMap<string, string> = new Map([
  ["systems to boot back into", "Systems to boot into"],
  ["that folder's shell, so it opens at once", "Folders' shells"],
  ["what was built, until its link is removed", "Builds still linked"],
  ["the system that runs now and the one booted from", "The system running"],
  ["programs an account installed by hand, and its channels", "Installed by hand"],
  ["each account's home as it stands", "Accounts' homes"],
]);

/**
 * The most bars a strip of a class's folders draws: thirty, as many as the drive's strip
 * draws of the days the guard keeps, so the widest strip on the page is one it already
 * draws, 144px, which the narrowest window held gives room for whole and no bar is drawn
 * thinner for there being more. A record may tell any number of folders, and the rest are
 * said by how many they are and what they hold.
 */
const BARS_MOST = 30;

/** What every row's inside reads besides its own. */
interface Context {
  /** The time it's drawn at, in seconds since 1970, which every moment is said against. */
  readonly now: number;
  /** The room the hull has, which says which crates are named. */
  readonly room: Room;
}

/** A line inside an opened row: its mark, its label, what it says or draws, and its figure. */
interface Kid {
  readonly mark: string;
  readonly what: string;
  readonly says: string;
  readonly figure: string;
  /** Whether it is the one worth a look, its figure in gold. */
  readonly worth?: boolean;
}

/** A label and its value, the value already markup. */
type Pair = readonly [label: string, value: string];

/** `words` escaped, with what they set between backticks as code, as a declaration writes it. */
function coded(words: string): string {
  return escaped(words)
    .split("`")
    .map((piece, at) => (at % 2 === 1 ? `<code>${piece}</code>` : piece))
    .join("");
}

/** One line inside an opened row. */
function kid(line: Kid): string {
  return `<p class="kid${line.worth === true ? " worth" : ""}"><span class="g">${line.mark}</span><span class="what">${line.what}</span><span class="says">${line.says}</span><span class="num">${line.figure}</span></p>`;
}

/** Words said aside, after a drawing. */
function quiet(words: string): string {
  return ` <span class="quiet">${words}</span>`;
}

/** Labels and their values, those with nothing to say left out; nothing where none has. */
function facts(pairs: readonly Pair[]): string {
  const said = pairs.filter(([, value]) => value !== "");
  return said.length === 0
    ? ""
    : `<dl class="facts">${said.map(([label, value]) => `<div><dt>${label}</dt><dd>${value}</dd></div>`).join("")}</dl>`;
}

/** A sentence of fact under the pairs; nothing where there is none. */
function fact(sentence: string): string {
  return sentence === "" ? "" : `<p class="fact">${sentence}</p>`;
}

/** How the disk stands against Joel's line, as the row under the hull. */
function lineRow(account: Account): string {
  const { line, used } = account;
  if (line === null) {
    return "";
  }
  const says = lineSet(account);
  if (line.over > 0) {
    const figure = `by ${size(line.over)}`;
    return kid({ mark: LOOK, what: "Past your line", says, figure, worth: true });
  }
  return atLine(used, line.may)
    ? kid({ mark: SCALE, what: "At your line", says, figure: "" })
    : kid({ mark: SCALE, what: "To your line", says, figure: size(line.may - used) });
}

/**
 * What has gone since the count, once the classes hold more than the disk stores: the rows
 * are as counted, so they then sum to more than is in the hold, and this says why. Nothing
 * while the count fits, to the tenth the page says sizes to.
 */
function goneRow(account: Account): string {
  if (account.cleared < TWENTIETH || account.countedAt === null) {
    return "";
  }
  const says = "the rows still hold it, until the next count";
  return kid({ mark: FOLDER, what: "Gone since the count", says, figure: size(account.cleared) });
}

/**
 * That the count had notes on the machine's declaration, and where they are said, or
 * nothing where it had none. Each note opens on a folder's path, so the daemon tells how
 * many there are and the command says them.
 */
function notesSaid(account: Account): string {
  const { notes } = account;
  if (notes === 0) {
    return "";
  }
  const had = notes === 1 ? "one note" : `${inWords(notes)} notes`;
  return `The count had ${had} on what this machine declares. ${COMMAND} says ${notes === 1 ? "it" : "them"}.`;
}

/**
 * The guard's budget for the disk's use, and by how much the disk is past it, in gold as
 * anything past a line is: an account that states a budget says when the disk is past it.
 */
function budgetSaid(budget: Mark | null): string {
  if (budget === null) {
    return "";
  }
  const past = budget.over > 0 ? `, <span class="past">over by ${size(budget.over)}</span>` : "";
  return `${size(budget.may)}${past}`;
}

/**
 * When the disk was read and its classes counted, the disk's whole size, and what the
 * guard holds its use to.
 */
function holdFacts(account: Account, now: number): readonly Pair[] {
  const count: Pair =
    account.countedAt === null
      ? ["classes", account.btrfs ? "not yet counted" : "not counted"]
      : ["classes counted", countedSaid(account.countedAt, now)];
  // The disk's own lines, which sum to its size, where it is Btrfs and so has several.
  const lines: readonly Pair[] =
    account.pool === null
      ? []
      : account.lines.map((line) => [escaped(line.name), size(line.bytes)]);
  return [
    ["disk read", account.readAt === null ? "" : moment(account.readAt, now)],
    count,
    ["the disk", size(account.size)],
    ["the guard's budget", budgetSaid(account.budget)],
    ...lines,
  ];
}

/**
 * What the hold opens on: the hull with every class in it to one scale, what is open, how
 * the disk stands to Joel's line and how Btrfs counts it, then when its figures are from
 * and, on the one open deepest, the way out to the machines.
 */
function holdInside(account: Account, deepest: boolean, context: Context): string {
  const { pool, line, budget } = account;
  const counts =
    pool === null
      ? ""
      : kid({
          mark: TABLE,
          what: "As Btrfs counts it",
          says: "data, metadata, and cut but empty",
          figure: size(Math.max(0, pool.devices - pool.unallocated)),
        });
  // Both sentences of days stand under the hold's facts, so each names its line.
  const since = line !== null && line.over > 0 ? escaped(sinceSaid(line, "your line")) : "";
  const budgeted =
    budget !== null && budget.over > 0 ? escaped(sinceSaid(budget, "the guard's budget")) : "";
  const ways = deepest
    ? '<p class="ways"><i>open in</i> <a href="../system/" data-way="m">your machines <kbd>m</kbd></a></p>'
    : "";
  return [
    holdOf(account, context.room),
    kid({
      mark: WATER,
      what: "Open",
      says: shareOf(account.free, account.size),
      figure: size(account.free),
    }),
    lineRow(account),
    counts,
    goneRow(account),
    facts(holdFacts(account, context.now)),
    fact(since),
    fact(budgeted),
    fact(notesSaid(account)),
    ways,
  ].join("");
}

/** How a row stands against its own line, as a meter with the line ticked. */
function meterRow(row: Cargo): string {
  if (row.may === null) {
    return "";
  }
  const says = load(row.holds, row.may);
  if (row.over > 0) {
    const figure = `by ${size(row.over)}`;
    return kid({ mark: LOOK, what: "Past its line", says, figure, worth: true });
  }
  return atLine(row.holds, row.may)
    ? kid({ mark: SCALE, what: "At its line", says, figure: "" })
    : kid({ mark: SCALE, what: "Under its line", says, figure: `by ${size(row.may - row.holds)}` });
}

/**
 * How many folders a class counts apart, said beside their bars: "of 14", and how many are
 * past the line each is held to. Where there are more than a strip draws, it says how many
 * are drawn, and the rest by how many they are and what they hold together.
 */
function foldersSaid(folders: readonly number[], past: number): string {
  const count = counted(folders.length);
  const over =
    past === 0 ? "" : past === 1 ? ", one past its line" : `, ${inWords(past)} past their line`;
  const rest = folders.slice(BARS_MOST);
  if (rest.length === 0) {
    return `of ${count}${over}`;
  }
  const hold = size(rest.reduce((bytes, holds) => bytes + holds, 0));
  return `the ${BARS_MOST} largest of ${count}${over}, and ${counted(rest.length)} more holding ${hold}`;
}

/**
 * A class's folders as bars to one scale, the largest first and its size the row's figure:
 * the daemon tells no folder's name, so a size is all there is to say. A folder past the
 * line each is held to is gold, and the row is then the one worth a look. No more than
 * BARS_MOST are drawn, the largest, and the rest are said.
 */
function foldersRow(row: Cargo): string {
  const [largest] = row.folders;
  if (largest === undefined) {
    return "";
  }
  const past = row.each?.past.length ?? 0;
  const strip: readonly Bar[] = row.folders
    .slice(0, BARS_MOST)
    .map((holds, at) => (at < past ? { size: holds, drawn: "gold" } : { size: holds }));
  const says = `${bars(strip)}${quiet(foldersSaid(row.folders, past))}`;
  return past > 0
    ? kid({ mark: LOOK, what: "Largest folder", says, figure: size(largest), worth: true })
    : kid({ mark: FOLDER, what: "Largest folder", says, figure: size(largest) });
}

/** The peak of `peaks` by `measure`, where any day is kept. */
function mostOf(peaks: readonly Peak[], measure: (peak: Peak) => number): Peak | undefined {
  return peaks.toSorted((one, other) => measure(other) - measure(one))[0];
}

/** The most swap in use each day kept, as bars, with the fullest day the row's figure. */
function fullestRow(peaks: readonly Peak[]): string {
  const fullest = mostOf(peaks, (peak) => peak.used);
  if (fullest === undefined) {
    return "";
  }
  const strip = peaks.map((peak) => ({ size: peak.used }));
  const says = `${bars(strip)}${quiet(`on ${escaped(dayOf(fullest.day))}`)}`;
  return kid({ mark: SWAP, what: "Fullest", says, figure: size(fullest.used) });
}

/** What the swap files' peaks say beside their fullest day. */
function peakFacts(peaks: readonly Peak[]): readonly Pair[] {
  const onDisk = mostOf(peaks, (peak) => peak.onDisk);
  const programs = mostOf(peaks, (peak) => peak.programs ?? 0);
  const held = programs?.programs ?? null;
  return [
    [
      "the most written to the disk",
      onDisk === undefined ? "" : `${size(onDisk.onDisk)}, on ${escaped(dayOf(onDisk.day))}`,
    ],
    [
      "programs' memory at its most",
      programs === undefined || held === null
        ? ""
        : `${size(held)}, on ${escaped(dayOf(programs.day))}, which a hibernation has the swap file hold`,
    ],
  ];
}

/** What a row that is no class is, as its facts. */
function besideFacts(row: Cargo, account: Account): readonly Pair[] {
  const { pool } = account;
  if (row.kind === "between") {
    return [["what it is", "What more than one class holds, counted once."]];
  }
  if (row.kind === "uncounted") {
    if (account.countedAt !== null) {
      const since =
        "What the disk stores that no class has counted: written since the count, until the next.";
      return [["what it is", since]];
    }
    // Only a Btrfs disk is counted, so only one is told a count is to come.
    const said = account.btrfs
      ? "Everything the disk stores that no class has counted, which is all of it until the guard counts."
      : "Everything the disk stores that no class has counted. The guard counts a Btrfs disk's classes, and this disk isn't one.";
    return [["what it is", said]];
  }
  if (pool === null) {
    return [];
  }
  const metadata = `${size(pool.metadata.stored)} stored, and ${size(pool.metadata.empty)} its chunks hold empty, which only a balance hands back.`;
  return [
    [
      "what it is",
      "What Btrfs keeps for itself. No file's size shows it, and no delete gives it back.",
    ],
    ["metadata", metadata],
    ["system", `${size(pool.system.cut)} of chunks.`],
  ];
}

/** What a class is for, what it shares and what it and its folders may hold. */
function classFacts(row: Cargo, account: Account, now: number): readonly Pair[] {
  const shares = `${size(row.shared)} more that something outside it holds too, counted as no class's own`;
  const told: readonly Pair[] = [
    [
      "what it is",
      row.name === NO_CLASS ? "What the count found of files under no class's root." : "",
    ],
    ["holds", coded(row.whatFor)],
    ["shares", row.shared > 0 ? shares : ""],
    ...(row.name === SWAP_FILES ? peakFacts(account.peaks) : []),
  ];
  const lone: readonly Pair[] =
    told.some(([, value]) => value !== "") || row.madeBy !== ""
      ? []
      : [["what it is", "A class its machine says nothing more of."]];
  return [
    ...told,
    ...lone,
    ["may hold", row.may === null ? "" : size(row.may)],
    ["each folder may hold", row.each === null ? "" : size(row.each.may)],
    ["counted", account.countedAt === null ? "" : countedSaid(account.countedAt, now)],
  ];
}

/** What a kind of root is called: by fewer words where the page has them, else as declared. */
function keeperSaid(whatFor: string, name: string): string {
  return SHORTER.get(whatFor) ?? capital(whatFor || name || "roots their machine says nothing of");
}

/**
 * What keeps the Nix store: what no root keeps first, then a row for each kind of root
 * with what it alone keeps, all to one scale; then the store's own figures. What no root
 * keeps is plain however much it is: it is kept a day on purpose, and the account tells
 * no line for it. The sizes are Nix's own, of each path unpacked. Where the store's class
 * is past its line, `past` is what any class past its line says first: its meter as a
 * line before these, and what it may hold before the store's figures.
 */
function storeInside(store: Store, now: number, past?: Cargo): string {
  const most = Math.max(store.unrooted, ...store.keepers.map((keeper) => keeper.alone));
  const paths = quiet(
    `${counted(store.unrootedPaths)} path${store.unrootedPaths === 1 ? "" : "s"}`,
  );
  const unrooted = kid({
    mark: LINK,
    what: "No root keeps",
    says: `${shareOf(store.unrooted, most)}${paths}`,
    figure: size(store.unrooted),
  });
  const kinds = store.keepers.map((keeper) =>
    kid({
      mark: LINK,
      what: coded(keeperSaid(keeper.whatFor, keeper.name)),
      says: `${shareOf(keeper.alone, most)}${quiet(`${counted(keeper.roots)} root${keeper.roots === 1 ? "" : "s"}`)}`,
      figure: size(keeper.alone),
    }),
  );
  const may = past === undefined || past.may === null ? "" : size(past.may);
  const pairs: readonly Pair[] = [
    ["may hold", may],
    ["unpacked", size(store.bytes)],
    ["paths", counted(store.paths)],
    ["a collection frees", `${size(store.unrooted)} at most`],
    ["kept by more than one kind", store.shared > 0 ? size(store.shared) : ""],
    ["read", moment(store.at, now)],
  ];
  const line = past === undefined ? "" : meterRow(past);
  return `${line}${unrooted}${kinds.join("")}${facts(pairs)}`;
}

/**
 * What a class's row opens on: how it stands to its line as a meter, its folders as bars,
 * the fullest its swap was where it is the swap files', who makes it, then its facts. The
 * Nix store's opens on what keeps the store instead, once the guard has read that, and
 * past its line on how far past first, as every class past its line does.
 */
function classInside(row: Cargo, account: Account, now: number): string {
  if (row.key === NIX_STORE && account.store !== null) {
    return storeInside(account.store, now, row.over > 0 ? row : undefined);
  }
  const unread =
    row.key === NIX_STORE
      ? "The guard reads what keeps the Nix store with the night's count, and has read none yet."
      : "";
  const made =
    row.madeBy === ""
      ? ""
      : kid({ mark: PEN, what: "Made by", says: coded(row.madeBy), figure: "" });
  const pairs = row.kind === "class" ? classFacts(row, account, now) : besideFacts(row, account);
  return [
    meterRow(row),
    foldersRow(row),
    row.name === SWAP_FILES ? fullestRow(account.peaks) : "",
    made,
    facts(pairs),
    fact(unread),
  ].join("");
}

/**
 * What a drive's days are said as, beside their bars: its label where it is the only drive,
 * what follows the bars, and its figure. A drive with days that are over says what it was
 * written a day over the days drawn. One whose only day is still being written says that
 * day's writes as that day's, and claims no mean.
 */
function writtenSaid(
  drive: Drive,
  log: Log,
): readonly [label: string, aside: string, figure: string] {
  const several = log.drives.length > 1;
  if (drive.aDay === undefined) {
    const aside = escaped(oneDaySaid(drive));
    return ["Written", several ? `written ${aside}` : aside, size(drive.newest.bytes)];
  }
  const span = `${escaped(log.span)}${several ? ", written a day" : ""}`;
  return ["Written a day", span, size(drive.aDay)];
}

/** One drive's lines: what it was written a day as bars, and its rated life as a meter. */
function driveRows(drive: Drive, log: Log): string {
  const several = log.drives.length > 1;
  const name = `<span class="code" translate="no">${escaped(drive.name)}</span>`;
  const newest = drive.days.findLastIndex((bytes) => bytes !== undefined);
  const strip: readonly Bar[] = drive.days.map((bytes, at) =>
    drive.open && at === newest ? { size: bytes, drawn: "hollow" } : { size: bytes },
  );
  const [label, aside, figure] = writtenSaid(drive, log);
  const written = kid({
    mark: PEN,
    what: several ? name : label,
    says: `${bars(strip)}${quiet(aside)}`,
    figure,
  });
  const { worn } = drive;
  if (worn === undefined) {
    return written;
  }
  const wear = kid({
    mark: HEART,
    what: several ? name : "Rated life used",
    says: `${shareOf(worn.usedPercent, RATED)}${several ? quiet("rated life used") : ""}`,
    figure: inAHundred(worn.usedPercent),
  });
  return written + wear;
}

/**
 * One drive's facts: what it was written in all, on its fullest day where a day of its is
 * over, and when it said so.
 */
function driveFacts(drive: Drive, several: boolean): readonly Pair[] {
  const of = several ? `${escaped(drive.name)}, ` : "";
  const { worn, most } = drive;
  return [
    [
      `${of}written in all`,
      worn === undefined ? "" : `${size(worn.writtenInLife)}, in ${counted(worn.hoursOn)} hours on`,
    ],
    [
      `${of}the most in a day`,
      most === undefined ? "" : `${size(most.bytes)}, on ${escaped(dayOf(most.day))}`,
    ],
    [`${of}as the drive said`, worn === undefined ? "" : escaped(dayOf(worn.day))],
  ];
}

/**
 * What the drive's row opens on: each drive's lines, a drive said by its name once the
 * days hold more than one; what the machine swapped out on the newest day, said once and
 * of the machine, since it is no one drive's; then each drive's facts.
 */
function driveInside(log: Log): string {
  const several = log.drives.length > 1;
  const swapped =
    log.swapped === undefined
      ? ""
      : kid({
          mark: SWAP,
          what: "Swapped out",
          says: `on ${escaped(dayOf(log.swapped.day))}`,
          figure: size(log.swapped.bytes),
        });
  const rows = log.drives.map((drive) => driveRows(drive, log)).join("");
  const pairs = log.drives.flatMap((drive) => driveFacts(drive, several));
  return `${rows}${swapped}${facts(pairs)}`;
}

export type { Context };
export { BARS_MOST, classInside, driveInside, holdInside, keeperSaid, SHORTER, storeInside };

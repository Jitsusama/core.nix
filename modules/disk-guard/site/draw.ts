// The disk's page under its hold, as markup: the manifest's rows, one a
// class, each a fold that opens on what the class is for and what it
// shares; the sum under them, with what has gone since the count once the
// rows hold more than the disk stores, and the disk's own lines; the log of
// what each drive was written and how worn it is, a drive followed from day
// to day by its name, and what memory the machine swapped out, said once
// since it is no one drive's; and what keeps the Nix store. A row's state
// is its mark's shape, its gauge and its words together, never a colour
// alone. Every word read from a record is escaped before it reaches the
// page.

import { escaped } from "./hold.ts";
import { type Day, type Drive, type Keeper, type Peak, type Store, upTo } from "./kept.ts";
import { type Account, atLine, type Cargo, type Mark, TWENTIETH } from "./model.ts";
import {
  capital,
  counted,
  dayOf,
  gib,
  inWords,
  setPoint,
  share,
  sinceSaid,
  size,
  standingOf,
  standingSaid,
  when,
} from "./words.ts";

/** The class the guard counts swap files in, and the one for files under no class's root. */
const SWAP = "swap files";
const NO_CLASS = "in no class";

/** A gauge's measures: how wide, where a row's own line stands, and how far past it is drawn. */
const GAUGE = { wide: 160, line: 104, tall: 16 } as const;
/** How many of a class's folders are said by their sizes; the rest are counted. */
const LISTED = 5;
/**
 * The log's chart: as wide as the thirty days the guard keeps, a bar a day, each bar wider
 * while fewer days are kept.
 */
const CHART = { wide: 260, tall: 64, days: 30, widest: 26, foot: 18 } as const;
/** Where the count's own words are, which the daemon leaves out for the paths in them. */
const COMMAND = "<code>disk-guard account</code> in a terminal";

/** A measure as a drawing writes it, to a tenth of a pixel. */
function px(value: number): string {
  return value.toFixed(1);
}

/** `words` escaped, with what they set between backticks as code, as a declaration writes it. */
function coded(words: string): string {
  return escaped(words)
    .split("`")
    .map((piece, at) => (at % 2 === 1 ? `<code>${piece}</code>` : piece))
    .join("");
}

/** The mark hung in a row's gutter: its cargo under its line, through it, or with no line. */
function markOf(row: Cargo): string {
  const standing = standingOf(row);
  const line = standing === "unheld" ? "" : `<path class="its-line" d="M1 6.5H15"/>`;
  const cargo =
    standing === "over"
      ? `<rect class="held" x="4" y="7" width="8" height="7"/><rect class="past" x="4" y="1" width="8" height="5"/>`
      : `<rect class="held" x="4" y="${standing === "unheld" ? 4 : 8}" width="8" height="${standing === "unheld" ? 10 : 6}"/>`;
  return `<svg class="mk mk-${standing}" viewBox="0 0 16 16" aria-hidden="true">${cargo}${line}</svg>`;
}

/**
 * A row's gauge: what it holds along a track, its own line a tick two
 * thirds along, and what's past the line drawn past it in red lead, cut
 * short with a break where it runs to more than half its line again.
 */
function gaugeOf(row: Cargo): string {
  if (row.may === null || row.may === 0) {
    return `<span class="gauge"></span>`;
  }
  const scale = GAUGE.line / row.may;
  const held = Math.min(row.holds, row.may) * scale;
  const room = GAUGE.wide - GAUGE.line;
  const past = Math.min(row.over * scale, room);
  const cut = row.over * scale > room;
  const over =
    past > 0
      ? `<rect class="past" x="${GAUGE.line}" y="5.5" width="${px(cut ? past - 7 : past)}" height="5"/>`
      : "";
  const broken = cut
    ? `<path class="break" d="M${GAUGE.wide - 6} 12l3 -8M${GAUGE.wide - 2} 12l3 -8"/>`
    : "";
  return `<svg class="gauge" viewBox="0 0 ${GAUGE.wide + 2} ${GAUGE.tall}" width="${GAUGE.wide + 2}" height="${GAUGE.tall}" aria-hidden="true"><path class="track" d="M0 8H${GAUGE.wide}"/><rect class="held" x="0" y="5.5" width="${px(held)}" height="5"/>${over}${broken}<path class="its-line" d="M${GAUGE.line} 1.5v13"/></svg>`;
}

/** A fact of a row: a label that recurs, and a sentence beside it. */
function fact(label: string, words: string): string {
  return `<div><dt>${label}</dt><dd>${words}</dd></div>`;
}

/** What a class's folders hold, where it counts them apart, and how they stand to their line. */
function foldersSaid(row: Cargo): string {
  const count = row.folders.length;
  if (count === 0) {
    return "";
  }
  const sizes = row.folders.slice(0, LISTED).map(gib).join(" · ");
  const apart =
    count > LISTED
      ? `${counted(count)} counted apart. The ${inWords(LISTED)} largest hold ${sizes} GiB.`
      : `${capital(inWords(count))} counted apart, holding ${sizes} GiB.`;
  const { each } = row;
  if (each === null) {
    return apart;
  }
  const [worst] = each.past;
  if (worst === undefined) {
    return `${apart} Each may hold ${size(each.may)}: none is past it.`;
  }
  const past =
    each.past.length === 1
      ? `one is past it, at ${size(worst)}`
      : `${inWords(each.past.length)} are past it, the largest at ${size(worst)}`;
  return `${apart} Each may hold ${size(each.may)}: ${past}.`;
}

/** The most swap in use over the days kept, said in the swap files' fold. */
function fullestSaid(peaks: readonly Peak[]): string {
  const most = (measure: (peak: Peak) => number): Peak | undefined =>
    [...peaks].sort((one, other) => measure(other) - measure(one))[0];
  const used = most((peak) => peak.used);
  const onDisk = most((peak) => peak.onDisk);
  const programs = most((peak) => peak.programs ?? 0);
  if (used === undefined || onDisk === undefined) {
    return "";
  }
  const over = peaks.length === 1 ? "On the one day kept" : `Over the ${peaks.length} days kept`;
  const mostHeld = programs?.programs ?? null;
  const held =
    programs === undefined || mostHeld === null
      ? ""
      : ` Programs' memory, in memory and swapped, was at its most ${size(mostHeld)} (${dayOf(programs.day)}), which a hibernation has the swap file hold.`;
  return escaped(
    `${over}, the most in use was ${size(used.used)} (${dayOf(used.day)}) and the most written to the disk ${size(onDisk.onDisk)} (${dayOf(onDisk.day)}).${held}`,
  );
}

/** What a row that is no class is, in a sentence. */
function besideSaid(row: Cargo, account: Account): string {
  const { pool } = account;
  if (row.kind === "between") {
    return fact("What it is", "What more than one class holds, counted once.");
  }
  if (row.kind === "uncounted") {
    if (account.countedAt !== null) {
      const since =
        "What the disk stores that no class has counted: written since the count, until the next.";
      return fact("What it is", since);
    }
    // Only a Btrfs disk is counted, so only one is told a count is to come.
    const said = account.btrfs
      ? "Everything the disk stores that no class has counted, which is all of it until the guard counts."
      : "Everything the disk stores that no class has counted. The guard counts a Btrfs disk's classes, and this disk isn't one.";
    return fact("What it is", said);
  }
  if (pool === null) {
    return "";
  }
  const metadata = `${size(pool.metadata.stored)} stored, and ${size(pool.metadata.empty)} its chunks hold empty, which only a balance hands back.`;
  return [
    fact(
      "What it is",
      "What Btrfs keeps for itself. No file's size shows it, and no delete gives it back.",
    ),
    fact("Metadata", escaped(metadata)),
    fact("System", escaped(`${size(pool.system.cut)} of chunks.`)),
  ].join("");
}

/** What a row opens on: what it's for, who makes it, what it shares and how its folders stand. */
function factsOf(row: Cargo, account: Account): string {
  if (row.kind !== "class") {
    return besideSaid(row, account);
  }
  const facts: string[] = [];
  if (row.name === NO_CLASS) {
    facts.push(fact("What it is", "What the count found of files under no class's root."));
  }
  if (row.whatFor !== "") {
    facts.push(fact("For", `${coded(capital(row.whatFor))}.`));
  }
  if (row.madeBy !== "") {
    facts.push(fact("Made by", `${coded(capital(row.madeBy))}.`));
  }
  if (row.shared > 0) {
    const shares = `${size(row.shared)} more that something outside it holds too, counted as no class's own.`;
    facts.push(fact("Shares", escaped(shares)));
  }
  const folders = foldersSaid(row);
  if (folders !== "") {
    facts.push(fact("Folders", escaped(folders)));
  }
  const fullest = row.name === SWAP ? fullestSaid(account.peaks) : "";
  if (fullest !== "") {
    facts.push(fact("Fullest", fullest));
  }
  if (facts.length === 0) {
    facts.push(fact("What it is", "A class its machine says nothing more of."));
  }
  return facts.join("");
}

/**
 * One row of the manifest, as the markup inside its list item; `open` keeps its fold open.
 * Its summary says what it does, so the keys stay on a row a reading draws afresh: the
 * kit knows a control again by its act, where its words are the very thing that moved.
 */
function rowOf(row: Cargo, account: Account, open: boolean): string {
  const may =
    row.may === null
      ? ""
      : `<span class="may">may hold <span class="figure">${gib(row.may)}</span></span>`;
  return `<details${open ? " open" : ""}>
<summary data-act="open">${markOf(row)}<span class="nm" translate="no">${escaped(row.name)}</span><span class="holds"><span class="figure">${gib(row.holds)}</span> <span class="unit">GiB</span></span>${gaugeOf(row)}<span class="against">${may}<span class="says">${escaped(standingSaid(row))}</span></span><svg class="turn" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5"/></svg></summary>
<dl class="facts">${factsOf(row, account)}</dl>
</details>`;
}

/** A size as one of the sum's figures. */
function figure(bytes: number): string {
  return `<span class="figure">${escaped(size(bytes))}</span>`;
}

/**
 * What has gone since the count, once the classes hold more than the disk stores: the
 * rows over the sum are as counted, so they then sum to more than is in the hold, and
 * the sum says why rather than leave them not adding up. Nothing while the count fits,
 * to the tenth the page says sizes to.
 */
function clearedSaid(account: Account, now: number): string {
  if (account.cleared < TWENTIETH || account.countedAt === null) {
    return "";
  }
  const then = escaped(when(account.countedAt, now));
  return ` The classes were counted ${then}, and ${figure(account.cleared)} has gone since: the rows above still hold it, until the next count.`;
}

/** The manifest's sum: what's in the hold and what's open make the disk. */
function sumOf(account: Account, now: number): string {
  const sum = `${figure(account.used)} in the hold and ${figure(account.free)} open make the disk's ${figure(account.size)}.`;
  return `${sum}${clearedSaid(account, now)}`;
}

/** What a line of the disk's use is held to, and since when it's been passed. */
function markSaid(mark: Mark, account: Account): string {
  const set = `${size(mark.may)}, ${setPoint(mark.may, account.size)} of the disk.`;
  if (atLine(account.used, mark.may)) {
    return escaped(`${set} The disk is at it.`);
  }
  const stands =
    mark.over > 0
      ? ` The disk is past it by ${size(mark.over)}. ${sinceSaid(mark)}`
      : ` The disk is under it by ${size(mark.may - account.used)}.`;
  return escaped(`${set}${stands}`.trim());
}

/**
 * The disk's own lines, each with its share of what they sum to, as the command has it:
 * on Btrfs that is its devices' size, every copy counted, which needn't be the size the
 * disk gives for files. Then the two lines its use is held to.
 */
function linesOf(account: Account): string {
  const whole = account.lines.reduce((sum, line) => sum + line.bytes, 0);
  const rows = account.lines
    .map(
      (line) =>
        `<tr><th scope="row">${escaped(line.name)}</th><td class="figure">${escaped(size(line.bytes))}</td><td class="figure">${share(line.bytes, whole)}</td></tr>`,
    )
    .join("");
  const table =
    rows === ""
      ? ""
      : `<table><thead><tr><th scope="col">The disk</th><th scope="col">Size</th><th scope="col">Share</th></tr></thead><tbody>${rows}</tbody></table>`;
  const free =
    account.pool === null
      ? ""
      : `<p class="said">Free for files is the data chunks' empty room and what's unallocated. The metadata chunks' empty room counts as used, since only a balance hands those chunks back.</p>`;
  const held = [
    account.line === null ? "" : fact("Your line", markSaid(account.line, account)),
    account.budget === null ? "" : fact("The guard's budget", markSaid(account.budget, account)),
  ].join("");
  return `${table}${free}${held === "" ? "" : `<dl class="facts">${held}</dl>`}`;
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
 * What stands over the rows, or nothing: that the classes can't be judged or aren't
 * counted, then that some are told with no name.
 */
function caveatOf(account: Account): string {
  return [unjudgedSaid(account), unnamedSaid(account)].filter((said) => said !== "").join(" ");
}

/**
 * That the count had notes on the machine's declaration, and where they are said, or
 * nothing where it had none. Each note opens on a folder's path, so the daemon tells how
 * many there are and the command says them.
 */
function notesOf(account: Account): string {
  const { notes } = account;
  if (notes === 0) {
    return "";
  }
  const had = notes === 1 ? "one note" : `${inWords(notes)} notes`;
  return `The count had ${had} on what this machine declares. ${COMMAND} says ${notes === 1 ? "it" : "them"}.`;
}

/** Every drive the days hold, by its name, in the order of their names. */
function drivesIn(days: readonly Day[]): readonly string[] {
  const names = new Set(days.flatMap((day) => day.drives.map((drive) => drive.name)));
  return [...names].sort((one, other) => one.localeCompare(other));
}

/** The drive named `name` as `day` holds it, where it was there that day. */
function driveOn(day: Day, name: string): Drive | undefined {
  return day.drives.find((drive) => drive.name === name);
}

/** The days' chart for one drive: a bar for each day it was there, the newest day's open. */
function chartOf(days: readonly Day[], name: string): string {
  const kept = days.slice(-CHART.days);
  const most = Math.max(1, ...kept.map((day) => driveOn(day, name)?.written ?? 0));
  const slot = Math.min(CHART.widest, CHART.wide / Math.max(1, kept.length));
  const wide = slot * kept.length;
  const room = CHART.tall - CHART.foot - 2;
  const floor = CHART.tall - CHART.foot;
  const bars = kept
    .map((day, at) => {
      const written = driveOn(day, name)?.written;
      if (written === undefined) {
        return "";
      }
      const tall = (written / most) * room;
      const newest = at === kept.length - 1 && kept.length > 1 ? " newest" : "";
      return `<rect class="day${newest}" x="${px(at * slot + 2)}" y="${px(floor - tall)}" width="${px(slot - 4)}" height="${px(tall)}"/>`;
    })
    .join("");
  const [first] = kept;
  const last = kept.at(-1);
  const ends =
    first === undefined || last === undefined
      ? ""
      : `${kept.length > 3 ? `<text x="0" y="${CHART.tall - 3}">${escaped(dayOf(first.day))}</text>` : ""}<text x="${px(wide)}" y="${CHART.tall - 3}" text-anchor="end">${escaped(dayOf(last.day))}</text>`;
  return `<svg class="days" viewBox="0 0 ${px(wide)} ${CHART.tall}" width="${px(wide)}" height="${CHART.tall}" aria-hidden="true">${bars}<path class="track" d="M0 ${floor + 0.5}H${px(wide)}"/>${ends}</svg>`;
}

/** A count: its figure and unit, what it counts in words, a drawing of it, and a quiet note. */
interface Tally {
  /** The count as a size says it, its figure then its unit: "1.7 TiB". */
  readonly counted: string;
  /** What follows the unit, such as "a day". */
  readonly each?: string;
  readonly words: string;
  readonly drawn?: string;
  readonly note: string;
}

/** A count drawn as the kit's block. */
function tally(count: Tally): string {
  const [amount = "0", unit = ""] = count.counted.split(" ");
  const said = [unit, count.each ?? ""].filter((word) => word !== "").join(" ");
  return `<div class="tally"><p class="number">${escaped(amount)} <span class="unit">${escaped(said)}</span></p><div><p>${coded(count.words)}</p>${count.drawn ?? ""}<p class="note">${escaped(count.note)}</p></div></div>`;
}

/**
 * What one drive was written, a day, and at the most, over the days it was there: a
 * drive that came for a day, as a card does, has a tally of those days alone, and is
 * said as not there on the newest.
 */
function writtenOf(days: readonly Day[], name: string, which: string): string {
  const told = days.flatMap((day) => {
    const written = driveOn(day, name)?.written;
    return written === undefined ? [] : [{ day, written }];
  });
  const newest = told.at(-1);
  if (newest === undefined) {
    return "";
  }
  const before = told.slice(0, -1);
  const chart = chartOf(days, name);
  const on = dayOf(newest.day.day);
  if (before.length === 0) {
    const one = days.length === 1 ? "the one day kept" : "the one day kept that held it";
    const words = `written to ${which} on ${on}, ${one}.`;
    return tally({ counted: size(newest.written), words, drawn: chart, note: "Days are UTC's." });
  }
  const there = newest.day === days.at(-1);
  const sum = before.reduce((bytes, each) => bytes + each.written, 0);
  const most = before.reduce((one, other) => (other.written > one.written ? other : one));
  const kept = before.length === 1 ? "the day" : `the ${inWords(before.length)} days`;
  const words = `written to ${which} over ${kept} kept before ${there ? "the" : "its"} newest, and ${size(most.written)} at the most, on ${dayOf(most.day.day)}.`;
  const last = there ? "the newest day kept" : "the newest day kept that held it";
  const note = `On ${on}, ${last}, ${size(newest.written)}. Days are UTC's.`;
  return tally({ counted: size(sum / before.length), each: "a day", words, drawn: chart, note });
}

/** What a drive said of its wear on one day: all three parts of it, and the day. */
interface Worn {
  readonly day: string;
  readonly usedPercent: number;
  readonly writtenInLife: number;
  readonly hoursOn: number;
}

/**
 * What one drive last said of its wear: its rated life used, what it was written in its
 * life and its hours on, all three from the newest day that holds them all, as the
 * command takes them, so no figure of one day is dated by another's.
 */
function wornOn(days: readonly Day[], name: string): Worn | undefined {
  return [...days].reverse().flatMap((day) => {
    const drive = driveOn(day, name);
    const used = drive?.usedPercent ?? null;
    const life = drive?.writtenInLife ?? null;
    const hours = drive?.hoursOn ?? null;
    return used === null || life === null || hours === null
      ? []
      : [{ day: day.day, usedPercent: used, writtenInLife: life, hoursOn: hours }];
  })[0];
}

/** How worn one drive says it is, where it has said. */
function wearOf(days: readonly Day[], name: string, which: string): string {
  const worn = wornOn(days, name);
  if (worn === undefined) {
    return "";
  }
  const words = `of ${which}'s rated life is used, after ${size(worn.writtenInLife)} written in ${counted(worn.hoursOn)} hours powered on.`;
  const filled = (Math.min(100, worn.usedPercent) / 100) * CHART.wide;
  const bar = `<svg class="wear" viewBox="0 0 ${CHART.wide} 16" width="${CHART.wide}" height="16" aria-hidden="true"><path class="track" d="M0 8H${CHART.wide}"/><rect class="held" x="0" y="5.5" width="${px(filled)}" height="5"/><path class="its-line" d="M${CHART.wide - 0.5} 1.5v13"/></svg>`;
  const note = `As the drive last said of itself, on ${dayOf(worn.day)}.`;
  const said = String(worn.usedPercent);
  return tally({ counted: said, each: "in a hundred", words, drawn: bar, note });
}

/**
 * What memory the machine swapped out on the newest day kept, said once and of the
 * machine: the guard keeps one figure a day, whichever drive holds the swap or none,
 * so it is no part of any one drive's writes and never drawn as one.
 */
function swappedSaid(days: readonly Day[]): string {
  const newest = days.at(-1);
  if (newest === undefined || newest.swappedOut === 0 || newest.drives.length === 0) {
    return "";
  }
  const said = `On ${dayOf(newest.day)} the machine swapped ${size(newest.swappedOut)} of memory out, which is among what a drive was written where swap is on one.`;
  return `<p class="sum">${escaped(said)}</p>`;
}

/**
 * The log: what each drive was written and how worn it is, then what the machine
 * swapped out, or that no day is kept yet. A drive is said by its name once the days
 * hold more than one, since its place in a day's list isn't its place in another's.
 */
function logOf(account: Account, now: number): string {
  const days = upTo(account.days, now);
  const names = drivesIn(days);
  if (names.length === 0) {
    return `<p class="empty">The guard keeps each day's writes here once it has run a day.</p>`;
  }
  const said = names.flatMap((name) => {
    const which = names.length === 1 ? "the drive" : `\`${name}\``;
    return [writtenOf(days, name, which), wearOf(days, name, which)];
  });
  return `${said.join("")}${swappedSaid(days)}`;
}

/** One kind of root that keeps the store: what it's for, who makes it, and what it keeps. */
function keeperOf(keeper: Keeper, whole: number): string {
  const scale = whole === 0 ? 0 : GAUGE.wide / whole;
  const alone = keeper.alone * scale;
  const shared = Math.min(keeper.shared * scale, GAUGE.wide - alone);
  const bar = `<svg class="gauge" viewBox="0 0 ${GAUGE.wide + 2} ${GAUGE.tall}" width="${GAUGE.wide + 2}" height="${GAUGE.tall}" aria-hidden="true"><path class="track" d="M0 8H${GAUGE.wide}"/><rect class="held" x="0" y="5.5" width="${px(alone)}" height="5"/><rect class="with" x="${px(alone + 0.5)}" y="6" width="${px(Math.max(0, shared - 1))}" height="4"/></svg>`;
  // What it's for, or else its kind's name, which is all the guard's own two kinds have.
  const what = capital(keeper.whatFor || keeper.name || "roots their machine says nothing of");
  const by = keeper.madeBy === "" ? "" : `<span class="by">made by ${coded(keeper.madeBy)}</span>`;
  const roots = `${counted(keeper.roots)} root${keeper.roots === 1 ? "" : "s"}`;
  return `<li><span class="what"><span class="nm">${coded(what)}</span>${by}</span><span class="roots">${roots}</span>${bar}<span class="keeps"><span class="figure">${gib(keeper.alone)}</span> <span class="unit">GiB</span> alone<span class="with-others"> · <span class="figure">${gib(keeper.shared)}</span> with others</span></span></li>`;
}

/** What keeps the Nix store, in totals and kind by kind, or that the guard read none. */
function storesOf(store: Store | null, now: number): string {
  if (store === null) {
    return `<p class="empty">The guard reads what keeps the Nix store with the night's count, and has read none yet.</p>`;
  }
  const taken = `in ${counted(store.paths)} paths of the Nix store. No root keeps ${size(store.unrooted)} of it, in ${counted(store.unrootedPaths)} paths: the most a collection would take.`;
  const note = `As the guard read it ${when(store.at, now)}. The sizes are Nix's own, of each path unpacked, so they say which kind to look at, not what letting one go would free.`;
  const rows = store.keepers.map((keeper) => keeperOf(keeper, store.bytes)).join("");
  const beside = store.shared > 0 ? `More than one kind keeps ${size(store.shared)}.` : "";
  const list = rows === "" ? "" : `<ul class="keepers">${rows}</ul>`;
  const sum = beside === "" ? "" : `<p class="sum">${escaped(beside)}</p>`;
  const whole = tally({ counted: size(store.bytes), each: "unpacked", words: taken, note });
  return `${whole}${list}${sum}`;
}

export { caveatOf, linesOf, logOf, notesOf, rowOf, storesOf, sumOf };

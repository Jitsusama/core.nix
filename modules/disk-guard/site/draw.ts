// The disk's page under its hold, as markup: the manifest's rows, one a
// class, each a fold that opens on what the class is for and what it
// shares; the sum under them and the disk's own lines; the log of what the
// drives were written and how worn they are; and what keeps the Nix store.
// A row's state is its mark's shape, its gauge and its words together,
// never a colour alone. Every word read from a record is escaped before it
// reaches the page.

import { escaped } from "./hold.ts";
import type { Day, Drive, Keeper, Peak, Store } from "./kept.ts";
import type { Account, Cargo, Mark } from "./model.ts";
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
/** The words for which drive, where a machine has more than one. */
const ORDINALS = ["first", "second", "third", "fourth"];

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
    const said =
      account.countedAt === null
        ? "Everything the disk stores that no class has counted, which is all of it until the guard counts."
        : "What the disk stores that no class has counted: written since the count, until the next.";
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

/** One row of the manifest, as the markup inside its list item; `open` keeps its fold open. */
function rowOf(row: Cargo, account: Account, open: boolean): string {
  const may =
    row.may === null
      ? ""
      : `<span class="may">may hold <span class="figure">${gib(row.may)}</span></span>`;
  return `<details${open ? " open" : ""}>
<summary>${markOf(row)}<span class="nm" translate="no">${escaped(row.name)}</span><span class="holds"><span class="figure">${gib(row.holds)}</span> <span class="unit">GiB</span></span>${gaugeOf(row)}<span class="against">${may}<span class="says">${escaped(standingSaid(row))}</span></span><svg class="turn" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5"/></svg></summary>
<dl class="facts">${factsOf(row, account)}</dl>
</details>`;
}

/** The manifest's sum: what's in the hold and what's open make the disk. */
function sumOf(account: Account): string {
  const figure = (bytes: number): string => `<span class="figure">${escaped(size(bytes))}</span>`;
  return `${figure(account.used)} in the hold and ${figure(account.free)} open make the disk's ${figure(account.size)}.`;
}

/** What a line of the disk's use is held to, and since when it's been passed. */
function markSaid(mark: Mark, account: Account): string {
  const set = `${size(mark.may)}, ${setPoint(mark.may, account.size)} of the disk.`;
  const stands =
    mark.over > 0
      ? ` The disk is past it by ${size(mark.over)}. ${sinceSaid(mark)}`
      : ` The disk is under it by ${size(mark.may - account.used)}.`;
  return escaped(`${set}${stands}`.trim());
}

/** The disk's own lines, which sum to its size, and the two lines its use is held to. */
function linesOf(account: Account): string {
  const rows = account.lines
    .map(
      (line) =>
        `<tr><th scope="row">${escaped(line.name)}</th><td class="figure">${escaped(size(line.bytes))}</td><td class="figure">${share(line.bytes, account.size)}</td></tr>`,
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

/** What stands over the rows when the classes can't be judged or aren't counted, or nothing. */
function caveatOf(account: Account): string {
  if (account.unjudged !== null) {
    return `What this machine holds the disk to couldn't be read, so nothing here is judged against it: ${escaped(account.unjudged)}`;
  }
  if (account.countedAt === null) {
    return "The guard hasn't counted this disk's classes yet. It counts a Btrfs disk by night, once its machine declares classes.";
  }
  return "";
}

/** What the count had to say of the machine's declaration, each as it said it. */
function notesOf(account: Account): string {
  return account.notes.map((note) => `<li>${escaped(note)}</li>`).join("");
}

/** The newest reading of what `pick` reads off a drive, over the days kept, and its day. */
function latest<Value>(
  days: readonly Day[],
  drive: number,
  pick: (drive: Drive) => Value | null,
): { readonly value: Value; readonly day: string } | undefined {
  for (const day of [...days].reverse()) {
    const told = day.drives[drive];
    const value = told === undefined ? null : pick(told);
    if (value !== null) {
      return { value, day: day.day };
    }
  }
  return undefined;
}

/** The days' chart for one drive: a bar a day, its swapped-out part marked, the newest open. */
function chartOf(days: readonly Day[], drive: number): string {
  const kept = days.slice(-CHART.days);
  const most = Math.max(1, ...kept.map((day) => day.drives[drive]?.written ?? 0));
  const slot = Math.min(CHART.widest, CHART.wide / Math.max(1, kept.length));
  const wide = slot * kept.length;
  const room = CHART.tall - CHART.foot - 2;
  const floor = CHART.tall - CHART.foot;
  const bars = kept
    .map((day, at) => {
      const written = day.drives[drive]?.written ?? 0;
      const tall = (written / most) * room;
      const swapped = (Math.min(day.swappedOut, written) / most) * room;
      const x = at * slot + 2;
      const newest = at === kept.length - 1 && kept.length > 1 ? " newest" : "";
      return `<rect class="day${newest}" x="${px(x)}" y="${px(floor - tall)}" width="${px(slot - 4)}" height="${px(tall)}"/><rect class="swapped" x="${px(x)}" y="${px(floor - swapped)}" width="${px(slot - 4)}" height="${px(swapped)}"/>`;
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
  const [figure = "0", unit = ""] = count.counted.split(" ");
  const said = [unit, count.each ?? ""].filter((word) => word !== "").join(" ");
  return `<div class="tally"><p class="number">${escaped(figure)} <span class="unit">${escaped(said)}</span></p><div><p>${escaped(count.words)}</p>${count.drawn ?? ""}<p class="note">${escaped(count.note)}</p></div></div>`;
}

/** What one drive was written, a day, and at the most. */
function writtenOf(days: readonly Day[], drive: number, which: string): string {
  const told = days.flatMap((day) => {
    const written = day.drives[drive]?.written;
    return written === undefined ? [] : [{ day, written }];
  });
  const newest = told.at(-1);
  if (newest === undefined) {
    return "";
  }
  const before = told.slice(0, -1);
  const swapped =
    newest.day.swappedOut > 0
      ? `, of which ${size(newest.day.swappedOut)} was memory swapped out`
      : "";
  const on = `On ${dayOf(newest.day.day)}`;
  const chart = chartOf(days, drive);
  if (before.length === 0) {
    const words = `written to ${which} on ${dayOf(newest.day.day)}, the one day kept${swapped}.`;
    return tally({ counted: size(newest.written), words, drawn: chart, note: "Days are UTC's." });
  }
  const sum = before.reduce((bytes, each) => bytes + each.written, 0);
  const most = before.reduce((one, other) => (other.written > one.written ? other : one));
  const kept = before.length === 1 ? "the day" : `the ${inWords(before.length)} days`;
  const words = `written to ${which} over ${kept} kept before the newest, and ${size(most.written)} at the most, on ${dayOf(most.day.day)}.`;
  const note = `${on}, the newest day kept, ${size(newest.written)}${swapped}. Days are UTC's.`;
  return tally({ counted: size(sum / before.length), each: "a day", words, drawn: chart, note });
}

/** How worn one drive says it is, where it has said. */
function wearOf(days: readonly Day[], drive: number, which: string): string {
  const used = latest(days, drive, (told) => told.usedPercent);
  if (used === undefined) {
    return "";
  }
  const life = latest(days, drive, (told) => told.writtenInLife);
  const hours = latest(days, drive, (told) => told.hoursOn);
  const after = [
    life === undefined ? "" : `${size(life.value)} written`,
    hours === undefined ? "" : `${counted(hours.value)} hours powered on`,
  ].filter((said) => said !== "");
  const words = `of ${which}'s rated life is used${after.length === 0 ? "" : `, after ${after.join(" in ")}`}.`;
  const worn = Math.min(100, used.value);
  const bar = `<svg class="wear" viewBox="0 0 ${CHART.wide} 16" width="${CHART.wide}" height="16" aria-hidden="true"><path class="track" d="M0 8H${CHART.wide}"/><rect class="held" x="0" y="5.5" width="${px((worn / 100) * CHART.wide)}" height="5"/><path class="its-line" d="M${CHART.wide - 0.5} 1.5v13"/></svg>`;
  const note = `As the drive last said of itself, on ${dayOf(used.day)}.`;
  return tally({ counted: String(used.value), each: "in a hundred", words, drawn: bar, note });
}

/** The log: what each drive was written and how worn it is, or that no day is kept yet. */
function logOf(account: Account): string {
  const drives = Math.max(0, ...account.days.map((day) => day.drives.length));
  if (drives === 0) {
    return `<p class="empty">The guard keeps each day's writes here once it has run a day.</p>`;
  }
  const said: string[] = [];
  for (let drive = 0; drive < drives; drive += 1) {
    const which = drives === 1 ? "the drive" : `the ${ORDINALS[drive] ?? `${drive + 1}th`} drive`;
    said.push(writtenOf(account.days, drive, which), wearOf(account.days, drive, which));
  }
  return said.join("");
}

/** One kind of root that keeps the store: what it's for, who makes it, and what it keeps. */
function keeperOf(keeper: Keeper, whole: number): string {
  const scale = whole === 0 ? 0 : GAUGE.wide / whole;
  const alone = keeper.alone * scale;
  const shared = Math.min(keeper.shared * scale, GAUGE.wide - alone);
  const bar = `<svg class="gauge" viewBox="0 0 ${GAUGE.wide + 2} ${GAUGE.tall}" width="${GAUGE.wide + 2}" height="${GAUGE.tall}" aria-hidden="true"><path class="track" d="M0 8H${GAUGE.wide}"/><rect class="held" x="0" y="5.5" width="${px(alone)}" height="5"/><rect class="with" x="${px(alone + 0.5)}" y="6" width="${px(Math.max(0, shared - 1))}" height="4"/></svg>`;
  const what =
    keeper.whatFor === "" ? "Roots their machine says nothing of" : capital(keeper.whatFor);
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
  const beside = [
    store.shared > 0 ? `More than one kind keeps ${size(store.shared)}.` : "",
    store.moreRoots > 0
      ? `${capital(inWords(store.moreRoots))} more root${store.moreRoots === 1 ? "" : "s"} that no kind names keep${store.moreRoots === 1 ? "s" : ""} ${size(store.moreAlone)} alone.`
      : "",
  ].filter((said) => said !== "");
  const list = rows === "" ? "" : `<ul class="keepers">${rows}</ul>`;
  const sum = beside.length === 0 ? "" : `<p class="sum">${escaped(beside.join(" "))}</p>`;
  const whole = tally({ counted: size(store.bytes), each: "unpacked", words: taken, note });
  return `${whole}${list}${sum}`;
}

export { caveatOf, linesOf, logOf, notesOf, rowOf, storesOf, sumOf };

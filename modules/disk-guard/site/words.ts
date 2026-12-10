// The words the disk's page says a disk in: its sizes as the guard's own
// command says them (`shown`, modules/disk-guard/src/units.rs), in binary
// units to a tenth with no comma and a tie rounded to the even digit, so
// the page and `disk-guard account` agree to the digit and a budget set as
// 135 GiB reads as 135; the moments its figures were read and counted; and
// the sentence that opens the page. Nothing here touches the page, so every
// case is proven in node.

import {
  type Account,
  atLine,
  type Cargo,
  foldersPast,
  judged,
  type Mark,
  overOf,
} from "./model.ts";

const GIB = 2 ** 30;
/** The units a size is said in, the largest it fills first, as the guard's `shown` has them. */
const UNITS: readonly (readonly [number, string])[] = [
  [2 ** 40, "TiB"],
  [GIB, "GiB"],
  [2 ** 20, "MiB"],
  [2 ** 10, "KiB"],
];
/** A count older than this, in seconds, missed a night: a day and a half. */
const STALE_AFTER = 36 * 3600;
const DAY = 86_400;
const MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
/** The words of numbers up to ten, as a sentence says them. */
const WORDS = "no one two three four five six seven eight nine ten".split(" ");
/** A sentence's first letter. */
const FIRST = /^./u;
/** Each third digit from the right, where a thousands' comma goes. */
const THOUSANDS = /\B(?=(\d{3})+(?!\d))/gu;
const DAY_SAID = /^(\d{4})-(\d{2})-(\d{2})$/u;

/**
 * `value` to a tenth, as Rust's `{:.1}` writes it and so as the guard's command does:
 * no comma, and a value exactly between two tenths, which only a quarter or three
 * quarters is, rounded to the even one, where `toFixed` alone would round it up.
 */
function tenth(value: number): string {
  const quarters = value * 4;
  if (!Number.isInteger(quarters) || quarters % 2 === 0) {
    return value.toFixed(1);
  }
  const under = Math.floor(value * 10);
  return ((under % 2 === 0 ? under : under + 1) / 10).toFixed(1);
}

/** `value` to a tenth with its thousands parted by a comma, for a column of the page's own. */
function parted(value: number): string {
  const [whole = "0", part = "0"] = tenth(value).split(".");
  return `${whole.replace(THOUSANDS, ",")}.${part}`;
}

/** A whole count, its thousands parted by a comma. */
function counted(count: number): string {
  return String(Math.round(count)).replace(THOUSANDS, ",");
}

/** `words` with their first letter a capital, to open a sentence. */
function capital(words: string): string {
  return words.replace(FIRST, (first) => first.toUpperCase());
}

/** `count` as a sentence says it: a word to ten, a numeral past. */
function inWords(count: number): string {
  return WORDS[count] ?? counted(count);
}

/** A number of bytes as the guard says one: "143.3 GiB", "1010.0 MiB", "0 B". */
function size(bytes: number): string {
  const unit = UNITS.find(([least]) => bytes >= least);
  return unit === undefined ? `${Math.round(bytes)} B` : `${tenth(bytes / unit[0])} ${unit[1]}`;
}

/**
 * A number of bytes in GiB alone, for a column of them: "143.3", "1,907.3", "0" for
 * nothing, and "under 0.1" for what a tenth would round away. A sentence takes it only
 * for an amount of a twentieth of a GiB or more, which those two never are: nearer its
 * line than that, a thing is said as at it.
 */
function gib(bytes: number): string {
  if (bytes === 0) {
    return "0";
  }
  return bytes / GIB < 0.05 ? "under 0.1" : parted(bytes / GIB);
}

/** A measured share of a whole, to a tenth of a percent, as the guard says one. */
function share(part: number, whole: number): string {
  return whole === 0 ? "0%" : `${((part / whole) * 100).toFixed(1)}%`;
}

/** A share that was set rather than measured, which gains no zero: "70%". */
function setPoint(part: number, whole: number): string {
  return share(part, whole).replace(".0%", "%");
}

/** The clock's hour and minute at `at`, in seconds since 1970, locally. */
function clock(at: number): string {
  const moment = new Date(at * 1000);
  const hours = String(moment.getHours()).padStart(2, "0");
  return `${hours}:${String(moment.getMinutes()).padStart(2, "0")}`;
}

/** How many midnights lie between `at` and `now`, both in seconds, locally. */
function nightsBetween(at: number, now: number): number {
  const midnight = (seconds: number): number => new Date(seconds * 1000).setHours(0, 0, 0, 0);
  return Math.round((midnight(now) - midnight(at)) / (DAY * 1000));
}

/** When `at` was, to follow a verb: "at 06:32", "yesterday at 06:32", "on 7 Dec at 06:32". */
function when(at: number, now: number): string {
  const nights = nightsBetween(at, now);
  if (nights === 0) {
    return `at ${clock(at)}`;
  }
  if (nights === 1) {
    return `yesterday at ${clock(at)}`;
  }
  const day = new Date(at * 1000);
  const year =
    day.getFullYear() === new Date(now * 1000).getFullYear() ? "" : ` ${day.getFullYear()}`;
  return `on ${day.getDate()} ${MONTHS[day.getMonth()]}${year} at ${clock(at)}`;
}

/** A day the guard kept, "2026-12-08", as "8 Dec"; said as written where it isn't one. */
function dayOf(day: string): string {
  const [, , month, date] = DAY_SAID.exec(day) ?? [];
  const named = MONTHS[Number(month) - 1];
  return named === undefined ? day : `${Number(date)} ${named}`;
}

/** Whether the classes' count is old enough to have missed a night. */
function stale(account: Account, now: number): boolean {
  return account.countedAt !== null && now - account.countedAt > STALE_AFTER;
}

/** How many nights old a count is, in words: "three nights". */
function nightsOld(countedAt: number, now: number): string {
  const nights = Math.max(1, nightsBetween(countedAt, now));
  return `${inWords(nights)} night${nights === 1 ? "" : "s"}`;
}

/**
 * The two moments the page's figures come from, on its face: when the disk
 * itself was read, and when its classes were counted, with how old that
 * count is once it has missed a night. Both are said against `now`, so they
 * are said again as it moves: "at 14:04" is yesterday's once midnight passes.
 */
function stamps(account: Account, now: number): string {
  const read = account.readAt === null ? "Disk read" : `Disk read ${when(account.readAt, now)}`;
  if (account.countedAt === null) {
    return `${read} · ${account.btrfs ? "classes not yet counted" : "classes not counted"}`;
  }
  const old = stale(account, now) ? `, ${nightsOld(account.countedAt, now)} ago` : "";
  return `${read} · classes counted ${when(account.countedAt, now)}${old}`;
}

/** The page's sentence, as a lead and its turn. */
interface Headline {
  readonly lead: string;
  readonly turn: string;
}

/** How full the disk is, and what is over: the sentence the page opens on. */
function headline(account: Account): Headline {
  const lead = `${share(account.used, account.size)} full,`;
  const over = overOf(account).length;
  const folders = foldersPast(account);
  if (account.line !== null && account.line.over > 0) {
    return { lead, turn: "past your line." };
  }
  if (over > 0) {
    return { lead, turn: `${inWords(over)} over.` };
  }
  if (folders > 0) {
    return { lead, turn: `${inWords(folders)} folder${folders === 1 ? "" : "s"} over.` };
  }
  if (account.unjudged) {
    return { lead, turn: "held to no line." };
  }
  // Only a Btrfs disk is counted, so only one waits for a count.
  if (account.countedAt === null && account.btrfs) {
    return { lead, turn: "not yet counted." };
  }
  if (judged(account)) {
    return { lead, turn: "all within." };
  }
  return { lead, turn: account.line === null ? "held to no line." : "under your line." };
}

/** What the disk holds against Joel's line, in a sentence. */
function againstTheLine(account: Account): string {
  const { line, used } = account;
  if (line === null) {
    return `The disk holds ${size(used)} of its ${size(account.size)}.`;
  }
  const set = setPoint(line.may, account.size);
  // Nearer the line than a tenth can say, to either side, is at it: never "0 under".
  if (atLine(used, line.may)) {
    return `The disk holds ${size(used)}, at your ${set} line.`;
  }
  return line.over > 0
    ? `The disk holds ${size(used)}, ${gib(line.over)} past your ${set} line.`
    : `The disk holds ${size(used)}, ${gib(line.may - used)} under your ${set} line.`;
}

/** How the classes stand against what each may hold, in a sentence, or nothing to say. */
function againstTheirOwn(account: Account): string {
  if (account.unjudged) {
    return "What its machine holds it to couldn't be read, so no class is judged.";
  }
  if (account.countedAt === null) {
    return account.btrfs
      ? "Its classes aren't counted yet: the guard counts them by night, once its machine declares some."
      : "Its classes aren't counted: the guard counts a Btrfs disk's, and this isn't one.";
  }
  const over = overOf(account);
  const [worst] = over;
  if (worst === undefined) {
    return judged(account) ? "Every class is within what it may hold." : "";
  }
  const by = `by ${size(worst.over)}`;
  // The sentence over this one counts them, but for a disk past its own line, which leads.
  if (account.line !== null && account.line.over > 0) {
    return over.length === 1
      ? `One class is past its own line too: ${worst.name}, ${by}.`
      : `${capital(inWords(over.length))} classes are past their own too, ${worst.name} furthest, ${by}.`;
  }
  return over.length === 1
    ? `Past its own line: ${worst.name}, ${by}.`
    : `Furthest past its own: ${worst.name}, ${by}.`;
}

/**
 * The line under the sentence: the disk against Joel's line, its classes against theirs,
 * then one thing more at most, so the lede keeps to the lines its box holds: that the count
 * has missed a night, or else that folders are past their own lines too.
 */
function lede(account: Account, now: number): string {
  const folders = foldersPast(account);
  const said = [againstTheLine(account), againstTheirOwn(account)];
  if (account.countedAt !== null && stale(account, now)) {
    said.push(`The count is ${nightsOld(account.countedAt, now)} old.`);
  } else if (folders > 0 && overOf(account).length > 0) {
    said.push(
      folders === 1
        ? "One folder is past its own line too."
        : `${capital(inWords(folders))} folders are past their own lines too.`,
    );
  }
  return said.filter((sentence) => sentence !== "").join(" ");
}

/** How a row stands against what it may hold: over, within or held to nothing. */
type Standing = "over" | "within" | "unheld";

function standingOf(row: Cargo): Standing {
  if (row.may === null) {
    return "unheld";
  }
  return row.over > 0 ? "over" : "within";
}

/**
 * A row's state in words, with by how much: never a colour alone. A class within its line
 * with folders past theirs says the folders, which the fold then counts.
 */
function standingSaid(row: Cargo): string {
  if (row.may === null) {
    return "no line set";
  }
  if (row.over > 0) {
    return `over by ${gib(row.over)}`;
  }
  const past = row.each?.past.length ?? 0;
  if (past > 0) {
    return `within, ${past === 1 ? "one folder" : `${inWords(past)} folders`} over`;
  }
  // Nearer its line than a tenth can say, to either side, is at it: never "under 0.1".
  return atLine(row.holds, row.may)
    ? "at its line"
    : `within, ${gib(row.may - row.holds)} to spare`;
}

/** Since when the disk's use has been past `mark`, as far as the days kept say. */
function sinceSaid(mark: Mark): string {
  const { since } = mark;
  if (since === null) {
    return "";
  }
  if ("within" in since) {
    const after =
      since.after === 0
        ? ""
        : `, and past it on ${since.after === 1 ? "the one day" : `each of the ${since.after} days`} kept since`;
    return `Last within it on ${dayOf(since.within)}${after}.`;
  }
  return since.days === 1
    ? `Past it on ${dayOf(since.oldest)}, the one day its use is kept for.`
    : `Past it on each of the ${since.days} days its use is kept for, the oldest ${dayOf(since.oldest)}.`;
}

export type { Headline, Standing };
export {
  capital,
  counted,
  dayOf,
  gib,
  headline,
  inWords,
  lede,
  setPoint,
  share,
  sinceSaid,
  size,
  stale,
  stamps,
  standingOf,
  standingSaid,
  when,
};

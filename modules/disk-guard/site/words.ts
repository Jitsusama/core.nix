// The words the disk's page says a disk in: its sizes as the guard's own
// command says them (`shown`, modules/disk-guard/src/units.rs), in binary
// units to a tenth with no comma and a tie rounded to the even digit, so
// the page and `disk-guard account` agree to the digit and a budget set as
// 135 GiB reads as 135; the moments its figures were read and counted; how a
// row stands against its line; which disk the page's address names; and
// what the page says of a daemon it never heard. Nothing here touches the
// page, so every case is proven in node.

import type { Standing } from "../../local-sites/kit/feed.ts";
import { said } from "../../local-sites/kit/status.ts";
import { atLine, type Cargo, type Mark, TWENTIETH } from "./model.ts";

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
 * for an amount of a twentieth of a GiB or more, which those two never are, through `margin`.
 */
function gib(bytes: number): string {
  if (bytes === 0) {
    return "0";
  }
  return bytes / GIB < 0.05 ? "under 0.1" : parted(bytes / GIB);
}

/**
 * How far over or under its line a sentence says a thing is: in GiB alone from a
 * twentieth of one up, as the columns beside it are, and as a size with its unit under
 * that, where a tenth of a GiB would round it away. Only a line far under a GiB leaves
 * room for so little: nearer a larger line than that, a thing is said as at it.
 */
function margin(bytes: number): string {
  return bytes < TWENTIETH ? size(bytes) : gib(bytes);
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
  const then = new Date(at * 1000);
  const hours = String(then.getHours()).padStart(2, "0");
  return `${hours}:${String(then.getMinutes()).padStart(2, "0")}`;
}

/** How many midnights lie between `at` and `now`, both in seconds, locally. */
function nightsBetween(at: number, now: number): number {
  const midnight = (seconds: number): number => new Date(seconds * 1000).setHours(0, 0, 0, 0);
  return Math.round((midnight(now) - midnight(at)) / (DAY * 1000));
}

/**
 * When `at` was, as a value beside its label: "06:32" today, "yesterday, 06:32", and
 * "7 Dec, 06:32" before that, with the year where it isn't this one. It is said against
 * `now`, so it is said again as that moves: "14:04" is yesterday's once midnight passes.
 */
function moment(at: number, now: number): string {
  const nights = nightsBetween(at, now);
  if (nights === 0) {
    return clock(at);
  }
  if (nights === 1) {
    return `yesterday, ${clock(at)}`;
  }
  const day = new Date(at * 1000);
  const year =
    day.getFullYear() === new Date(now * 1000).getFullYear() ? "" : ` ${day.getFullYear()}`;
  return `${day.getDate()} ${MONTHS[day.getMonth()]}${year}, ${clock(at)}`;
}

/** A day the guard kept, "2026-12-08", as "8 Dec"; said as written where it isn't one. */
function dayOf(day: string): string {
  const [, , month, date] = DAY_SAID.exec(day) ?? [];
  const named = MONTHS[Number(month) - 1];
  return named === undefined ? day : `${Number(date)} ${named}`;
}

/**
 * A day the guard kept as the page says it, "8 Dec UTC". The guard keeps its days by the
 * day in UTC, as its own command says of them, and the page's moments are by this
 * machine's clock, so every day the page names says whose it is: west of UTC such a day
 * ends in the evening. One that isn't a day is said as written, with no clock's name.
 */
function keptDay(day: string): string {
  const named = dayOf(day);
  return named === day ? day : `${named} UTC`;
}

/**
 * The kept days from `first` to `last` as a strip's span is said: "1 to 10 Dec UTC", "28
 * Nov to 3 Dec UTC". The span's last says whose clock both are by, so where either is no
 * day each is said as it would be alone, and that is tried first: a day written as the
 * page would say one reads like the day beside it, and is none, so the day beside it
 * keeps its clock. Nothing outside this file says a day the guard kept but through this
 * and keptDay, so none can be said with no clock.
 */
function keptSpan(first: string, last: string): string {
  const [from, to] = [dayOf(first), dayOf(last)];
  if (from === first || to === last) {
    return first === last ? keptDay(last) : `${keptDay(first)} to ${keptDay(last)}`;
  }
  if (from === to) {
    return keptDay(last);
  }
  const [date, month] = from.split(" ");
  return `${month !== undefined && to.endsWith(` ${month}`) ? date : from} to ${to} UTC`;
}

/** How many nights old a count is, in words: "three nights". */
function nightsOld(countedAt: number, now: number): string {
  const nights = Math.max(1, nightsBetween(countedAt, now));
  return `${inWords(nights)} night${nights === 1 ? "" : "s"}`;
}

/**
 * When the classes were counted, as a value beside its label, with how old the count is
 * once it has missed a night: "yesterday, 23:32", "7 Dec, 23:32, three nights ago".
 */
function countedSaid(countedAt: number, now: number): string {
  const old = now - countedAt > STALE_AFTER ? `, ${nightsOld(countedAt, now)} ago` : "";
  return `${moment(countedAt, now)}${old}`;
}

/**
 * That the classes' count has missed a night, as a sentence of its own, or nothing while
 * it is fresh or was never made: "Classes counted three nights ago." It stands where the
 * reader needn't open a row for it, as the rows are that old and the disk's figures aren't.
 */
function missedSaid(countedAt: number | null, now: number): string {
  if (countedAt === null || now - countedAt <= STALE_AFTER) {
    return "";
  }
  return `Classes counted ${nightsOld(countedAt, now)} ago.`;
}

/**
 * A row's state in words, with by how much: never a colour alone. A class within its line
 * with folders past theirs says the folders, which the row then draws once opened. A
 * class told with no name is told no line either, whether or not its machine set one.
 * Where the lines went unread, as `unjudged` says, a class is held to one the page
 * couldn't read: it is not judged, and never said to have none.
 */
function standingSaid(row: Cargo, unjudged = false): string {
  if (row.over > 0) {
    return `over by ${margin(row.over)}`;
  }
  // A folder may be held to a line where its class is held to none.
  const past = row.each?.past.length ?? 0;
  if (past > 0) {
    return past === 1
      ? "one folder is past its own line"
      : `${inWords(past)} folders are past their own lines`;
  }
  if (row.may === null) {
    if (unjudged && row.kind === "class") {
      return "not judged";
    }
    return row.named ? "no line set" : "no line told";
  }
  // Nearer its line than a tenth can say, to either side, is at it: never "under 0.1".
  return atLine(row.holds, row.may) ? "at its line" : `${margin(row.may - row.holds)} to spare`;
}

/**
 * Since when the disk's use has been past `mark`, as far as the days kept say. `what` names
 * the line, since the hold says your line's days and the guard's budget's under the same
 * facts, where «it» would read as whichever was said last, and `it` is what the line is
 * called once named: «both» where `what` names two. Each day is said as a day the guard
 * kept (keptDay).
 */
function sinceSaid(mark: Mark, what: string, it = "it"): string {
  const { since } = mark;
  if (since === null) {
    return "";
  }
  if ("within" in since) {
    const after =
      since.after === 0
        ? ""
        : `, and past ${it} on ${since.after === 1 ? "the one day" : `each of the ${since.after} days`} kept since`;
    return `Last within ${what} on ${keptDay(since.within)}${after}.`;
  }
  return since.days === 1
    ? `Past ${what} on ${keptDay(since.oldest)}, the one day the disk's use is kept for.`
    : `Past ${what} on each of the ${since.days} days the disk's use is kept for, the oldest ${keptDay(since.oldest)}.`;
}

/** The two lines the disk's use is held to, as the hold names each. */
const YOUR_LINE = "your line";
const THE_BUDGET = "the guard's budget";

/**
 * The sentences of days the hold says under its facts: your line's and then the guard's
 * budget's, each by its name, of whichever the disk's use is past, and an empty one, which
 * the hold draws nothing of, for a line it is within, at, or held to none. Where the two
 * would differ by the name alone, the record telling the same days of both, they read as
 * one said twice, so one sentence says those days of both.
 */
function daysSaid(line: Mark | null, budget: Mark | null): readonly string[] {
  const days = (mark: Mark | null, what: string, it?: string): string =>
    mark !== null && mark.over > 0 ? sinceSaid(mark, what, it) : "";
  const both = `${YOUR_LINE} and ${THE_BUDGET}`;
  const once = days(line, both, "both");
  if (once !== "" && once === days(budget, both, "both")) {
    return [once];
  }
  return [days(line, YOUR_LINE), days(budget, THE_BUDGET)];
}

/** `names` as a sentence lists them: "a", "a and b", "a, b and c". */
function listed(names: readonly string[]): string {
  const last = names.at(-1) ?? "";
  return names.length < 2 ? last : `${names.slice(0, -1).join(", ")} and ${last}`;
}

/** The part of the page's address that names a disk, before its mount. */
const DISK = "#disk=";
/**
 * The longest name the address may give a disk, in the units a string counts. A path is
 * 4,096 bytes at the most where the kernel takes one, and each such unit is a byte of it
 * or more, so no mount is refused for its length, and one test bounds what every later
 * reading of the name costs.
 */
const NAME_MOST = 4096;
/**
 * What no name the address gives a disk may hold: a control (Cc), a mark of format (Cf),
 * the overrides and isolates of direction among them, or a line break (Zl, Zp). None
 * shows as itself, and an override of direction turns what follows it to the end of the
 * line the name is said on: the rest of the name, and the page's own full stop in among
 * its letters. The sentence after that line is a block apart, and stands as written
 * either way.
 */
const UNSEEN = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;
/**
 * The slashes a name ends on, tried only where a run of them opens, so a name of nothing
 * but slashes is read once and no more.
 */
const ENDING = /(?<!\/)\/+$/u;

/**
 * The mount `hash` names, or nothing where it names no disk or one that can't be read. A
 * disk is mounted at a path from the root, so a name names one only where it opens on
 * `/`, is no longer than a path can be and holds no character of UNSEEN's four
 * categories. Those are not every character a reader can't see: a variation selector
 * passes, and so does a space at a name's end, so a name that reads letter for letter as
 * a told disk's may still be none's, and be said back as a disk with no account. The
 * address is anyone's to write, and these bound what a link can do with it. They refuse
 * no link its words: a name that passes them is a link's choosing all the same, and
 * where the daemon tells no disk of it the page says it back in its outline's place, cut
 * (`mountSaid`), with the account off the page until the reader follows a link to a
 * disk that is told or the address comes to hold no fragment, or an empty one
 * (`wantedAt`). Any other name leaves the page as it is, with none named. The daemon
 * keys a disk by the kernel's spelling of its mount, which ends on no slash, so the
 * slashes a name ends on are dropped, `/` itself kept: `#disk=/home/` names `/home`, and
 * never a disk not told beside a link to the one it is.
 */
function namedBy(hash: string): string | undefined {
  if (!hash.startsWith(DISK)) {
    return undefined;
  }
  try {
    const mount = decodeURIComponent(hash.slice(DISK.length));
    const names = mount.startsWith("/") && mount.length <= NAME_MOST && !UNSEEN.test(mount);
    return names ? mount.replace(ENDING, "") || "/" : undefined;
  } catch {
    return undefined;
  }
}

/** The page's address for the disk at `mount`. */
function addressOf(mount: string): string {
  return `${DISK}${encodeURIComponent(mount)}`;
}

/**
 * The disk asked for once the page's address has come to be `hash`: `wanted` is the one
 * asked for until then, and `told` whether the page holds an account to show for it. An
 * address that names a disk asks for that one. Any other leaves the one asked for, as
 * the skip link's `#main` does, so following one never swaps the disk under the reader.
 * One alone forgets it: an address that has come to hold no fragment, or an empty one,
 * while the name asked for is of no disk the page holds an account of. That is a name the
 * daemon tells no disk of, and one it tells in a record the page couldn't read. The page
 * says such a name back as the disk its address names, and it was a link's to choose,
 * so it goes with the address that carried it, and the page shows the first disk, as a
 * load of that address would. The name is weighed so only as the address changes, and
 * not when an account goes later: a disk whose account the page held through an address
 * with no fragment stays the one asked for once its account goes. The page then says no
 * account of it, still as the disk its address names under an address that names none,
 * and shows it again once it is told again, where a load of that address would show the
 * first disk.
 */
function wantedAt(hash: string, wanted: string | undefined, told: boolean): string | undefined {
  return hash === "" && !told ? undefined : (namedBy(hash) ?? wanted);
}

/**
 * The most characters of a mount the page's address names that the page says back. The
 * name is whatever follows `#disk=` in a link from anywhere, of any length, and it is said
 * where the outline would stand. Sixty-four say whole any mount a machine is likely to have,
 * a disk mounted by its filesystem's own name of 36 characters under a folder of an
 * account's among them, and hold any other words to a few lines.
 */
const MOUNT_MOST = 64;

/**
 * `mount` as the page says it back: cut to MOUNT_MOST characters, never inside one, with
 * three stops where it was cut, as the daemons' own client cuts a daemon's words
 * (modules/daemon-serve/src/watch.rs, `bounded`).
 */
function mountSaid(mount: string): string {
  const characters = [...mount];
  return characters.length > MOUNT_MOST ? `${characters.slice(0, MOUNT_MOST).join("")}...` : mount;
}

/**
 * How the sites' server says a daemon it couldn't reach, the one reason it opens with the
 * socket it asks at, by its whole path: "<socket> doesn't answer: <why>", why being the
 * kernel's words for the connection it refused (modules/local-sites/src/upstream.rs).
 */
const UNREACHED = " doesn't answer: ";
/** How that line ends where the socket isn't there: the kernel's number for no such file. */
const NO_SOCKET = "(os error 2)";
/** The reason the kit gives a watch that broke with none said (modules/local-sites/kit/feed.ts). */
const UNSAID = "its daemon didn't answer";
/**
 * The server's reason for a daemon that took the connection and gave no answer in the time
 * its feed allows (modules/local-sites/src/upstream.rs, `UNANSWERED`). The live test reads
 * the foot over the real server, so these words and the server's can't part unseen.
 */
const SILENT = "the daemon took the connection and hasn't answered";

/**
 * Why the server couldn't reach the daemon, from its `reason` less the socket's path, or
 * nothing where the reason is no such line. Any other reason is one a daemon that was
 * reached gave, a refusal in its own words among them: it may hold any of the server's
 * words, and opens with no path.
 */
function unreached(reason: string | undefined): string | undefined {
  const at = reason?.indexOf(UNREACHED) ?? -1;
  if (reason === undefined || at < 0 || !reason.startsWith("/")) {
    return undefined;
  }
  return reason.slice(at + UNREACHED.length);
}

/**
 * Whether the server's `reason` for a daemon never heard says its socket isn't there: its
 * own line for a socket it couldn't reach, ending in the kernel's number for one that isn't
 * there, and no reason that merely holds those characters. A socket that refuses has
 * nobody listening behind it either, and is no such reason: its node stands, so the page
 * says of it that its daemon isn't answering.
 */
function noSocket(reason: string | undefined): boolean {
  return unreached(reason)?.endsWith(NO_SOCKET) ?? false;
}

/**
 * What the page says after "Not hearing the disk's account" of a daemon it never heard,
 * from the server's reason for it. Systemd holds the daemon's socket from login on every
 * machine that runs it, so a socket that isn't there is one of two machines: one that
 * imports the local sites without the daemon's module, which the workstation role brings
 * to every account, or one that has the daemon and whose socket is gone, as a socket unit
 * that stopped or failed takes its socket with it. The page can't tell the two apart, so
 * it says the one thing it knows, that the socket isn't there, and never that no daemon
 * runs. Any other reason is a socket that is there and gave no answer. The foot's line
 * says why
 * while the watch stands broken, and these words point at no line, since they stay while
 * the sites' server is away and that line says another thing.
 */
function unheardSaid(reason: string | undefined): string {
  return noSocket(reason)
    ? "Its daemon's socket isn't there, so there is no account to draw."
    : "Its daemon isn't answering on this machine.";
}

/**
 * What the page's middle says where the daemon's socket isn't there, of each machine that
 * may be, since the page can't tell which it is on: one without the daemon has no account
 * to show, and one with it has a unit to look at, named, since it is an account's own and
 * the machine's manager knows none of that name. The account is the one whose sites'
 * server drew this page, which on a machine with two logged in needn't be the reader's,
 * so it is said as that and never as «yours». It says where to look and nothing of how
 * the unit stands, since it can't know. The server tells the page each new reason its
 * watch is broken for, so a socket come back that refuses, or whose daemon hangs up,
 * moves the page to a daemon that isn't answering; a reason that changes again inside ten
 * seconds of the last told is told late, once the ten have passed. The unit named here
 * has systemd hold the socket, and a held socket takes a connection whether or not a
 * daemon comes to answer it. Such a try of the server's doesn't end while the socket is
 * held, but one left unanswered five seconds is told as a daemon that took the connection
 * and hasn't answered. So with that unit started and its daemon not answering, a page
 * goes on saying these words, or that it is reaching its daemon, only until the server
 * tells it so.
 * It names no command: a machine without the daemon needn't have the
 * guard's either. The unit is `systemd.user.sockets.disk-account` in the daemon's module,
 * and the live test is handed its name from that module, so the two can't part unseen.
 */
const NONE_HERE =
  "A machine without the daemon shows none. Where it is installed, the unit to look at is disk-account.socket, in the account that serves these pages.";
/** What the foot's line says with no disk drawn while the sites' server itself is away. */
const SERVER_AWAY = "Not reaching the sites' server. Trying again.";

/**
 * What the foot's line says of a watch that broke with no disk drawn, by the server's
 * `reason`. The kit's words for a feed that stopped end "This is how it stood then", and
 * here nothing stood; and the server's line for a socket it couldn't reach opens with the
 * socket's whole path, which takes lines a foot of one line keeps no room for. So the page
 * says why without the path, and where the socket isn't there only that no daemon is here
 * to reach, since the outline's place has said the rest. The kit's own reason for a watch that gave none says
 * nothing the line's opening hasn't, so nothing follows it; and the server's for a daemon
 * that took the connection and hasn't answered says of the daemon what the opening would,
 * so the foot says it once, as a sentence of its own: that the connection was made and
 * nothing came on it, in fewer words than the server's, since the skill's probe takes a line
 * of eight words with no figure in it for one that explains
 * (modules/theme/web/skill/rest.js). It counts runs of letters, so a contraction is two
 * words and the sentence is seven. Only the page's own sentences are kept under that count:
 * a reason of three words or more with no figure, said after "Its daemon isn't answering",
 * is past it, and no case holds such a line to the probe.
 */
function unheardStands(reason = UNSAID): string {
  if (reason === SILENT) {
    return "Connected, and its daemon hasn't answered.";
  }
  const why = unreached(reason);
  if (why === undefined) {
    return reason === UNSAID
      ? "Its daemon isn't answering."
      : `Its daemon isn't answering: ${reason}.`;
  }
  return why.endsWith(NO_SOCKET) ? "No daemon to reach here." : `Not reaching its daemon: ${why}.`;
}

/**
 * What the foot says of how live the page is, by the watch's `standing` and whether the
 * page holds `none` of any disk's account. With no account held, nothing stood to say
 * "how it stood then" of, so the page says a watch that broke and a server that went in
 * its own words, and the kit's stay wherever a figure is on the page. The server's reason
 * for a socket it couldn't reach reaches neither whole: its socket's path first takes
 * lines the foot keeps no room for. A disk asked for and not told still shows the others
 * as places to go, so only a page holding no account at all has nothing that stood.
 */
function footSaid(standing: Standing | undefined, none: boolean): string {
  if (standing === undefined) {
    return "Reaching its daemon.";
  }
  if (none && standing.state === "broken") {
    return unheardStands(standing.reason);
  }
  if (none && standing.state === "stale") {
    return SERVER_AWAY;
  }
  const why = unreached(standing.reason);
  return said(why === undefined ? standing : { ...standing, reason: why });
}

export {
  addressOf,
  capital,
  counted,
  countedSaid,
  daysSaid,
  keptDay,
  keptSpan,
  footSaid,
  inWords,
  listed,
  margin,
  missedSaid,
  moment,
  mountSaid,
  NONE_HERE,
  namedBy,
  noSocket,
  setPoint,
  share,
  sinceSaid,
  size,
  standingSaid,
  unheardSaid,
  unheardStands,
  wantedAt,
};

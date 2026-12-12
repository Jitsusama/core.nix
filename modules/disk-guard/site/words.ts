// The words the disk's page says a disk in: its sizes as the guard's own
// command says them (`shown`, modules/disk-guard/src/units.rs), in binary
// units to a tenth with no comma and a tie rounded to the even digit, so
// the page and `disk-guard account` agree to the digit and a budget set as
// 135 GiB reads as 135; the moments its figures were read and counted; the
// sentence that opens the page; and which disk the page's address names.
// Nothing here touches the page, so every case is proven in node.

import {
  type Account,
  atLine,
  type Cargo,
  foldersPast,
  judged,
  type Mark,
  overOf,
  TWENTIETH,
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
    ? `The disk holds ${size(used)}, ${margin(line.over)} past your ${set} line.`
    : `The disk holds ${size(used)}, ${margin(line.may - used)} under your ${set} line.`;
}

/**
 * How the classes stand against what each may hold, in a sentence, or nothing to say.
 * It counts and names classes alone: the rows beside them are `besideTheirs` to say.
 */
function againstTheirOwn(account: Account): string {
  if (account.unjudged) {
    return "What its machine holds it to couldn't be read, so no class is judged.";
  }
  if (account.countedAt === null) {
    return account.btrfs
      ? "Its classes aren't counted yet: the guard counts them by night, once its machine declares some."
      : "Its classes aren't counted: the guard counts a Btrfs disk's, and this isn't one.";
  }
  const classes = account.cargo.filter((row) => row.kind === "class");
  const over = overOf(account).filter((row) => row.kind === "class");
  const [worst] = over;
  if (worst === undefined) {
    const held = classes.some((row) => row.may !== null);
    return held ? "Every class is within what it may hold." : "";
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
 * The rows beside the classes that are past what they may hold, what none has counted
 * and what classes share, each by its own name, or nothing to say. They are no classes,
 * so they have a sentence of their own, which says "too" where the disk or a class was
 * said as past a line before it. One alone is said with by how much; both are named and
 * no more, the furthest past first, so the lede keeps to the lines its box holds and
 * their rows say by how much.
 */
function besideTheirs(account: Account): string {
  const over = overOf(account);
  const [one, other] = over.filter((row) => row.kind !== "class");
  if (one === undefined) {
    return "";
  }
  const classes = over.some((row) => row.kind === "class");
  const too = classes || (account.line !== null && account.line.over > 0) ? " too" : "";
  return other === undefined
    ? `Past its own line${too}: ${one.name}, by ${size(one.over)}.`
    : `Past their own lines${too}: ${one.name} and ${other.name}.`;
}

/**
 * The line under the sentence: the disk against Joel's line, its classes against theirs,
 * then one thing more at most, so the lede keeps to the lines its box holds: the rows
 * beside the classes that are past their own lines, which nothing else in it counts, or
 * else that the count has missed a night, which the stamps say too, or else that folders
 * are past their own lines.
 */
function lede(account: Account, now: number): string {
  const folders = foldersPast(account);
  const beside = besideTheirs(account);
  const said = [againstTheLine(account), againstTheirOwn(account)];
  if (beside !== "") {
    said.push(beside);
  } else if (account.countedAt !== null && stale(account, now)) {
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
 * with folders past theirs says the folders, which the fold then counts. A class told
 * with no name is told no line either, whether or not its machine set one.
 */
function standingSaid(row: Cargo): string {
  if (row.may === null) {
    return row.named ? "no line set" : "no line told";
  }
  if (row.over > 0) {
    return `over by ${margin(row.over)}`;
  }
  const past = row.each?.past.length ?? 0;
  if (past > 0) {
    return `within, ${past === 1 ? "one folder" : `${inWords(past)} folders`} over`;
  }
  // Nearer its line than a tenth can say, to either side, is at it: never "under 0.1".
  return atLine(row.holds, row.may)
    ? "at its line"
    : `within, ${margin(row.may - row.holds)} to spare`;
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
 * where the daemon tells no disk of it the page says it back under its title, cut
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
 * The most characters of a mount the page's address names that the lede says back. The
 * name is whatever follows `#disk=` in a link from anywhere, of any length, and it is said
 * at the lede's largest step. Sixty-four say whole any mount a machine is likely to have,
 * a disk mounted by its filesystem's own name of 36 characters under a folder of an
 * account's among them, and hold any other words to a few lines.
 */
const MOUNT_MOST = 64;

/**
 * `mount` as the lede says it back: cut to MOUNT_MOST characters, never inside one, with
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
 * Whether the server's `reason` for a daemon never heard says no daemon runs here: its own
 * line for a socket it couldn't reach, ending in the kernel's number for one that isn't
 * there, and no reason that merely holds those characters.
 */
function runsNone(reason: string | undefined): boolean {
  return unreached(reason)?.endsWith(NO_SOCKET) ?? false;
}

/**
 * What the page says after "Not hearing the disk's account" of a daemon it never heard,
 * from the server's reason for it. Systemd holds the daemon's socket from login on every
 * machine that runs it, so a socket that isn't there is a machine that runs none: one that
 * imports the local sites without the daemon's module, which the workstation role brings
 * to every account, or one whose socket is gone. The page says so in its own words. Any
 * other reason is a daemon that is there and didn't answer. The standing line says why
 * while the watch stands broken, and these words point at no line, since they stay while
 * the sites' server is away and that line says another thing.
 */
function unheardSaid(reason: string | undefined): string {
  return runsNone(reason)
    ? "No disk-account daemon runs on this machine, so there is no account to draw."
    : "Its daemon isn't answering on this machine.";
}

/**
 * What the page's middle says on a machine that runs no daemon, where none will. It names
 * no command: a machine without the daemon needn't have the guard's either.
 */
const NONE_HERE = "The disk's account shows on a machine that runs its daemon.";
/** What the standing line says with no disk drawn while the sites' server itself is away. */
const SERVER_AWAY = "Not reaching the sites' server. Trying again.";

/**
 * What the standing line says of a watch that broke with no disk drawn, by the server's
 * `reason`. The kit's words for a feed that stopped end "This is how it stood then", and
 * here nothing stood; and the server's line for a socket it couldn't reach opens with the
 * socket's whole path, which takes lines the head keeps no room for. So the page says why
 * without the path, and where the socket isn't there only that no daemon is here to reach,
 * since its lede has said the rest. The kit's own reason for a watch that gave none says
 * nothing the line's opening hasn't, so nothing follows it.
 */
function unheardStands(reason = UNSAID): string {
  const why = unreached(reason);
  if (why === undefined) {
    return reason === UNSAID
      ? "Its daemon isn't answering."
      : `Its daemon isn't answering: ${reason}.`;
  }
  return why.endsWith(NO_SOCKET) ? "No daemon to reach here." : `Not reaching its daemon: ${why}.`;
}

export type { Headline, Standing };
export {
  addressOf,
  capital,
  counted,
  dayOf,
  gib,
  headline,
  inWords,
  lede,
  listed,
  mountSaid,
  NONE_HERE,
  namedBy,
  runsNone,
  SERVER_AWAY,
  setPoint,
  share,
  sinceSaid,
  size,
  stale,
  stamps,
  standingOf,
  standingSaid,
  unheardSaid,
  unheardStands,
  unreached,
  wantedAt,
  when,
};

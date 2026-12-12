// What the disk's page draws, read from the disk-account daemon's records:
// one for each disk the guard accounts for, keyed disk-account:<its mount>,
// in the shape `disk-guard account --json` answers
// (modules/disk-guard/src/accounting.rs), less every path and every name of
// a folder: the daemon leaves those out, with the count's notes told as how
// many they are and unread budgets as a yes or no. Nothing here reads a
// field that would hold one, so a daemon that told them still draws none. A
// word holding a slash it tells as nothing, lest a path stand under a word's
// name, so a class its machine named with one comes with its sizes and no
// name: it is a row all the same, called a class not named and judged
// against no line, since the budget on it comes with no class either. A
// disk's own figures are as the daemon last read them, its classes as the
// guard last counted them by night, and both moments are kept, so the page
// never passes a count off as now. Nothing here touches the page, so every
// case is proven in node, and what the page couldn't make sense of is said
// rather than drawn as whole. A field at a record's top is read off a
// value named `record`, here and in kept.ts, and nothing else is: the feed
// passes the page exactly the fields so read, which a check finds by that
// name (modules/local-sites/checks.nix).

import type { Fields, Held, Record as Told } from "../../local-sites/kit/records.ts";
import { number, object, text } from "../../local-sites/kit/records.ts";
import { type Day, daysOf, type Peak, peaksOf, type Store, storeOf } from "./kept.ts";
import { count, listed } from "./read.ts";

/** What a record's key opens with, before its disk's mount. */
const KEYED = "disk-account:";
/**
 * What the key of a record that names a disk opens with: a mount is a path from the
 * root, as the page's address has it too (`namedBy`, words.ts). That is the one rule of
 * the address's a key is held to, so of a mount from the root `namedBy` may still answer
 * nothing, or another mount, and two kinds of record are read into an account and drawn
 * as a place whose own address opens no such disk. The first is a mount the address
 * refuses: for what it holds, a control, a mark of format or a line break (`UNSEEN`'s
 * four categories, words.ts), the joiner of no width in a volume's label among them, or
 * for its length, past `NAME_MOST`. Its address names no disk, and a press on that
 * place, or its digit, moves the address and leaves the disk shown as it was. The second
 * is a mount the address doesn't refuse that ends on a slash and isn't `/`: its address
 * names the mount less the slashes it ends on, which the address drops. A press on that
 * place, or its digit, shows the disk told at that shorter mount with that disk's place
 * marked, as `/home` for `/home/` and `/` for `//`. Where none is told there it takes
 * the account off the page, which says no account of the shorter mount and that it may
 * be unmounted, and the sentence's link to the place pressed leads back to the same.
 * The daemon tells no key of the second kind: it keys a disk by the kernel's spelling of
 * its mount (`mounted`, modules/disk-account/src/serve.rs), which ends on a slash only
 * as `/`. It can tell one of the first where it is started with such a mount named: it
 * reads the kernel's `\011` back into a tab (`unescaped`, ../src/accounting.rs), and a
 * joiner or a line separator comes to it as written. The two are counted of a mount that
 * is whole text. One holding half a surrogate pair is neither: `addressOf` can write no
 * address of it, and no daemon tells one, its key being text (`disk.display()`).
 */
const MOUNTED = `${KEYED}/`;

/**
 * A twentieth of a GiB. The page says sizes to a tenth of one, so a size
 * nearer its line than this reads the same as the line, and is said as at
 * it rather than as over or under by a figure that rounds to nothing.
 */
const TWENTIETH = 2 ** 30 / 20;

/** What a class told with no name is called, and how each after the first is told apart. */
const UNNAMED = "a class not named";
const NEXT = "second third fourth fifth sixth seventh eighth ninth tenth".split(" ");

/** One kind of chunk on a Btrfs disk: what's cut for it, stored in it and held empty. */
interface Chunks {
  readonly cut: number;
  readonly stored: number;
  readonly empty: number;
}

/** A Btrfs disk's own lines. */
interface Pool {
  readonly devices: number;
  readonly unallocated: number;
  readonly data: Chunks;
  readonly metadata: Chunks;
  readonly system: Chunks;
}

/** One of the disk's own lines, which together sum to its size. */
interface Line {
  readonly name: string;
  readonly bytes: number;
}

/** What a row of the manifest is: a class, or one of the three lines beside them. */
type Kind = "class" | "own" | "between" | "uncounted";

/** What each folder of a class may hold, and how its folders stand against that. */
interface Each {
  readonly may: number;
  /** The folders past it, the one holding most first. */
  readonly past: readonly number[];
}

/** One row of the manifest, and one crate in the hold. */
interface Cargo {
  /**
   * Steady across readings: a class by its name, one told with no name by its place
   * among those, and the rest by their kind.
   */
  readonly key: string;
  readonly kind: Kind;
  readonly name: string;
  /** Whether the daemon told its name: a class told with none is called by the page's words. */
  readonly named: boolean;
  /** The bytes only it holds: what deleting it gives back. */
  readonly holds: number;
  /** The most its machine says it may hold, where it says. */
  readonly may: number | null;
  /** How far past that it is; nothing while within it or at it, as `pastBy` has it. */
  readonly over: number;
  /** The bytes it holds that something outside it holds too. */
  readonly shared: number;
  readonly madeBy: string;
  readonly whatFor: string;
  /** What each of its folders holds of its own, where it counts them apart, largest first. */
  readonly folders: readonly number[];
  readonly each: Each | null;
}

/** Since when the disk's use has been past a line, as far as the days kept say. */
type Since =
  | { readonly within: string; readonly after: number }
  | { readonly days: number; readonly oldest: string };

/** A line the disk's use is held to. */
interface Mark {
  readonly may: number;
  readonly over: number;
  readonly since: Since | null;
}

/** One disk's account, as the page draws it. */
interface Account {
  readonly key: string;
  /** Where the disk is mounted, from its key. */
  readonly mount: string;
  readonly size: number;
  readonly free: number;
  readonly used: number;
  readonly lines: readonly Line[];
  /** Whether the disk is Btrfs: the one kind whose classes the guard counts. */
  readonly btrfs: boolean;
  readonly pool: Pool | null;
  /** What the classes divide: the data a Btrfs disk stores, or all that's used. */
  readonly divided: number;
  /** Every row of the manifest, the one holding most first. */
  readonly cargo: readonly Cargo[];
  /** When the guard counted the classes, in seconds since 1970, once it has. */
  readonly countedAt: number | null;
  /** When the disk's own figures were read. */
  readonly readAt: number | null;
  /**
   * What the classes held when counted that the disk no longer stores: what went
   * since the count, less what was written since. Nothing while the count fits.
   */
  readonly cleared: number;
  /** How many notes the count had on the machine's declaration; the command says them. */
  readonly notes: number;
  /**
   * How many classes the daemon told with their sizes and no name, and how many budgets
   * on a class or a folder with no class: those its machine named with a slash.
   */
  readonly unnamed: { readonly classes: number; readonly budgets: number };
  /** The line the disk stays under to stay healthy: Joel's. */
  readonly line: Mark | null;
  /** The guard's own budget for the disk's use. */
  readonly budget: Mark | null;
  /** Whether what the machine holds the disk to couldn't be read; the command says why. */
  readonly unjudged: boolean;
  readonly peaks: readonly Peak[];
  readonly days: readonly Day[];
  readonly store: Store | null;
}

/** Every disk told, `/` first, and what couldn't be read. */
interface Accounts {
  readonly accounts: readonly Account[];
  readonly unread: readonly string[];
}

function chunksOf(pool: Fields, kind: string): Chunks | undefined {
  const said = object(pool, kind);
  const cut = said && count(said, "chunks_bytes");
  const stored = said && count(said, "stored_bytes");
  const empty = said && count(said, "empty_bytes");
  if (cut === undefined || stored === undefined || empty === undefined) {
    return undefined;
  }
  return { cut, stored, empty };
}

/** A Btrfs disk's lines, none off Btrfs, and `undefined` where they won't read. */
function poolOf(record: Fields): Pool | null | undefined {
  if (record["btrfs"] === null || record["btrfs"] === undefined) {
    return null;
  }
  const said = object(record, "btrfs");
  const devices = said && count(said, "devices_bytes");
  const unallocated = said && count(said, "unallocated_bytes");
  const data = said && chunksOf(said, "data");
  const metadata = said && chunksOf(said, "metadata");
  const system = said && chunksOf(said, "system");
  if (
    devices === undefined ||
    unallocated === undefined ||
    data === undefined ||
    metadata === undefined ||
    system === undefined
  ) {
    return undefined;
  }
  return { devices, unallocated, data, metadata, system };
}

/** Since when a line has been passed, from one of the account's budgets. */
function sinceOf(held: Fields): Since | null {
  const within = text(held, "last_within");
  const oldest = text(held, "past_each_day_since");
  const days = count(held, "days_past");
  if (within !== undefined) {
    return { within, after: count(held, "days_past_since") ?? 0 };
  }
  return oldest !== undefined && days !== undefined ? { days, oldest } : null;
}

/** What the machine holds the disk and its classes to, read from the account's budgets. */
interface Budgets {
  readonly line: Mark | null;
  readonly budget: Mark | null;
  readonly classes: ReadonlyMap<string, number>;
  readonly each: ReadonlyMap<string, Each>;
  readonly between: number | null;
  readonly uncounted: number | null;
  /** How many of those on a class or a folder name no class, and so are matched to none. */
  readonly unnamed: number;
}

/**
 * Whether `holds` is so near `may` that it is said as at it: nearer than a twentieth of
 * a GiB, where the page's tenths say them alike, and nearer than a twentieth of the line
 * itself, so a line far under a GiB isn't read as met by something well past it.
 */
function atLine(holds: number, may: number): boolean {
  return holds === may || Math.abs(holds - may) < Math.min(TWENTIETH, may / 20);
}

/** How far `holds` is past `may`: nothing while it's within it, or at it. */
function pastBy(holds: number, may: number): number {
  return holds <= may || atLine(holds, may) ? 0 : holds - may;
}

function markOf(held: Fields, used: number): Mark | null {
  const may = count(held, "budget_bytes");
  return may === undefined ? null : { may, over: pastBy(used, may), since: sinceOf(held) };
}

function budgetsOf(record: Fields, used: number): Budgets {
  let line: Mark | null = null;
  let budget: Mark | null = null;
  let between: number | null = null;
  let uncounted: number | null = null;
  let unnamed = 0;
  const classes = new Map<string, number>();
  const each = new Map<string, { may: number; past: number[] }>();
  for (const held of listed(record, "budgets")) {
    const on = text(held, "on");
    const named = text(held, "class");
    const may = count(held, "budget_bytes");
    const holds = count(held, "bytes");
    if (may === undefined) {
      continue;
    }
    // A budget on a class or on a folder of one names its class, or is matched to none.
    const ofAClass = on === "class" || on === "largest" || on === "item";
    if (ofAClass && named === undefined) {
      unnamed += 1;
    } else if (on === "healthy") {
      line = markOf(held, used);
    } else if (on === "used") {
      budget = markOf(held, used);
    } else if (on === "shared_between_classes") {
      between = may;
    } else if (on === "uncounted") {
      uncounted = may;
    } else if (on === "class" && named !== undefined) {
      classes.set(named, may);
    } else if ((on === "largest" || on === "item") && named !== undefined) {
      const folders = each.get(named) ?? { may, past: [] };
      if (on === "item" && holds !== undefined && pastBy(holds, may) > 0) {
        folders.past.push(holds);
      }
      each.set(named, folders);
    }
  }
  for (const folders of each.values()) {
    folders.past.sort((one, other) => other - one);
  }
  return { line, budget, classes, each, between, uncounted, unnamed };
}

/** What the `nth` class told with no name is called, counted from one. */
function unnamedCalled(nth: number): string {
  if (nth === 1) {
    return UNNAMED;
  }
  const next = NEXT[nth - 2];
  return next === undefined ? `${UNNAMED}, number ${nth}` : `${UNNAMED}, the ${next}`;
}

/** A row that is no class: the filesystem's own, what classes share, what none has counted. */
function beside(kind: Kind, name: string, holds: number, may: number | null): Cargo {
  return {
    key: kind,
    kind,
    name,
    named: true,
    holds,
    may,
    over: may === null ? 0 : pastBy(holds, may),
    shared: 0,
    madeBy: "",
    whatFor: "",
    folders: [],
    each: null,
  };
}

/**
 * The classes as the manifest's rows, each against what it may hold. One told with no
 * name is a row too, its bytes among the rest, held to no line since no budget names
 * it; only one that says no size is unread.
 */
function classesOf(record: Fields, budgets: Budgets, unread: string[], key: string): Cargo[] {
  const rows: Cargo[] = [];
  let nameless = 0;
  for (const said of listed(record, "classes")) {
    const told = text(said, "name");
    const holds = count(said, "own_bytes");
    if (holds === undefined) {
      unread.push(`one of ${key}'s classes, which says no size`);
      continue;
    }
    nameless += told === undefined ? 1 : 0;
    const name = told ?? unnamedCalled(nameless);
    const may = told === undefined ? null : (budgets.classes.get(told) ?? null);
    const folders = listed(said, "items")
      .map((item) => count(item, "own_bytes"))
      .filter((own) => own !== undefined)
      .sort((one, other) => other - one);
    rows.push({
      key: told === undefined ? `class:#${nameless}` : `class:${told}`,
      kind: "class",
      name,
      named: told !== undefined,
      holds,
      may,
      over: may === null ? 0 : pastBy(holds, may),
      shared: count(said, "shared_bytes") ?? 0,
      madeBy: text(said, "made_by") ?? "",
      whatFor: text(said, "for") ?? "",
      folders,
      each: told === undefined ? null : (budgets.each.get(told) ?? null),
    });
  }
  return rows;
}

function linesOf(record: Fields): readonly Line[] {
  return listed(record, "lines").flatMap((line) => {
    const name = text(line, "name");
    const bytes = count(line, "bytes");
    return name === undefined || bytes === undefined ? [] : [{ name, bytes }];
  });
}

/** Rows in the manifest's order: the one holding most first, then by name. */
function bySize(one: Cargo, other: Cargo): number {
  return other.holds - one.holds || one.name.localeCompare(other.name);
}

/** What is said of the record keyed `key` that reads into no account. */
function noAccount(key: string): string {
  return `${key}, which names no disk or says no size and room`;
}

/**
 * Whether `unread` says the record of the disk at `mount` read into no account: the
 * daemon told of that disk, and the page couldn't read what it told.
 */
function wentUnread(unread: readonly string[], mount: string): boolean {
  return unread.includes(noAccount(`${KEYED}${mount}`));
}

/**
 * One disk's account from its record, or why it can't be drawn. A record whose mount opens
 * on no slash, the empty mount among them, names no disk and is said unread as one with no
 * size is, however whole the rest of it.
 */
function accountOf(record: Told, unread: string[]): Account | undefined {
  const { key } = record;
  const size = count(record, "size_bytes");
  const free = count(record, "free_bytes");
  const pool = poolOf(record);
  if (!key.startsWith(MOUNTED) || size === undefined || free === undefined || size === 0) {
    unread.push(noAccount(key));
    return undefined;
  }
  if (pool === undefined) {
    unread.push(`${key}'s Btrfs lines, which aren't sizes`);
  }
  const used = count(record, "used_bytes") ?? Math.max(0, size - free);
  const divided = count(record, "divided_bytes") ?? pool?.data.stored ?? used;
  const budgets = budgetsOf(record, used);
  const countedAt = number(record, "counted_at") ?? null;
  const cargo = classesOf(record, budgets, unread, key);
  const shared = count(record, "shared_between_classes_bytes") ?? 0;
  if (shared > 0 || budgets.between !== null) {
    cargo.push(beside("between", "shared between classes", shared, budgets.between));
  }
  const counted = cargo.reduce((sum, row) => sum + row.holds, 0);
  const uncounted = count(record, "uncounted_bytes") ?? Math.max(0, divided - counted);
  // Only a Btrfs disk is ever counted, so on another the row promises no count.
  const btrfs = record["btrfs"] !== null && record["btrfs"] !== undefined;
  const waits = btrfs || countedAt !== null ? "not yet counted" : "not counted";
  cargo.push(beside("uncounted", waits, uncounted, budgets.uncounted));
  // What a Btrfs disk has in use that is no file's data: its metadata chunks, whole, since
  // their empty room is no file's to fill, and its system chunks.
  if (pool && used > divided) {
    cargo.push(beside("own", "the filesystem's own", used - divided, null));
  }
  return {
    key,
    mount: key.slice(KEYED.length),
    size,
    free,
    used,
    lines: linesOf(record),
    btrfs,
    pool: pool ?? null,
    divided,
    cargo: cargo.sort(bySize),
    countedAt,
    readAt: number(record, "read_at") ?? null,
    // The classes are as counted and the disk as read now, so once more went than came
    // since the count they hold more than is stored.
    cleared: Math.max(0, counted - divided),
    notes: notesOf(record),
    unnamed: { classes: cargo.filter((row) => !row.named).length, budgets: budgets.unnamed },
    line: budgets.line,
    budget: budgets.budget,
    unjudged: unjudgedBy(record),
    peaks: peaksOf(record),
    days: daysOf(record),
    store: storeOf(record),
  };
}

/**
 * How many notes the count had on the machine's declaration. The daemon tells how many,
 * since each note opens on a folder's path; one that told the notes themselves is read
 * for how many they are and no more.
 */
function notesOf(record: Fields): number {
  const notes = record["count_notes"];
  return Array.isArray(notes) ? notes.length : (count(record, "count_notes") ?? 0);
}

/**
 * Whether what the machine holds the disk to couldn't be read. The daemon tells that as
 * true, since why opens on a file's path; one that told why is read as a yes and no more.
 * Budgets that did come are read whatever it says, so a yes left over from before the
 * machine's config was mended judges nothing unread.
 */
function unjudgedBy(record: Fields): boolean {
  const unread = record["budgets_unread"];
  const said = unread === true || (typeof unread === "string" && unread !== "");
  return said && !Array.isArray(record["budgets"]);
}

/** Every disk `held` holds, `/` first, with each it couldn't read named. */
function accountsOf(held: Held): Accounts {
  const unread: string[] = [];
  const accounts = held
    .all()
    .map((record) => accountOf(record, unread))
    .filter((account) => account !== undefined)
    .sort((one, other) => one.mount.localeCompare(other.mount));
  return { accounts, unread };
}

/** The rows past what they may hold, the one furthest past first. */
function overOf(account: Account): readonly Cargo[] {
  return account.cargo
    .filter((row) => row.over > 0)
    .sort((one, other) => other.over - one.over || bySize(one, other));
}

/** How many folders, across every class, hold more than each of their class may. */
function foldersPast(account: Account): number {
  return account.cargo.reduce((sum, row) => sum + (row.each?.past.length ?? 0), 0);
}

/** Whether a row is past its line, or holds a folder past what each of its class may hold. */
function pastALine(row: Cargo): boolean {
  return row.over > 0 || (row.each?.past.length ?? 0) > 0;
}

/** Whether the machine holds any class to a line, so "within" says something. */
function judged(account: Account): boolean {
  return account.cargo.some((row) => row.may !== null);
}

export type { Account, Accounts, Cargo, Chunks, Each, Kind, Line, Mark, Pool, Since };
export { accountsOf, atLine, foldersPast, judged, overOf, pastALine, TWENTIETH, wentUnread };

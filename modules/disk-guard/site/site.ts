// The disk's page: every gigabyte on a disk, said in one sentence under the
// title, drawn under the head as a ship's hold in section, each class a
// crate stowed to scale under Joel's load line, then listed as a manifest,
// the class holding most first, each against what it may hold; then what
// the drives were written and how worn they are, and what keeps the Nix
// store. It watches the disk-account daemon's records over the sites'
// server, so the disk's own figures move as the daemon reads them, and its
// standing line says whether what it shows is live, when the disk was read
// and when its classes were counted. Those moments are said against the
// clock, so they are said again each minute, whether or not the feed
// speaks. Nothing on it changes anything: nothing is cleared for being over
// a line.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { keyed } from "../../local-sites/kit/keyed.ts";
import { type Actions, listen } from "../../local-sites/kit/keys.ts";
import type { Held, Moved } from "../../local-sites/kit/records.ts";
import { show, tell } from "../../local-sites/kit/status.ts";
import { closing, pressable, stepped } from "../../local-sites/kit/steps.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { caveatOf, linesOf, logOf, notesOf, rowOf, storesOf, sumOf } from "./draw.ts";
import { escaped, holdOf } from "./hold.ts";
import { type Account, accountsOf, type Cargo, overOf, pastALine, wentUnread } from "./model.ts";
import {
  addressOf,
  headline,
  lede,
  listed,
  mountSaid,
  namedBy,
  runsNone,
  share,
  stamps,
  standingOf,
  unheardSaid,
  unheardStands,
  unreached,
  wantedAt,
} from "./words.ts";

/** The element `selector` finds, which the page's markup always holds. */
function found<T extends Element>(selector: string, kind: new () => T): T {
  const one = document.querySelector(selector);
  if (!(one instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the disk's page draws into`);
  }
  return one;
}

/**
 * What the page says of a daemon it hears no account from, in as many lines as it opens on:
 * that it isn't hearing the account, then why, from the server's `reason` for it.
 */
function unheard(reason: string): string {
  return `<span id="said">Not hearing the disk's account.</span> ${escaped(unheardSaid(reason))}`;
}
/** Where the disk the page is of by default is mounted: the one it needn't name. */
const ROOT = "/";
/** A minute, in milliseconds: how often what's said against the clock is said again. */
const MINUTE = 60_000;

const hull = found("#hull", HTMLDivElement);
const ledeLine = found("#lede", HTMLParagraphElement);
const standingLine = found("#standing", HTMLSpanElement);
const stampsLine = found("#stamps", HTMLSpanElement);
const disks = found("#disks", HTMLElement);
const waiting = found("#waiting", HTMLParagraphElement);
/** What the page's middle says while no disk is drawn, as it opened: one will show here. */
const WAITING = waiting.innerHTML;
/**
 * What it says there on a machine that runs no daemon, where none will. It names no command:
 * a machine without the daemon needn't have the guard's either.
 */
const NONE_HERE = "The disk's account shows on a machine that runs its daemon.";
/** What the standing line says with no disk drawn while the sites' server itself is away. */
const SERVER_AWAY = "Not reaching the sites' server. Trying again.";
const parts = found("#parts", HTMLDivElement);
const caveat = found("#caveat", HTMLParagraphElement);
const manifest = found("#manifest", HTMLUListElement);
const sum = found("#sum", HTMLParagraphElement);
const lines = found("#lines", HTMLDivElement);
const notes = found("#notes", HTMLParagraphElement);
const log = found("#log", HTMLDivElement);
const stores = found("#stores", HTMLDivElement);
const keys = found("#keys", HTMLDialogElement);
// What the page opens on, kept to stand again once the daemon tells no disk: the crest in
// the hold's room, the words under the title and the stamps beside its standing.
const opening = { crest: hull.innerHTML, lede: ledeLine.innerHTML, stamps: stampsLine.textContent };

let accounts: readonly Account[] = [];
let unread: readonly string[] = [];
let standing: Standing | undefined;
// Why the watch last broke with no disk drawn, kept while the sites' server is away and
// while its daemon is reached again, so what the page said of its daemon stands through
// both: it is no less true for the server's going. A disk drawn or a daemon that answers
// ends it, and the next reason the watch breaks for takes its place.
let unheardFor: string | undefined;
// The last thing the watch couldn't read, said until the daemon's records come whole again:
// a line the page couldn't take may have been a change nothing tells again.
let heard: string | undefined;
let heardNow = false;
// The row the keys are on, by its key, once the reader has stepped to one.
let cursor: string | null = null;
// The disk whose place the disks' row last brought into its view, by its mount.
let placedAt: string | undefined;
// What each row was last drawn from, so a reading redraws only the rows it moved.
const drawn = new Map<string, string>();
// What each other part was last drawn from, so a reading that moved none of it writes nothing.
const written = new WeakMap<Element, string>();

/** Now, in seconds since 1970, as the records count time. */
function now(): number {
  return Math.floor(Date.now() / 1000);
}

// The disk the reader last asked for by the page's address. It is kept apart from the
// address, which goes on to name other things, as the skip link's #main does, and those
// leave the disk on screen as it is.
let wanted = namedBy(location.hash);

/**
 * The disk the page shows: the one asked for, or the first told while none was. A disk
 * asked for that the daemon doesn't tell is none, and never another in its place.
 */
function chosen(): Account | undefined {
  return wanted === undefined ? accounts[0] : accounts.find((account) => account.mount === wanted);
}

/** Whether the reader asked for a disk the page holds no account of, while it holds others. */
function missing(): boolean {
  return wanted !== undefined && accounts.length > 0 && chosen() === undefined;
}

/**
 * Whether the disks are shown as places, which is where the page says which disk its
 * figures are of: where the daemon tells more than one, where the one shown isn't `/`,
 * where any record went unread, so another may stand where the reader expects `/`, and
 * where the one asked for isn't told. With `/` alone told, and whole, the page is of `/`
 * and needn't say so.
 */
function placed(): boolean {
  const other = (chosen()?.mount ?? ROOT) !== ROOT;
  return accounts.length > 0 && (accounts.length > 1 || other || unread.length > 0 || missing());
}

/**
 * What the page says of a disk asked for that it holds no account of, in the sentence's
 * place, then the disks it does hold, each a place to go. Where the daemon tells nothing
 * of the disk, it says so. Where the daemon's record of it came and read into no account,
 * it says the page couldn't read it, and points at no other line: the standing line says
 * what couldn't be read on its own. The mount is the address's words, a link's to choose
 * within what `namedBy` bounds, so it is said back cut and isolated, as the sibling pages
 * isolate words from outside: whatever direction its letters set ends where the name
 * ends, short of the sentence's own full stop.
 */
function unheardOf(mount: string): string {
  const told = listed(
    accounts.map(
      (each) => `<a href="${addressOf(each.mount)}"><code>${escaped(each.mount)}</code></a>`,
    ),
  );
  const asked = `<bdi><code>${escaped(mountSaid(mount))}</code></bdi>`;
  return wentUnread(unread, mount)
    ? `<span id="said">Couldn't read the account of ${asked}.</span> Its daemon tells of the disk this address names, in a record this page couldn't read. It tells of ${told} too.`
    : `<span id="said">No account of ${asked}.</span> Its daemon tells nothing of the disk this address names, which may be unmounted. It tells of ${told}.`;
}

/** Writes `markup` into `element` only when it differs from what was last written there. */
function settle(element: Element, markup: string): void {
  if (written.get(element) !== markup) {
    written.set(element, markup);
    element.innerHTML = markup;
  }
}

/** Says whether what's drawn is live, what couldn't be read, and when its figures are from. */
function sayWhen(): void {
  const problems = [...unread, ...(heard === undefined ? [] : [heard])];
  const trouble = problems.length > 0 ? ` Couldn't read: ${problems.join("; ")}.` : "";
  const account = chosen();
  const state = standing?.state;
  // A disk asked for and not told still shows the others' figures as places to go, so
  // only a page holding no account at all has nothing that stood.
  const none = accounts.length === 0;
  if (!none || state === "live") {
    unheardFor = undefined;
  } else if (state === "broken") {
    unheardFor = standing?.reason;
  }
  // With no account held, nothing stood to say "how it stood then" of, so the page says a
  // watch that broke and a server that went in its own words, and the kit's stay wherever
  // a figure is on the page. The server's reason for a socket it couldn't reach reaches
  // neither whole: its socket's path first takes lines the head keeps no room for.
  const why = unreached(standing?.reason);
  if (standing === undefined) {
    tell(standingLine, `Reaching its daemon.${trouble}`, "connecting");
  } else if (none && state === "broken") {
    tell(standingLine, `${unheardStands(standing.reason)}${trouble}`, state);
  } else if (none && state === "stale") {
    tell(standingLine, `${SERVER_AWAY}${trouble}`, state);
  } else {
    show(standingLine, why === undefined ? standing : { ...standing, reason: why }, trouble);
  }
  settle(waiting, runsNone(unheardFor) ? NONE_HERE : WAITING);
  if (account === undefined) {
    sayNone();
  } else {
    stamp(stamps(account, now()));
  }
}

/**
 * The words under the title and the stamps of a page with no disk drawn: of a disk asked
 * for that it holds no account of, of a daemon the watch broke on, or as the page opened.
 * Both the watch's states and each drawing come here, so neither says another thing.
 */
function sayNone(): void {
  if (wanted !== undefined && missing()) {
    settle(ledeLine, unheardOf(wanted));
  } else {
    settle(ledeLine, unheardFor === undefined ? opening.lede : unheard(unheardFor));
  }
  // No figure is shown of a disk not told, so there is no moment to say one is from, and on
  // a machine that runs no daemon no reading will come to say "not yet" of.
  stamp(missing() || runsNone(unheardFor) ? "" : opening.stamps);
}

/** Writes the stamps' words, only when they differ from what's there. */
function stamp(said: string | null): void {
  if (stampsLine.textContent !== said) {
    stampsLine.textContent = said;
  }
}

/** The hold, drawn for the room it has, the crate of the row the keys are on marked. */
function drawHold(account: Account): void {
  const width = Math.round(hull.getBoundingClientRect().width);
  if (width > 0) {
    settle(hull, holdOf(account, width, cursor));
  }
}

/** One row of the manifest, drawn afresh, its fold kept as its last drawing had it. */
function rowDrawn(row: Cargo, account: Account, was?: Element): Element {
  const item = document.createElement("li");
  item.className = "row";
  item.setAttribute("data-key", row.key);
  item.setAttribute("data-standing", pastALine(row) ? "over" : standingOf(row));
  item.innerHTML = rowOf(row, account, was?.querySelector("details")?.open ?? false);
  return item;
}

function drawManifest(account: Account): void {
  const moved: string[] = [];
  for (const row of account.cargo) {
    const markup = rowOf(row, account, false);
    if (drawn.get(row.key) !== markup) {
      drawn.set(row.key, markup);
      moved.push(row.key);
    }
  }
  keyed<Cargo, Element>(manifest, {
    rows: account.cargo,
    key: (row) => row.key,
    draw: (row, was) => rowDrawn(row, account, was),
    moved,
  });
}

/**
 * The disks, as places to go, shown where `placed` says the page must name the disk it
 * is of; `account` is the one shown, if one is.
 */
function drawDisks(account: Account | undefined): void {
  disks.hidden = !placed();
  const places = accounts.map((each, at) => {
    const here = each === account ? ' aria-current="page"' : "";
    const full = share(each.used, each.size);
    return `<a href="${addressOf(each.mount)}"${here}><kbd>${at + 1}</kbd> <code>${escaped(each.mount)}</code> <span class="figure">${full}</span></a>`;
  });
  settle(disks, places.join(""));
  // The row is one line that scrolls within itself where its places outrun it, so the
  // place of a disk newly shown is brought to its middle, the places each side of it in
  // view, or to the row's start where the place is wider than the row, so its digit and
  // its mount's opening show and never its middle with both ends cut. Only then: a
  // reading that shows the same disk leaves the row where the reader left it. While no
  // place is the disk shown's none is remembered, so a disk that went and is told again
  // is brought in again. A window narrowed and a disk told later bring nothing in.
  const place = disks.querySelector<HTMLElement>("[aria-current]");
  if (place === null) {
    placedAt = undefined;
  } else if (account?.mount !== placedAt) {
    placedAt = account?.mount;
    const centred = place.offsetLeft - (disks.clientWidth - place.offsetWidth) / 2;
    disks.scrollLeft = Math.min(place.offsetLeft, centred);
  }
}

/**
 * The page with no disk to show: as it opened while the daemon tells none, as once its
 * last has gone, and saying so in words where the reader asked for one it doesn't tell,
 * rather than showing another as if it were the one asked for.
 */
function drawNone(): void {
  drawDisks(undefined);
  settle(hull, opening.crest);
  sayNone();
}

function draw(): void {
  const account = chosen();
  waiting.hidden = account !== undefined;
  parts.hidden = account === undefined;
  if (account === undefined) {
    drawNone();
    return;
  }
  const said = headline(account);
  // What's over leads to the first row that is, as `a` does.
  const turn =
    overOf(account).length > 0
      ? `<a href="#main" data-go="over">${escaped(said.turn)}</a>`
      : escaped(said.turn);
  settle(
    ledeLine,
    `<span id="said">${escaped(said.lead)} <em>${turn}</em></span> ${escaped(lede(account, now()))}`,
  );
  drawDisks(account);
  drawHold(account);
  const warned = caveatOf(account);
  caveat.hidden = warned === "";
  settle(caveat, warned);
  drawManifest(account);
  settle(sum, sumOf(account, now()));
  settle(lines, linesOf(account));
  const noted = notesOf(account);
  notes.hidden = noted === "";
  settle(notes, noted);
  settle(log, logOf(account, now()));
  settle(stores, storesOf(account.store, now()));
  markCursor();
}

/** The rows' summaries, in the order they're drawn: what the keys step through. */
function rows(): readonly HTMLElement[] {
  return [...manifest.querySelectorAll<HTMLElement>(":scope > li > details > summary")];
}

/**
 * Marks the crate of the row the keys are on, in the hold, and leaves that row alone in the
 * Tab order, or the first while the keys are on none: Tab reaches the manifest once, and j
 * and k move in it.
 */
function markCursor(): void {
  for (const crate of hull.querySelectorAll(".crate")) {
    crate.classList.toggle("on", crate.getAttribute("data-key") === cursor);
  }
  const all = rows();
  const held = all.find((row) => row.closest("li")?.getAttribute("data-key") === cursor) ?? all[0];
  for (const row of all) {
    row.tabIndex = row === held ? 0 : -1;
  }
}

/** Puts the keys on the row `key` names, bringing it into view. */
function go(key: string | undefined): void {
  const row = rows().find((each) => each.closest("li")?.getAttribute("data-key") === key);
  if (row !== undefined) {
    row.focus();
    row.scrollIntoView({ block: "nearest" });
  }
}

function move(by: number): void {
  const all = rows();
  const at = all.findIndex((row) => row.closest("li")?.getAttribute("data-key") === cursor);
  // With no row stepped to, the keys start from just outside the list: a step down lands
  // on the first row and a step up on the last, and a jump goes to its own end as ever.
  const outside = by > 0 ? -1 : all.length;
  const next = stepped(at < 0 ? outside : at, by, all.length);
  go(all[next]?.closest("li")?.getAttribute("data-key") ?? undefined);
}

/** Goes to the next row past its line under the cursor, the first again after the last. */
function toOver(): void {
  const cargo = chosen()?.cargo ?? [];
  const from = cargo.findIndex((row) => row.key === cursor);
  const next = [...cargo.slice(from + 1), ...cargo.slice(0, from + 1)].find(pastALine);
  go(next?.key);
}

/** Shows the `nth` disk the daemon tells, counted from one, where the disks are places to go. */
function toDisk(nth: number): void {
  const account = accounts[nth - 1];
  if (account !== undefined && placed()) {
    location.hash = addressOf(account.mount);
  }
}

function heardAll(held: Held, moved: Moved): void {
  if (moved.whole && !heardNow) {
    heard = undefined;
  }
  ({ accounts, unread } = accountsOf(held));
  sayWhen();
  draw();
}

follow(
  { feed: "disk", kind: "disk-account" },
  {
    moved: heardAll,
    stands: (state) => {
      standing = state;
      sayWhen();
    },
    problem: (what) => {
      heard = what;
      heardNow = true;
      // Any reading it came with is taken in this task, before this runs.
      queueMicrotask(() => {
        heardNow = false;
      });
      sayWhen();
    },
  },
);

/** How far each motion's keys step the cursor: vi's letter, then the keyboard's own. */
const STEPS: readonly (readonly [number, readonly string[]])[] = [
  [1, ["j", "ArrowDown"]],
  [-1, ["k", "ArrowUp"]],
  [Number.NEGATIVE_INFINITY, ["g", "Home"]],
  [Number.POSITIVE_INFINITY, ["G", "End"]],
];
/** The digits that show a disk, the first by 1. */
const DISKS = [1, 2, 3, 4, 5, 6, 7, 8, 9];

/** What each key does. */
const ACTIONS: Actions = {
  ...Object.fromEntries(
    STEPS.flatMap(([by, pressed]) => pressed.map((key) => [key, () => move(by)])),
  ),
  ...Object.fromEntries(DISKS.map((nth) => [String(nth), () => toDisk(nth)])),
  a: toOver,
};

// The keys are the page's wherever focus is, a row's summary included, since the cursor is
// the row that holds focus and a summary's own keys are only Return and Space.
listen({
  help: keys,
  actions: ACTIONS,
  answersAt: (target) => target.closest("a, button, select, input") === null,
});

// The cursor is the row holding focus, however it came by it: a key, a Tab or a press.
manifest.addEventListener("focusin", (event) => {
  const row = event.target instanceof Element ? event.target.closest("li[data-key]") : null;
  cursor = row?.getAttribute("data-key") ?? cursor;
  markCursor();
});

// A press on a crate goes to its row, which says it in words.
hull.addEventListener("click", (event) => {
  const crate = event.target instanceof Element ? event.target.closest("[data-key]") : null;
  go(crate?.getAttribute("data-key") ?? undefined);
});

ledeLine.addEventListener("click", (event) => {
  const link = event.target instanceof Element ? event.target.closest("a[data-go]") : null;
  if (link !== null) {
    event.preventDefault();
    toOver();
  }
});

// A place the keyboard's focus reaches is brought wholly into the row. A browser brings in
// one that stood wholly out of it, and leaves one that stood partly in it cut, its ring
// with it. A press brings nothing in: the row would move under the pointer before its
// click.
disks.addEventListener("focusin", (event) => {
  const place = event.target instanceof Element ? event.target.closest("a:focus-visible") : null;
  place?.scrollIntoView({ block: "nearest", inline: "nearest" });
});

// Only an address that names a disk changes the disk shown. Any other, as the skip
// link's #main, leaves it, so following one never swaps the disk under the reader, and
// one with no fragment forgets a name that no told disk has (`wantedAt`, words.ts).
addEventListener("hashchange", () => {
  const mount = wantedAt(location.hash, wanted, chosen() !== undefined);
  if (mount === wanted) {
    return;
  }
  wanted = mount;
  drawn.clear();
  sayWhen();
  draw();
});

// The stamps, the lede, the sum and the stores say moments against the clock: "at 14:04",
// "the count is three nights old". So they are said again each minute, whether or not the
// feed speaks: a reading from before midnight is yesterday's by morning, and a count
// turns old with no new record. Nothing is asked of the feed for it, and a part whose
// words didn't change isn't written.
setInterval(() => {
  sayWhen();
  draw();
}, MINUTE);

// The hold is drawn for the room it has, so it's drawn again when that changes, which only
// the reader's own window does.
new ResizeObserver(() => {
  const account = chosen();
  if (account !== undefined) {
    drawHold(account);
  }
}).observe(hull);

themeSwitch();

// A tap on j, k, a, g or G in the list of keys does what typing it does, for a reader with
// no keyboard: that list closes first, and the row stepped to holds the keys after, as
// after a key typed. The digits take no tap: a digit answers only where the disks are
// places to go, and a key that may do nothing is no target to offer a finger (steps.ts).
// Return and the keys that open the list only name a key.
pressable(
  "#keys dt kbd",
  closing(keys, {
    j: () => move(1),
    k: () => move(-1),
    a: toOver,
    g: () => move(Number.NEGATIVE_INFINITY),
    G: () => move(Number.POSITIVE_INFINITY),
  }),
);

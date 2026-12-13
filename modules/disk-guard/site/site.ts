// The disk's page: every gigabyte on a disk as one outline under a short
// head, the hold first, then each class past its line, the classes inside
// theirs folded into one row, and the drive, each row opened in place
// (draw.ts). It watches the disk-account daemon's records over the sites'
// server, so the disk's own figures move as the daemon reads them, and the
// line at its foot says whether what it shows is live. Moments are said
// against the clock, so they are said again each minute. Nothing under the
// reader moves unless they moved it: what's open, what's unfolded and the
// cursor stay put through every drawing. Nothing on it changes anything.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { type Action, type Actions, listen } from "../../local-sites/kit/keys.ts";
import { rowsOf } from "../../local-sites/kit/outline.ts";
import type { Held, Moved } from "../../local-sites/kit/records.ts";
import { tell } from "../../local-sites/kit/status.ts";
import { closing, pressable } from "../../local-sites/kit/steps.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { minus, Walk } from "../../local-sites/kit/walk.ts";
import { caveatOf, outline, placesOf } from "./draw.ts";
import { escaped } from "./hold.ts";
import { type Account, accountsOf, wentUnread } from "./model.ts";
import { behind, RESTS } from "./outline.ts";
import { element, fitNames, roomIn, rowAt, sapOf, write } from "./page.ts";
import {
  addressOf,
  footSaid,
  listed,
  mountSaid,
  NONE_HERE,
  namedBy,
  noneListens,
  unheardSaid,
  wantedAt,
} from "./words.ts";

/** Where the disk the page is of by default is mounted: the one it needn't name. */
const ROOT = "/";
/** A minute, in milliseconds: how often what's said against the clock is said again. */
const MINUTE = 60_000;
/** What the foot says after how live the page is, while it is: what the page never does. */
const CLEARS = "This page reads the guard's account and clears nothing.";
/**
 * What stands for no disk where the daemon tells of one and the page could read none it
 * tells: that it couldn't, as it says of a disk asked for and unread, and what will fill
 * the page, which is no first account, since one has been told. The foot names the record.
 */
const UNREAD = {
  lede: `<span id="said">Couldn't read the disk's account.</span> Its daemon tells one, in a record this page couldn't read.`,
  waiting:
    "The disk's account shows here once its daemon tells one this page can read. Until then, <code>disk-guard account</code> says it in a terminal.",
};

const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const disks = element("#disks", HTMLElement);
const ledeLine = element("#lede", HTMLParagraphElement);
const waiting = element("#waiting", HTMLParagraphElement);
const caveat = element("#caveat", HTMLParagraphElement);
const keys = element("#keys", HTMLDialogElement);
/** What stands where the outline would while no disk is drawn, as the page opened. */
const OPENING = { lede: ledeLine.innerHTML, waiting: waiting.innerHTML };

let accounts: readonly Account[] = [];
let unread: readonly string[] = [];
let standing: Standing | undefined;
// Why the watch last broke with no disk drawn, kept while the sites' server is away and
// while its daemon is reached again, so what the page said of its daemon stands through
// both. A disk drawn or a daemon that answers ends it.
let unheardFor: string | undefined;
// The last thing the watch couldn't read, said until the daemon's records come whole again:
// a line the page couldn't take may have been a change nothing tells again.
let heard: string | undefined;
let heardNow = false;
// The disk whose place the disks' row last brought into its view, by its mount.
let placedAt: string | undefined;
// The disk the outline was last drawn of, by its mount: another's rows are another outline.
let drawnOf: string | undefined;
// The folds opened: the rows inside their lines, those held to no line, and the rest of
// either past the nine listed.
const unfolded = new Set<string>();
// The row the reader is on and the row opened in place are the walk's, the kit's, as every
// outline's are: the disk's hands it its folds, and the drawing on a row's line as the part
// that steps back. Until a hand puts the cursor anywhere it stands on the first row.
const walk = new Walk(tree, { draw: drawRows, unfold, part: sapOf });

/** Now, in seconds since 1970, as the records count time. */
function now(): number {
  return Math.floor(Date.now() / 1000);
}

// The disk the reader last asked for by the page's address, kept apart from the address,
// which goes on to name other things, as the skip link's #main does.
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
 * Whether the daemon answers and tells of a disk while the page holds no account at all:
 * every record it told read into none.
 */
function readNone(): boolean {
  return unheardFor === undefined && accounts.length === 0 && unread.length > 0;
}

/**
 * Whether the disks are shown as places, which is where the page says which disk its
 * figures are of: where the daemon tells more than one, where the one shown isn't `/`,
 * where any record went unread, so another may stand where the reader expects `/`, and
 * where the one asked for isn't told. With `/` alone told, and whole, it needn't say so.
 */
function placed(): boolean {
  const other = (chosen()?.mount ?? ROOT) !== ROOT;
  return accounts.length > 0 && (accounts.length > 1 || other || unread.length > 0 || missing());
}

/**
 * What the page says of a daemon it hears no account from, where the outline would stand:
 * that it isn't hearing the account, then why, from the server's `reason` for it.
 */
function unheard(reason: string): string {
  return `<span id="said">Not hearing the disk's account.</span> ${escaped(unheardSaid(reason))}`;
}

/**
 * What the page says of a disk asked for that it holds no account of, where the outline
 * would stand, then the disks it does hold, each a place to go. Where the daemon tells
 * nothing of the disk, it says so. Where the daemon's record of it came and read into no
 * account, it says the page couldn't read it: the foot says what couldn't be read. The
 * mount asked for is the address's words, a link's to choose within what `namedBy`
 * bounds, so it is said back cut and isolated: whatever direction its letters set ends
 * where the name ends, short of the sentence's own full stop. Each mount the daemon tells
 * is isolated the same way, since a volume's label is its owner's to choose too.
 */
function unheardOf(mount: string): string {
  const told = listed(
    accounts.map(
      (each) =>
        `<bdi><a href="${addressOf(each.mount)}"><code>${escaped(each.mount)}</code></a></bdi>`,
    ),
  );
  const asked = `<bdi><code>${escaped(mountSaid(mount))}</code></bdi>`;
  return wentUnread(unread, mount)
    ? `<span id="said">Couldn't read the account of ${asked}.</span> Its daemon tells of the disk this address names, in a record this page couldn't read. It tells of ${told} too.`
    : `<span id="said">No account of ${asked}.</span> Its daemon tells nothing of the disk this address names, which may be unmounted. It tells of ${told}.`;
}

/** Says at the foot whether what's drawn is live and what couldn't be read. */
function sayWhen(): void {
  const problems = [...unread, ...(heard === undefined ? [] : [heard])];
  const trouble = problems.length > 0 ? ` Couldn't read: ${problems.join("; ")}.` : "";
  const state = standing?.state;
  if (accounts.length > 0 || state === "live") {
    unheardFor = undefined;
  } else if (state === "broken") {
    unheardFor = standing?.reason;
  }
  const clears = state === "live" ? ` ${CLEARS}` : "";
  const stands = footSaid(standing, accounts.length === 0);
  tell(asof, `${stands}${trouble}${clears}`, state ?? "connecting");
  if (chosen() === undefined) {
    sayNone();
  }
}

/**
 * What stands where the outline would with no disk drawn, and the line after it: of a disk
 * asked for that the page holds no account of, of a daemon the watch broke on, of a daemon
 * whose every record went unread, or as the page opened. Both the watch's states and each
 * drawing come here, so neither says another thing.
 */
function sayNone(): void {
  const opening = readNone() ? UNREAD : OPENING;
  write(waiting, noneListens(unheardFor) ? NONE_HERE : opening.waiting);
  if (wanted !== undefined && missing()) {
    write(ledeLine, unheardOf(wanted));
  } else {
    write(ledeLine, unheardFor === undefined ? opening.lede : unheard(unheardFor));
  }
}

/**
 * The disks, as places to go, shown where `placed` says the page must name the disk it
 * is of; `account` is the one shown, if one is.
 */
function drawDisks(account: Account | undefined): void {
  disks.hidden = !placed();
  write(disks, placesOf(accounts, account));
  // The row scrolls within itself where its places outrun it, so the place of a disk newly
  // shown is brought to its middle, or to the row's start where the place is wider than the
  // row, so its mount's opening shows. Only then: a reading that shows the same disk leaves
  // the row where the reader left it. While no place is the disk shown's none is remembered,
  // so a disk that went and is told again is brought in again.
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
 * Writes the rows of the disk shown as they stand, for the walk, which shuts what a row
 * that's gone held open and marks the cursor. False where no disk is shown.
 */
function drawRows(): boolean {
  const account = chosen();
  if (account === undefined) {
    return false;
  }
  write(tree, outline(account, { path: walk.path, unfolded }, { now: now(), room: roomIn(tree) }));
  fitNames(tree);
  return true;
}

/**
 * Opens the folds a reading has put the reader's rows behind: the row they have open and
 * the one under the cursor stay drawn through a reading that regroups the rows, as when a
 * class loses its line or the lines go unread. A fold the reader shuts is their own to
 * shut, so this is asked of a reading alone.
 */
function keepInSight(account: Account): void {
  for (const key of [walk.path[0] ?? null, walk.cursor]) {
    const folds = key === null ? [] : behind(account, { path: walk.path, unfolded }, key);
    for (const fold of folds) {
      unfolded.add(fold);
    }
  }
}

/** The page as it stands: the disks, then the disk shown as its outline, or what stands for none. */
function draw(): void {
  const account = chosen();
  ledeLine.hidden = account !== undefined;
  waiting.hidden = account !== undefined;
  tree.hidden = account === undefined;
  drawDisks(account);
  if (account === undefined) {
    caveat.hidden = true;
    sayNone();
    return;
  }
  // What stood for no disk goes with it, so no name a link chose stays in the page.
  write(ledeLine, OPENING.lede);
  // Another disk's rows are another outline: nothing open on the last is open on this.
  if (account.mount !== drawnOf) {
    drawnOf = account.mount;
    walk.startOver();
    unfolded.clear();
  }
  const warned = caveatOf(account, now());
  caveat.hidden = warned === "";
  write(caveat, warned);
  keepInSight(account);
  walk.redraw({ arriving: false, scroll: false });
}

// ---- Folds, and the keys that are the disk's own. ----

/** Opens or shuts the fold named `id`, the rows it stands for drawn after it at its level. */
function unfold(id: string): void {
  const at = rowsOf(tree).findIndex((each) => each.dataset["id"] === id);
  const rest = RESTS.get(id);
  if (unfolded.has(id)) {
    unfolded.delete(id);
    // The rows past the nine listed go with the fold that holds them. So does a row inside
    // it that is open, as any row drawn no more does (`Walk.redraw`, the kit's walk.ts),
    // and no other: a row that stands outside the fold stays as the reader left it.
    if (rest !== undefined) {
      unfolded.delete(rest);
    }
  } else {
    unfolded.add(id);
  }
  walk.redraw({ arriving: false, scroll: true });
  // A second fold gives way to the rows it stood for, and the cursor to the first of them.
  if (rest === undefined) {
    const first = rowsOf(tree)[at]?.dataset["id"];
    if (first !== undefined) {
      walk.putOn(first);
      walk.mark({ arriving: false, scroll: true });
    }
  }
}

/** Goes to the next row past a line under the cursor, the first again after the last. */
function toOver(): void {
  const rows = rowsOf(tree);
  const from = rows.findIndex((each) => each.dataset["id"] === walk.cursor);
  const next = [...rows.slice(from + 1), ...rows.slice(0, from + 1)].find((each) =>
    each.matches(".cargo:not(.resting)"),
  );
  const id = next?.dataset["id"];
  if (id !== undefined) {
    walk.putOn(id);
    walk.mark({ arriving: true, scroll: true });
  }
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

/** The digits that show a disk, the first by 1. */
const DISKS = [1, 2, 3, 4, 5, 6, 7, 8, 9];

/**
 * `acts` on the outline, each declining while no disk is drawn. The outline is then hidden
 * as it last stood, and a key that stepped through it, opened a row of it or followed its
 * way out would do so unseen.
 */
function seen(acts: Actions): Actions {
  return Object.fromEntries(
    Object.entries(acts).map(([key, act]): [string, Action] => [
      key,
      (pressed) => (tree.hidden ? false : act(pressed)),
    ]),
  );
}

// The keys that walk the outline are every outline's, the kit's; the rest are the disk's own.
const ACTIONS: Actions = {
  ...seen({ ...walk.keys(), a: toOver, m: () => walk.way("m") }),
  // Minus goes up whether or not a disk is drawn: leaving is seen, as a step out of a row
  // of an outline hidden wouldn't be.
  "-": minus([() => !tree.hidden && walk.path.length > 0, () => walk.stepOut()]),
  ...Object.fromEntries(DISKS.map((nth) => [String(nth), () => toDisk(nth)])),
};

listen({
  help: keys,
  actions: ACTIONS,
  // A row's line is the cursor's, not a control of its own; a way out or a disk's place is.
  answersAt: (target) => {
    const control = target.closest("a, button, select, summary, input");
    return control === null || control.matches("#outline .line");
  },
});

tree.addEventListener("click", (event) => {
  const row = rowAt(event.target);
  if (row === undefined) {
    return;
  }
  // The line pressed is drawn again, so the outline keeps focus for the keys.
  tree.focus({ preventScroll: true });
  walk.toggle(row.dataset["id"] ?? "");
});

// The pointer gives the cursor as a key does, once it has moved: a page scrolling under a
// still pointer moves no cursor.
let pointedAt = { x: Number.NaN, y: Number.NaN };
tree.addEventListener("pointermove", (event) => {
  const moved = event.clientX !== pointedAt.x || event.clientY !== pointedAt.y;
  pointedAt = { x: event.clientX, y: event.clientY };
  const id = rowAt(event.target)?.dataset["id"];
  // A pointer moved onto the row the cursor already stands on makes it the reader's too.
  if (moved && id !== undefined && !(walk.put && id === walk.cursor)) {
    walk.putOn(id);
    walk.mark({ arriving: true, scroll: false });
  }
});

// A place the keyboard's focus reaches is brought wholly into the row: a browser leaves one
// that stood partly in it cut, its ring with it. One wider than the row is brought to its
// start, as `drawDisks` brings it. A press brings nothing in: the row would move under the
// pointer before its click.
disks.addEventListener("focusin", (event) => {
  const place = event.target instanceof Element ? event.target.closest("a:focus-visible") : null;
  place?.scrollIntoView({ block: "nearest", inline: "nearest" });
  if (place instanceof HTMLElement && place.offsetWidth > disks.clientWidth) {
    disks.scrollLeft = place.offsetLeft;
  }
});

// Only an address that names a disk changes the disk shown. Any other, as the skip link's
// #main, leaves it, so following one never swaps the disk under the reader, and one with no
// fragment, or an empty one, forgets a name of no disk the page holds an account of (`wantedAt`).
addEventListener("hashchange", () => {
  const mount = wantedAt(location.hash, wanted, chosen() !== undefined);
  if (mount === wanted) {
    return;
  }
  wanted = mount;
  sayWhen();
  draw();
});

// The moments an opened row says are said against the clock, so they are said again each
// minute, whether or not the feed speaks: a reading from before midnight is yesterday's by
// morning. A part whose words didn't change isn't written.
setInterval(() => {
  sayWhen();
  draw();
}, MINUTE);

// Which crates the hull names depends on the room it has, so it's drawn again when that
// changes, which only the reader's own window does, and fitted again once the faces are in.
// The room is the outline's width alone. Its height moves with every row opened or shut,
// on each frame of its travel, and a drawing then would take a shutting row away before it
// had folded.
let wide = Number.NaN;
new ResizeObserver(([sized]) => {
  const across = sized?.contentRect.width;
  if (across !== undefined && across !== wide) {
    wide = across;
    walk.redraw({ arriving: false, scroll: false });
  }
}).observe(tree);
document.fonts.ready.then(() => fitNames(tree));

themeSwitch();

// A tap on j, k, a, g or G in the list of keys does what typing it does: that list closes
// first, and the outline takes the keys after. A digit may do nothing, so takes no tap.
pressable(
  "#keys dt kbd",
  closing(
    keys,
    seen({
      j: () => walk.step(1),
      k: () => walk.step(-1),
      a: toOver,
      g: () => walk.step(Number.NEGATIVE_INFINITY),
      G: () => walk.step(Number.POSITIVE_INFINITY),
    }),
  ),
  () => tree.focus({ preventScroll: true }),
);

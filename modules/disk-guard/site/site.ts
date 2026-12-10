// The disk's page: every gigabyte on a disk, drawn first as a ship's hold
// in section, each class a crate stowed to scale under Joel's load line,
// then listed as a manifest, the class holding most first, each against
// what it may hold; then what the drives were written and how worn they
// are, and what keeps the Nix store. It watches the disk-account daemon's
// records over the sites' server, so the disk's own figures move as the
// daemon reads them, and its standing line says whether what it shows is
// live, when the disk was read and when its classes were counted. Nothing
// on it changes anything: nothing is cleared for being over a line.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { keyed } from "../../local-sites/kit/keyed.ts";
import { type Actions, listen, toggle } from "../../local-sites/kit/keys.ts";
import type { Held, Moved } from "../../local-sites/kit/records.ts";
import { show, tell } from "../../local-sites/kit/status.ts";
import { pressable, stepped } from "../../local-sites/kit/steps.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { caveatOf, linesOf, logOf, notesOf, rowOf, storesOf, sumOf } from "./draw.ts";
import { escaped, holdOf } from "./hold.ts";
import { type Account, accountsOf, type Cargo, overOf, pastALine } from "./model.ts";
import { headline, lede, share, stamps, standingOf } from "./words.ts";

/** The element `selector` finds, which the page's markup always holds. */
function found<T extends Element>(selector: string, kind: new () => T): T {
  const one = document.querySelector(selector);
  if (!(one instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the disk's page draws into`);
  }
  return one;
}

/** What the page says of a daemon it never heard, in as many lines as it opens on. */
const UNHEARD =
  "<span id=\"said\">Not hearing the disk's account.</span> Its daemon didn't say how the disk stands; the line below says why.";
/** The part of the page's address that names a disk, before its mount. */
const DISK = "#disk=";

const hull = found("#hull", HTMLDivElement);
const ledeLine = found("#lede", HTMLParagraphElement);
const standingLine = found("#standing", HTMLSpanElement);
const stampsLine = found("#stamps", HTMLSpanElement);
const disks = found("#disks", HTMLElement);
const waiting = found("#waiting", HTMLParagraphElement);
const parts = found("#parts", HTMLDivElement);
const caveat = found("#caveat", HTMLParagraphElement);
const manifest = found("#manifest", HTMLUListElement);
const sum = found("#sum", HTMLParagraphElement);
const lines = found("#lines", HTMLDivElement);
const notesFold = found("#notes-fold", HTMLDetailsElement);
const notes = found("#notes", HTMLUListElement);
const log = found("#log", HTMLDivElement);
const stores = found("#stores", HTMLDivElement);
const keys = found("#keys", HTMLDialogElement);
// What the page opens on, kept to stand again once the daemon tells no disk: the crest in
// the hold's room, the words under the title and the stamps beside its standing.
const opening = { crest: hull.innerHTML, lede: ledeLine.innerHTML, stamps: stampsLine.textContent };

let accounts: readonly Account[] = [];
let unread: readonly string[] = [];
let standing: Standing | undefined;
// The last thing the watch couldn't read, said until the daemon's records come whole again:
// a line the page couldn't take may have been a change nothing tells again.
let heard: string | undefined;
let heardNow = false;
// The row the keys are on, by its key, once the reader has stepped to one.
let cursor: string | null = null;
// What each row was last drawn from, so a reading redraws only the rows it moved.
const drawn = new Map<string, string>();
// What each other part was last drawn from, so a reading that moved none of it writes nothing.
const written = new WeakMap<Element, string>();

/** Now, in seconds since 1970, as the records count time. */
function now(): number {
  return Math.floor(Date.now() / 1000);
}

/** The mount the page's address names, or none, as where it names one that can't be read. */
function asked(): string | null {
  if (!location.hash.startsWith(DISK)) {
    return null;
  }
  try {
    return decodeURIComponent(location.hash.slice(DISK.length));
  } catch {
    return null;
  }
}

/** The disk the page shows: the one its address names, or the first told. */
function chosen(): Account | undefined {
  const mount = asked();
  return accounts.find((account) => account.mount === mount) ?? accounts[0];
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
  if (standing === undefined) {
    tell(standingLine, `Reaching its daemon.${trouble}`, "connecting");
  } else {
    show(standingLine, standing, trouble);
  }
  const account = chosen();
  if (account !== undefined) {
    const said = stamps(account, now());
    if (stampsLine.textContent !== said) {
      stampsLine.textContent = said;
    }
  } else if (standing?.state === "broken") {
    settle(ledeLine, UNHEARD);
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

/** The disks, as places to go, shown only where the daemon tells more than one. */
function drawDisks(account: Account): void {
  disks.hidden = accounts.length < 2;
  const places = accounts.map((each, at) => {
    const here = each === account ? ' aria-current="page"' : "";
    const full = share(each.used, each.size);
    return `<a href="${DISK}${encodeURIComponent(each.mount)}"${here}><kbd>${at + 1}</kbd> <code>${escaped(each.mount)}</code> <span class="figure">${full}</span></a>`;
  });
  settle(disks, places.join(""));
}

function draw(): void {
  const account = chosen();
  waiting.hidden = account !== undefined;
  parts.hidden = account === undefined;
  if (account === undefined) {
    // A daemon that tells no disk, as once its last has gone, leaves none drawn as if it stood.
    disks.hidden = true;
    settle(hull, opening.crest);
    if (standing?.state !== "broken") {
      settle(ledeLine, opening.lede);
    }
    stampsLine.textContent = opening.stamps;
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
  settle(sum, sumOf(account));
  settle(lines, linesOf(account));
  notesFold.hidden = account.notes.length === 0;
  settle(notes, notesOf(account));
  settle(log, logOf(account));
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
  const next = at < 0 ? (by > 0 ? 0 : all.length - 1) : stepped(at, by, all.length);
  go(all[next]?.closest("li")?.getAttribute("data-key") ?? undefined);
}

/** Goes to the next row past its line under the cursor, the first again after the last. */
function toOver(): void {
  const cargo = chosen()?.cargo ?? [];
  const from = cargo.findIndex((row) => row.key === cursor);
  const next = [...cargo.slice(from + 1), ...cargo.slice(0, from + 1)].find(pastALine);
  go(next?.key);
}

/** Shows the `nth` disk the daemon tells, counted from one. */
function toDisk(nth: number): void {
  const account = accounts[nth - 1];
  if (account !== undefined && accounts.length > 1) {
    location.hash = `${DISK}${encodeURIComponent(account.mount)}`;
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

addEventListener("hashchange", () => {
  drawn.clear();
  sayWhen();
  draw();
});

// The hold is drawn for the room it has, so it's drawn again when that changes, which only
// the reader's own window does.
new ResizeObserver(() => {
  const account = chosen();
  if (account !== undefined) {
    drawHold(account);
  }
}).observe(hull);

themeSwitch();

// A tap on a key the head shows does what typing it does, for a reader with no keyboard.
pressable(".page-head .keys kbd", {
  j: () => move(1),
  k: () => move(-1),
  a: toOver,
  "?": () => toggle(keys),
});

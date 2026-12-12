// Code, live: every repository the repos daemon holds as one outline, the active ones a row
// each and the ones at rest folded into one, each row opened in place under itself as deep as
// it goes. It watches the daemon's records and the mycelium node's cells over the sites'
// server, so the page moves the moment git writes. Nothing under the reader moves unless they
// moved it: what's open, what's unfolded and the cursor stay put through every drawing.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { type Actions, listen } from "../../local-sites/kit/keys.ts";
import { rowOf, rowsOf } from "../../local-sites/kit/outline.ts";
import { Held } from "../../local-sites/kit/records.ts";
import { tell } from "../../local-sites/kit/status.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { Walk } from "../../local-sites/kit/walk.ts";
import { addressed, forgotten, landing, opening } from "./address.ts";
import { outline } from "./draw.ts";
import { footOf, tabOf, worst } from "./head.ts";
import { type Feed, type Grove, groveOf, KINDS } from "./model.ts";
import { UNHEARD, watchMycelium } from "./mycelium.ts";
import { AT_REST, partsOf } from "./outline.ts";
import { copyFolder, element, pressListed, write } from "./page.ts";
import { keepRoom, keepTime, paced } from "./timing.ts";
import { footed, USING } from "./using.ts";

const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const finding = element("#finding", HTMLParagraphElement);
const find = element("#find", HTMLInputElement);
const keys = element("#keys", HTMLDialogElement);

// What each kind's watch holds: an empty one until its follow, below, gives
// the Held it folds each answer into, so the grove reads every kind at once.
const held: { -readonly [kind in keyof Feed]: Held } = {
  reading: new Held(),
  repository: new Held(),
  checkout: new Held(),
  tree: new Held(),
  change: new Held(),
  using: new Held(),
};
const standings = new Map<string, Standing>();
const heard = new Map<string, string>();
// The kinds whose records have arrived, and whether the node's cells have: the room kept from
// the last visit is held until they all have.
const arrived = new Set<string>();
let cellsHeard = false;
const repos = (): boolean => KINDS.every((kind) => arrived.has(kind));
let mycelium = UNHEARD;

let grove: Grove | undefined;
// The folds opened: the repositories at rest, a repository's resting or gone trees.
const unfolded = new Set<string>();
let query = "";
// The row the reader is on and the rows opened in place are the walk's, the kit's, as every
// outline's are, and it asks Code only what Code alone knows. Until a hand puts the cursor
// anywhere it stands on the first row, whichever row the feeds, answering in their own order,
// drew first.
const walk = new Walk(tree, { draw: drawRows, hides, unfold, follows, letGo });

// A reload draws again only what the address says, so what it won't keeps no room.
const roomDrawn = keepRoom(tree, () =>
  forgotten(location.hash, grove, { query, path: walk.path, unfolded }, Date.now()),
);

function sayWhen(): void {
  const now = worst(footed(standings));
  tell(asof, footOf(grove, now, footed(heard)), now?.state ?? "connecting");
}

/**
 * Writes the outline's rows as they stand, for the walk, which holds the order of a drawing and
 * marks the cursor on them once they're written: it stays on its row, or goes to the innermost
 * open row still drawn, or the first, when its row is drawn no more or no hand has put it
 * anywhere. Nothing is written until the daemon has said its reading.
 */
function drawRows(): boolean {
  if (grove === undefined) {
    return false;
  }
  const { home, homes } = mycelium;
  const context = { now: Date.now(), home, homes };
  write(tree, outline(grove, { path: walk.path, unfolded, query }, context));
  return true;
}

/**
 * Whether a name is being found, which hides rows that are still there, so nothing shuts for
 * one. Otherwise a row that's gone takes what it held open with it, so the row holding it is
 * the one open deepest again, its ways out drawn and the address its own.
 */
function hides(): boolean {
  return query.trim() !== "";
}

function draw(): void {
  grove = groveOf(held, mycelium.cells, Date.now());
  sayWhen();
  if (grove === undefined) {
    return;
  }
  document.title = tabOf(grove);
  walk.redraw({ arriving: false, scroll: false });
  roomDrawn({ repos: repos(), everyFeed: repos() && cellsHeard });
  land();
}

// Draws on the frame after a record, then at most twice a second while records keep coming, and
// for about a fifth of the time while a draw takes under half a second, since the rest after one
// stops at two seconds so a stall can't leave the page minutes behind.
const soon = paced(draw, 500, repos);

const followed: readonly (keyof Feed)[] = [...KINDS, USING];
for (const kind of followed) {
  held[kind] = follow(
    { feed: "repos", kind },
    {
      moved: () => {
        arrived.add(kind);
        soon();
      },
      stands: (now) => {
        standings.set(kind, now);
        heard.delete(kind);
        sayWhen();
      },
      problem: (what) => {
        heard.set(kind, `${kind}: ${what}`);
        sayWhen();
      },
    },
  ).held;
}

watchMycelium((now) => {
  mycelium = now;
  cellsHeard = true;
  soon();
});
// Ages are told against now, and which repositories are active read by it, so both are kept
// with the clock while nothing moves.
keepTime(soon);

// ---- Where the address lands, and where it follows what's open. ----

let landed = "";
/** Opens what the address names: a repository, or a tree in one, the cursor on it. */
function land(): void {
  if (grove === undefined || location.hash === landed) {
    return;
  }
  const hash = location.hash;
  const at = landing(hash, grove);
  if (at === undefined) {
    return;
  }
  landed = hash;
  const opens = opening(at, grove, Date.now());
  walk.path = opens.path;
  for (const each of opens.unfolded) {
    unfolded.add(each);
  }
  const named = walk.path.at(-1);
  if (named !== undefined) {
    walk.putOn(named);
  }
  walk.redraw({ arriving: false, scroll: true });
}

/** Says what's open in the address, so a reload or a link opens it again; bare at rest. */
function follows(): void {
  if (grove === undefined) {
    return;
  }
  const address = addressed(walk.path, grove);
  if (location.hash !== address) {
    history.replaceState(null, "", address === "" ? location.pathname + location.search : address);
    landed = address;
  }
}

globalThis.addEventListener("hashchange", land);

// ---- Folds, and the keys that are Code's own. ----

/** Opens or shuts the fold named `id`, the rows it stands for drawn after it at its level. */
function unfold(id: string): void {
  if (unfolded.has(id)) {
    unfolded.delete(id);
    // A repository at rest that's open goes with its fold, so nothing is open unseen.
    if (
      id === AT_REST &&
      rowOf(tree, walk.path[0] ?? null)?.classList.contains("resting") === true
    ) {
      walk.path = [];
    }
  } else {
    unfolded.add(id);
  }
  walk.redraw({ arriving: false, scroll: true });
  follows();
}

/** The folder the row named `id` is kept in, when it's a thing with one. */
function folderOf(id: string | null): string | undefined {
  const [kind, first, second] = partsOf(id ?? "");
  if (kind === "tree" || kind === "checkout") {
    return first;
  }
  if (kind === "repository") {
    return grove?.repositories.find((each) => each.key === first)?.checkouts[0]?.path;
  }
  if (kind === "cell") {
    return grove?.repositories.flatMap((each) => each.cells).find((each) => each.name === second)
      ?.cwd;
  }
  return undefined;
}

/** Copies the folder of the row the cursor is on, and says so at the foot. */
function copy(): void {
  const folder = folderOf(walk.cursor);
  if (folder === undefined) {
    asof.textContent = "The row you're on has no folder to copy.";
  } else {
    copyFolder(folder, asof);
  }
}

/** Shows the find's line, or hides it once it holds nothing and focus has left it. */
function showFinding(): void {
  finding.hidden = query === "" && document.activeElement !== find;
}

/** Lets go of a name being found, so the outline lists what it did; whether one was. */
function letGo(): boolean {
  const named = query !== "";
  if (named) {
    query = "";
    find.value = "";
    walk.redraw({ arriving: false, scroll: true });
  }
  showFinding();
  return named;
}

// The keys that walk the outline are every outline's, the kit's; the rest are Code's own.
const actions: Actions = {
  ...walk.keys(),
  o: () => walk.way("o"),
  r: () => walk.way("r"),
  w: () => walk.way("w"),
  m: () => walk.way("m"),
  y: copy,
  "/": () => {
    finding.hidden = false;
    find.focus();
    find.select();
  },
};

listen({
  help: keys,
  actions,
  // A row's line is the cursor's, not a control of its own; a link in its facts or among its
  // ways out is.
  answersAt: (target) => {
    const control = target.closest("a, button, select, summary");
    return control === null || control.matches("#outline .line, #outline .kid");
  },
});

find.addEventListener("input", () => {
  query = find.value;
  walk.redraw({ arriving: false, scroll: false });
});
find.addEventListener("blur", showFinding);
find.addEventListener("keydown", (event) => {
  if (event.key !== "Enter" && event.key !== "Escape") {
    return;
  }
  event.preventDefault();
  tree.focus({ preventScroll: true });
  if (event.key === "Escape") {
    letGo();
    return;
  }
  // Return goes to the first repository found, which the keys then open.
  const first = rowsOf(tree)[0]?.dataset["id"];
  if (first !== undefined) {
    walk.putOn(first);
  }
  walk.mark({ arriving: true, scroll: true });
  showFinding();
});

/** The row whose own line `target` is on or in, and nothing for its facts or its ways out. */
function lineOf(target: EventTarget | null): HTMLElement | undefined {
  const line = target instanceof Element ? target.closest(".line, .kid") : null;
  const row = line?.parentElement;
  return row instanceof HTMLElement && row.dataset["id"] !== undefined ? row : undefined;
}

tree.addEventListener("click", (event) => {
  const row = lineOf(event.target);
  // A press with a key held is the browser's, which opens the row's home in a tab of its own.
  if (row === undefined || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) {
    return;
  }
  event.preventDefault();
  // The line pressed is drawn again, so the outline keeps focus for the keys.
  tree.focus({ preventScroll: true });
  walk.toggle(row.dataset["id"] ?? "");
});

// The pointer gives the cursor as a key does, once it has moved: a page scrolling under a
// still pointer tells of a move too, and that moves no cursor.
let pointedAt = { x: Number.NaN, y: Number.NaN };
tree.addEventListener("pointermove", (event) => {
  const moved = event.clientX !== pointedAt.x || event.clientY !== pointedAt.y;
  pointedAt = { x: event.clientX, y: event.clientY };
  const id = lineOf(event.target)?.dataset["id"];
  // A pointer moved onto the row the cursor already stands on makes it the reader's too.
  if (moved && id !== undefined && !(walk.put && id === walk.cursor)) {
    walk.putOn(id);
    walk.mark({ arriving: true, scroll: false });
  }
});

// A key tapped in the list of keys acts as pressed; the outline takes the keys unless the act
// gave them on, since the list of keys, closing, hands them back to what opened it.
pressListed(keys, { ...actions, Return: () => walk.press() }, () => {
  const on = document.activeElement;
  if (on === null || on === document.body || on.matches(".way-keys")) {
    tree.focus({ preventScroll: true });
  }
});

themeSwitch();

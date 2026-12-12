// Your machines, now: every machine Joel has as one outline, a row for each machine at hand,
// the cloud's as three rows, and the parts across them as the last, each opened in place under
// itself. It watches the system daemon's summary, parts and things over the sites' server, so
// a row redraws the moment its owner's answer moves, and the one line at the foot says whether
// what it shows is live and since when. Nothing under the reader moves unless they moved it:
// what is open and the cursor stay put through every drawing. What a landing from an address
// has to say stands in the outline, under the row it landed on, and is heard at the foot.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { type Actions, listen } from "../../local-sites/kit/keys.ts";
import { Held } from "../../local-sites/kit/records.ts";
import { clockTime, type Shown, said, tell } from "../../local-sites/kit/status.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { Walk } from "../../local-sites/kit/walk.ts";
import { addressed, askedOf, landingOf, recordsOf, type Watch } from "./address.ts";
import { outline } from "./draw.ts";
import { allTold, type System, systemOf, thingsHeld, thingsOf } from "./model.ts";
import type { Noted } from "./opened.ts";
import { type Listed, listedOf } from "./outline.ts";
import { element, write } from "./page.ts";
import { acrossOf, machinesKept, tabOf, worthOf } from "./rows.ts";

const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const stands = element("#stands", HTMLSpanElement);
const heardNote = element("#landed", HTMLSpanElement);
const readAt = element("#read-at", HTMLSpanElement);
// The foot's line as the kit's `tell` writes one: its words in the part of the live region
// that is seen, its state on the region whole. The region's other part is a landing's note,
// heard there and seen in the outline, so a window says it once.
const foot: Shown = {
  get textContent() {
    return stands.textContent;
  },
  set textContent(words) {
    stands.textContent = words;
  },
  dataset: asof.dataset,
};
const keys = element("#keys", HTMLDialogElement);

const KINDS = ["summary", "part", "machine", "builder"] as const;
// What each watch holds: the Held its follow keeps, which is the one it folds each answer
// into, so the page reads that one and makes none.
const held: { [kind in (typeof KINDS)[number]]: Held } = {
  summary: new Held(),
  part: new Held(),
  machine: new Held(),
  builder: new Held(),
};
const standings = new Map<string, Standing>();
// The watches that have told their records whole, since a watch answers every record it holds
// first, none included.
const told = new Set<string>();
// How long the page waits for every watch before it draws what it has, so one stuck connecting
// never leaves it blank, and how long an address waits for a machine whose record may yet come.
const PATIENCE = 5000;
// The page is shown once it first draws, or at site.css's cap, which index.html reads.
const show = (): void => document.documentElement.classList.remove("waits");
let waiting = true;
setTimeout(() => {
  waiting = false;
  draw();
}, PATIENCE);
// The last thing each watch couldn't read, said until it reads another.
const heard = new Map<string, string>();

let system: System | undefined;
let listed: Listed | undefined;
// The row the reader is on and the rows opened in place are the walk's, the kit's, as every
// outline's are: the machines' hands it their drawing and what the address follows.
const walk = new Walk(tree, { draw: drawRows, follows });
/** The machine the address asks for, until the outline has opened for it. */
let asked: string | undefined;
// When the page began waiting for the machine asked for, so the wait for records that never
// come ends in a note rather than in silence.
let askedSince = 0;
// What the last landing from an address had to say, and the row it stands under.
let noted: Noted | undefined;

/** A minute's milliseconds, how often the times the outline says are told again. */
const MINUTE = 60_000;

/**
 * The worst of the four watches' states, the one the page says: the builders' among them,
 * since a page whose builders aren't live isn't.
 */
function standing(): Standing | undefined {
  const order = ["broken", "stale", "connecting", "live"];
  return [...standings.values()].sort(
    (one, other) => order.indexOf(one.state) - order.indexOf(other.state),
  )[0];
}

/**
 * Says at the foot how live the page is, then what it couldn't read, in the page's one live
 * region; where and when it was read stands beside it, unheard, since the minute moves with
 * every reading.
 */
function sayWhen(): void {
  const now = standing();
  const problems = [...(system?.unread ?? []), ...heard.values()];
  const words = [
    now === undefined ? "Reaching the system daemon." : said(now),
    problems.length > 0 ? `Couldn't read: ${problems.join("; ")}.` : "",
    system === undefined ? "" : machinesKept(system),
  ];
  tell(foot, words.filter(Boolean).join(" "), now?.state ?? "connecting");
  if (system !== undefined) {
    const at = Date.parse(system.readAt);
    const when = Number.isNaN(at) ? "at an unknown time" : clockTime(at);
    const read = ` Read ${when} on ${system.machine}.`;
    if (readAt.textContent !== read) {
      readAt.textContent = read;
    }
  }
}

/**
 * Takes `words` as what the last landing had to say, or none: heard in the foot's live region,
 * and seen once the outline is drawn again, under the line of the row `under` names, the one
 * the cursor is on where the landing found no row. Says whether they changed.
 */
function note(words: string, under = walk.cursor ?? ""): boolean {
  if (words === (noted?.words ?? "")) {
    return false;
  }
  noted = words === "" ? undefined : { under, words };
  heardNote.textContent = words === "" ? "" : ` ${words}`;
  return true;
}

/** Puts away what the last landing had to say, the outline drawn again without it. */
function putAway(): void {
  if (note("")) {
    walk.redraw({ arriving: false, scroll: false });
  }
}

/**
 * Writes the rows as they stand, for the walk, which shuts what a row that's gone held open,
 * has the address follow and marks the cursor. False where nothing is read yet.
 */
function drawRows(): boolean {
  if (system === undefined) {
    return false;
  }
  write(tree, outline(system, walk.path, Date.now(), noted));
  return true;
}

function draw(): void {
  if (waiting && !allTold(KINDS, told, standings)) {
    sayWhen();
    return;
  }
  system = systemOf(held.summary, held.part, thingsHeld(held.machine, held.builder));
  sayWhen();
  if (system === undefined) {
    return;
  }
  listed = listedOf(system);
  document.title = tabOf(worthOf(listed, acrossOf(system)));
  walk.redraw({ arriving: false, scroll: false });
  landAsked();
  show();
}

// ---- Where the address lands, and where it follows what's open. ----

/**
 * The watches that bring the records naming machines, the part and the machines' own, as one:
 * told once both have, live only while both are.
 */
function machineWatch(): Watch {
  const kinds = ["part", "machine"];
  const notLive = kinds.map((kind) => standings.get(kind)).find((now) => now?.state !== "live");
  return {
    told: kinds.every((kind) => told.has(kind)),
    state: notLive === undefined ? "live" : notLive?.state,
  };
}

/**
 * Takes the machine the address asks for, if it does, and answers it on the next draw that
 * can, or once the page has waited its patience for it.
 */
function ask(): void {
  asked = askedOf(location.hash);
  if (asked === undefined) {
    return;
  }
  // What the last landing said answers another address, not this one.
  putAway();
  const since = Date.now();
  askedSince = since;
  setTimeout(() => {
    // Only for the ask it was set for; a later one keeps its own patience.
    if (askedSince === since) {
      landAsked(true);
    }
  }, PATIENCE);
}

/**
 * Opens the outline for the machine the address asks for and puts the cursor on its row,
 * saying why when that row isn't its own, in the window beside the cursor. One not found while
 * its record may yet come waits for a later draw, and past the page's patience says so and
 * still lands if it comes before the reader moves. An ask that is answered, by a row or by a
 * note alone, leaves the address saying what is open, so it never names a machine that isn't
 * and following it again is heard.
 */
function landAsked(overdue = Date.now() - askedSince >= PATIENCE): void {
  if (asked === undefined || system === undefined || listed === undefined) {
    return;
  }
  const records = recordsOf(system, machineWatch(), overdue);
  const landing = landingOf(listed, system.machine, asked, records);
  if (landing.waits) {
    return;
  }
  // A machine that hasn't come past the wait may still, so the ask stands for it.
  if (!(landing.row === undefined && records === "overdue")) {
    asked = undefined;
  }
  if (landing.row === undefined) {
    // Said once: a later draw that finds the same answer moves nothing.
    if (!note(landing.note ?? "")) {
      return;
    }
  } else {
    walk.path = landing.path ?? [];
    walk.putOn(landing.row);
    note(landing.note ?? "", landing.row);
  }
  walk.redraw({ arriving: false, scroll: true });
  follows();
  // The note stands under the cursor's line, which the drawing brought into the window.
  tree.querySelector(".landed")?.scrollIntoView({ block: "nearest" });
}

/**
 * Says what's open in the address, so a reload or a link opens it again; bare at rest, and
 * before the page has drawn, when nothing is open yet.
 */
function follows(): void {
  if (asked !== undefined) {
    return;
  }
  const machines = thingsOf(
    system?.parts.find((part) => part.part === "machines"),
    "machine",
  );
  const address = addressed(walk.path, machines);
  if (location.hash !== address) {
    // Mended whole, so no path can make it another site's.
    const here = new URL(location.href);
    here.hash = address;
    history.replaceState(null, "", here);
  }
}

ask();
for (const kind of KINDS) {
  held[kind] = follow(
    { feed: "system", kind },
    {
      moved: () => {
        told.add(kind);
        draw();
      },
      stands: (now) => {
        standings.set(kind, now);
        // A watch that breaks or goes stale first may be the last one the page was waiting on.
        draw();
      },
      problem: (what) => {
        heard.set(kind, `${kind}: ${what}`);
        sayWhen();
      },
    },
  ).held;
}

// The outline says its times from now, so a page left open past midnight draws again each
// minute rather than saying yesterday's update as today's. A draw that reads the same writes
// nothing.
setInterval(draw, MINUTE);

// A link to another machine's address, once the page is open, opens for it too.
globalThis.addEventListener("hashchange", () => {
  ask();
  landAsked();
});

// ---- Keys. ----

/** The keys the ways out of what is open wear, as the list of keys names them. */
const WAYS = ["l", "m", "n", "c", "d", "b"];

// The keys that walk the outline are every outline's, the kit's, but for Escape: nothing here
// is let go of by it, as a name being found is on Code, so minus and the left arrow alone
// step out and Escape is left to the browser.
const { Escape: _, ...walking } = walk.keys();
const actions: Actions = {
  ...walking,
  ...Object.fromEntries(WAYS.map((key) => [key, () => walk.way(key)])),
};

listen({
  help: keys,
  actions,
  // A row's own line is where the cursor is, so the keys answer on it; a way out of a row is
  // a link with a key of its own.
  answersAt: (target) =>
    target.closest("a, button, select, summary")?.matches("#outline :is(.line, .kid)") ?? true,
});

/** The row whose own line `target` is on or in, by its name, and none for what a row holds. */
function rowAt(target: EventTarget | null): string | undefined {
  const line = target instanceof Element ? target.closest(".line, a.kid, button.kid") : null;
  return line?.parentElement?.dataset["id"];
}

/**
 * Opens or shuts the row whose line was pressed, keeping the keys with the outline, since the
 * line pressed is drawn again. A press with a key held is the browser's own, which opens a
 * machine's address in a tab of its own.
 */
function pressed(event: MouseEvent): void {
  const id = rowAt(event.target);
  const chorded = event.ctrlKey || event.metaKey || event.shiftKey || event.altKey;
  if (id === undefined || chorded) {
    return;
  }
  event.preventDefault();
  tree.focus({ preventScroll: true });
  walk.toggle(id);
}
tree.addEventListener("click", pressed);

// Where the pointer last was, so a page scrolling under a still pointer, which tells of a
// move too, moves no cursor.
const pointer = { x: Number.NaN, y: Number.NaN };

/** Gives the cursor to the row the pointer moved onto, as a key gives it. */
function pointed(event: PointerEvent): void {
  const still = event.clientX === pointer.x && event.clientY === pointer.y;
  pointer.x = event.clientX;
  pointer.y = event.clientY;
  const id = rowAt(event.target);
  if (still || id === undefined || id === walk.cursor) {
    return;
  }
  walk.putOn(id);
  walk.mark({ arriving: true, scroll: false });
}
tree.addEventListener("pointermove", pointed);

/** The keys that only change what another key means. */
const MODIFIERS = new Set([
  "Shift",
  "Control",
  "Alt",
  "AltGraph",
  "Meta",
  "Super",
  "Hyper",
  "CapsLock",
  "Fn",
]);

/** The keys that only scroll the window, by which a reader reaches a note, not answers it. */
const PAGING = new Set(["PageDown", "PageUp", " "]);

/**
 * The reader's own move, by key, pointer, wheel or touch, ends a landing still waiting, so a
 * record arriving late never takes the page from under them, and the address stops naming a
 * machine that won't open. Read from their input, not from focus, which the page moves itself.
 * A modifier held alone, or a chord meant for the browser or the desktop, isn't a move, and nor
 * is an event a script made. A key puts away what the last landing said too, but for one that
 * only scrolls: a scroll, by key, wheel or touch, is how a note is reached, never what takes it
 * away.
 */
function readerMoved(event: Event): void {
  if (!event.isTrusted) {
    return;
  }
  if (
    event instanceof KeyboardEvent &&
    (MODIFIERS.has(event.key) || event.ctrlKey || event.altKey || event.metaKey)
  ) {
    return;
  }
  if (asked !== undefined) {
    asked = undefined;
    follows();
  }
  if (event instanceof KeyboardEvent && !PAGING.has(event.key)) {
    putAway();
  }
}
for (const input of ["keydown", "pointerdown", "wheel", "touchstart"]) {
  // Caught first, so what a key itself says comes after.
  document.addEventListener(input, readerMoved, { capture: true, passive: true });
}
// A press puts the note away as a key does, once it has made its click and what it pressed has
// answered: a touch that only scrolls makes none.
document.addEventListener("click", (event) => {
  if (event.isTrusted) {
    putAway();
  }
});

themeSwitch();

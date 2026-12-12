// Your home network, now: net's records drawn as one outline, the house a
// storey a row, then the line in, then the devices at rest folded into one
// row, each row opened in place under itself, a storey to its devices and
// a device to its trace out to the internet. It watches net's devices,
// links, sources, internet and concerns over the sites' server, so the
// house moves the moment net's does, and the one line at its foot says
// whether what it shows is live and since when. Nothing under the reader
// moves unless they moved it: what's open, what's unfolded and the cursor
// stay put through every drawing. Where the reader is and what they have
// open are the kit's walk's (walk.ts there), as on every page drawn as one
// outline; what is here beside it is what only this page knows: its
// drawing, its folds, its address and its find.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { type Actions, listen } from "../../local-sites/kit/keys.ts";
import { rowOf } from "../../local-sites/kit/outline.ts";
import type { Held } from "../../local-sites/kit/records.ts";
import { tell } from "../../local-sites/kit/status.ts";
import { closing, pressable } from "../../local-sites/kit/steps.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { Walk } from "../../local-sites/kit/walk.ts";
import { followMycelium } from "./beside.ts";
import { outline } from "./draw.ts";
import { Hearing, heeding } from "./hearing.ts";
import { type KINDS, type Network, networkOf, type Watched } from "./model.ts";
import { type Mycelium, myceliumOf } from "./mycelium.ts";
import { AT_REST, deviceOf, MORE_AT_REST } from "./outline.ts";
import { emptyOf, footOf, Standings } from "./standing.ts";
import { type House, houseOf } from "./storeys.ts";
import { addressed, linkedTo, opening } from "./where.ts";
import { escaped } from "./words.ts";

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the network page draws into`);
  }
  return found;
}

const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const findWay = element("#find-way", HTMLButtonElement);
const finding = element("#finding", HTMLSpanElement);
const find = element("#find", HTMLInputElement);
const findStop = element("#find-stop", HTMLButtonElement);
const keys = element("#keys", HTMLDialogElement);

const MILLISECONDS = 1000;
/** How often the page tells its ages again while no record moves. */
const MINUTE_MS = 60_000;

const told = new Set<string>();
const standings = new Standings();
const hearing = new Hearing();

let network: Network | undefined;
let house: House | undefined;
let mycelium: Mycelium = myceliumOf([], []);
// The folds opened: those at rest, and the rest of them.
const unfolded = new Set<string>();
let query = "";
// The row the reader is on and the rows opened in place are the walk's, the kit's, as every
// outline's are, and it asks the page only what the page alone knows: how its rows are
// written, whether rows still there may be drawn no more, what a press on a fold does, and
// what the address says of what is open.
const walk = new Walk(tree, { draw: drawRows, hides, unfold, follows });

/** Says at the foot whether the house is live, where it was read from and what couldn't be. */
function sayWhen(): void {
  const stands = standings.worst();
  tell(asof, footOf(stands, network, hearing.problems()), stands?.state ?? "connecting");
}

/** The outline as it stands, or the sentence that stands in its place while it draws no row. */
function drawn(): string {
  const empty = emptyOf(standings.worst()?.state, network);
  if (network === undefined || house === undefined || empty !== "") {
    return empty === "" ? "" : `<p class="empty">${escaped(empty)}</p>`;
  }
  const now = Date.now() / MILLISECONDS;
  return outline({ network, house, mycelium, now }, { path: walk.path, unfolded, query });
}

// What the outline was last written with, so the same markup is never written twice.
let written: string | undefined;

/**
 * Writes `html` as the outline, only where it differs from what stands there, so a record that
 * changes nothing drawn leaves the page as it stood. A way out that held focus holds it again
 * once drawn, found by the key it wears, since only the row open deepest draws its ways out;
 * where it is drawn no more the outline takes focus, so the keys stay with it.
 */
function write(html: string): void {
  if (html === written) {
    return;
  }
  written = html;
  const held = document.activeElement;
  const inside = held instanceof HTMLAnchorElement && tree.contains(held);
  const way = inside ? held.dataset["way"] : undefined;
  tree.innerHTML = html;
  if (way !== undefined) {
    const again = tree.querySelector<HTMLElement>(`.ways a[data-way="${way}"]`);
    (again ?? tree).focus({ preventScroll: true });
  }
}

/**
 * Writes the outline's rows as they stand, for the walk, which shuts what a row that's gone
 * held open, has the address follow and marks the cursor.
 */
function drawRows(): boolean {
  write(drawn());
  // A visit held unseen until the house drew (index.html's `waits`) is shown now that it
  // has, or that the page has said why it draws none.
  if (tree.childElementCount > 0) {
    document.documentElement.classList.remove("waits");
  }
  return true;
}

/**
 * Whether a row drawn no more may still be there: a name being found hides rows of the
 * house, so nothing shuts for one, and nor does it before net has told of any.
 */
function hides(): boolean {
  return query.trim() !== "" || network === undefined;
}

let drawing = 0;

function draw(): void {
  drawing = 0;
  network = networkOf(watched, told);
  house = network === undefined ? undefined : houseOf(network);
  sayWhen();
  walk.redraw({ arriving: false, scroll: false });
  land();
}

/** Draws once in the next frame, however many watches moved before it. */
function drawSoon(): void {
  if (drawing === 0) {
    drawing = requestAnimationFrame(draw);
  }
}

// ---- Where the address lands, and where it follows what's open. ----

let landed = "";

/** Opens what opening the device `id` opens, the cursor on it. */
function openTo(id: string): void {
  const opens = house === undefined ? undefined : opening(id, house);
  if (opens === undefined) {
    return;
  }
  walk.path = opens.path;
  for (const each of opens.unfolds) {
    unfolded.add(each);
  }
  const named = walk.path.at(-1);
  if (named !== undefined) {
    walk.putOn(named);
  }
  walk.redraw({ arriving: false, scroll: true });
}

/** Opens the device the address names: its storey, and the device inside it. */
function land(): void {
  if (network === undefined || location.hash === landed) {
    return;
  }
  const id = linkedTo(network, location.hash);
  if (id === null) {
    return;
  }
  landed = location.hash;
  openTo(id);
}

/** Says the device that's open in the address, so a reload or a link opens it again. */
function follows(): void {
  if (network === undefined) {
    return;
  }
  const address = addressed(walk.path, network);
  if (location.hash !== address) {
    history.replaceState(null, "", address === "" ? location.pathname + location.search : address);
    landed = address;
  }
}

globalThis.addEventListener("hashchange", land);

// ---- Finding. ----

/** Shows the find in the head's line, or the word that asks for it once it holds nothing. */
function showFinding(): void {
  const asked = query !== "" || document.activeElement === find;
  finding.hidden = !asked;
  findWay.hidden = asked;
}

/** Gives the find the room of the words it holds and no more, since it draws no box to fill. */
function roomFor(words: string): void {
  find.size = Math.max(1, words.length);
}

/** Turns the head's word into the find, ready to be typed in. */
function startFinding(): void {
  finding.hidden = false;
  findWay.hidden = true;
  find.focus();
  find.select();
}

/** Lets go of a name being found, so the outline is the house again. */
function letGo(): void {
  if (query !== "") {
    query = "";
    find.value = "";
    roomFor(query);
    walk.redraw({ arriving: false, scroll: true });
  }
  if (document.activeElement === find || document.activeElement === findStop) {
    tree.focus({ preventScroll: true });
  }
  showFinding();
}

/** Goes to a device found, where it is in the house: its storey opened and it inside. */
function goTo(id: string): void {
  const device = deviceOf(id);
  query = "";
  find.value = "";
  roomFor(query);
  tree.focus({ preventScroll: true });
  showFinding();
  if (device !== undefined) {
    openTo(device);
    follows();
  }
}

// ---- Opening and shutting. ----

/** Opens or shuts the fold named `id`, the rows it stands for drawn after it at its level. */
function unfold(id: string): void {
  if (unfolded.has(id)) {
    unfolded.delete(id);
    // What a fold showed goes with it, the rest of those at rest and one of them that's open.
    if (id === AT_REST) {
      unfolded.delete(MORE_AT_REST);
      if (rowOf(tree, walk.path[0] ?? null)?.classList.contains("resting") === true) {
        walk.path = [];
      }
    }
  } else {
    unfolded.add(id);
  }
  walk.redraw({ arriving: false, scroll: true });
  follows();
}

/** Whether the row named `id` is a device a find matched, drawn wherever it is in the house. */
function isFound(id: string | null): boolean {
  return rowOf(tree, id)?.classList.contains("found") === true;
}

/**
 * A press on the row named `id`: the walk's, which opens it in place or shuts it, but for a
 * row found, which holds nothing to open, so the press goes to where it is in the house.
 */
function press(id: string): void {
  if (isFound(id)) {
    walk.putOn(id);
    goTo(id);
  } else {
    walk.toggle(id);
  }
}

/** Return on the row the cursor is on, which is a press on it. */
function pressHere(): void {
  if (walk.cursor !== null) {
    press(walk.cursor);
  }
}

/**
 * Steps out as the walk does, a level at a press. While a name is being found the rows open
 * under it aren't drawn for the walk to shut, so stepping out lets go of the name instead.
 */
function stepOut(): void {
  if (query === "") {
    walk.stepOut();
  } else {
    letGo();
  }
}

// ---- Keys, presses and the pointer. ----

// The keys that walk the outline are every outline's, the kit's. The page's own beside them
// are its ways out and its find, and the three that step out and Return, which are the walk's
// but for a name being found.
const actions: Actions = {
  ...walk.keys(),
  Enter: pressHere,
  "-": stepOut,
  ArrowLeft: stepOut,
  Escape: stepOut,
  m: () => walk.way("m"),
  o: () => walk.way("o"),
  "/": startFinding,
};

listen({
  help: keys,
  actions,
  // A row's own line is where the cursor is, so the keys answer on it; a way out of a row and
  // the head's controls are pressed by keys of their own.
  answersAt: (target) =>
    target.closest("a, button, select, summary")?.matches("#outline :is(.line, .kid)") ?? true,
});

/** The row whose own line `target` is on or in, by its name, and none for what a row holds. */
function rowAt(target: EventTarget | null): string | undefined {
  const line = target instanceof Element ? target.closest(".line, .kid") : null;
  return line?.parentElement?.dataset["id"];
}

tree.addEventListener("click", (event) => {
  const id = rowAt(event.target);
  // A press with a key held is the browser's own, which opens a device's address in a tab.
  if (id === undefined || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) {
    return;
  }
  event.preventDefault();
  // The line pressed is drawn again, so the outline takes focus and the keys stay with it.
  tree.focus({ preventScroll: true });
  press(id);
});

// Where the pointer last was. A page scrolling under a still pointer tells of a move too, and
// that gives no row the cursor: only a pointer that went somewhere does, as a key would.
let pointer = "";
tree.addEventListener("pointermove", (event) => {
  const at = `${event.clientX},${event.clientY}`;
  const id = rowAt(event.target);
  // Moved onto the row the cursor only stood on, the pointer makes it the reader's own.
  if (at !== pointer && id !== undefined && !(walk.put && id === walk.cursor)) {
    walk.putOn(id);
    walk.mark({ arriving: true, scroll: false });
  }
  pointer = at;
});

/**
 * Makes the keys the list of keys offers to a tap one stop for Tab: the arrows, Home and End
 * move among them and Tab comes back to the one last left, so the list is passed in a press.
 */
function oneStop(help: HTMLDialogElement): void {
  const taps = [...help.querySelectorAll<HTMLElement>("dt [role=button]")];
  const keep = (stop: HTMLElement | undefined): void => {
    for (const tap of taps) {
      tap.tabIndex = tap === stop ? 0 : -1;
    }
  };
  keep(taps[0]);
  help.addEventListener("focusin", (event) => {
    const on = taps.find((tap) => tap === event.target);
    if (on !== undefined) {
      keep(on);
    }
  });
  help.addEventListener("keydown", (event) => {
    const at = taps.findIndex((tap) => tap === event.target);
    const last = taps.length - 1;
    // Past either end an arrow comes round to the other.
    const steps: { readonly [key: string]: number } = {
      ArrowDown: at === last ? 0 : at + 1,
      ArrowRight: at === last ? 0 : at + 1,
      ArrowUp: at === 0 ? last : at - 1,
      ArrowLeft: at === 0 ? last : at - 1,
      Home: 0,
      End: last,
    };
    const to = Object.hasOwn(steps, event.key) ? steps[event.key] : undefined;
    // A chord is the browser's or the reader's, as Alt with an arrow goes back a page.
    const chord = event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
    if (at !== -1 && to !== undefined && !chord) {
      event.preventDefault();
      taps[to]?.focus();
    }
  });
}

// A key tapped in the list of keys acts as pressed, the list closing first; the outline takes
// the keys back unless the act gave them on, as the find's does.
pressable("#keys dt kbd", closing(keys, { ...actions, Return: pressHere }), () => {
  const on = document.activeElement;
  if (on === null || on === document.body || on.matches(".way-keys")) {
    tree.focus({ preventScroll: true });
  }
});
oneStop(keys);

findWay.addEventListener("click", startFinding);
findStop.addEventListener("click", letGo);
find.addEventListener("input", () => {
  query = find.value;
  roomFor(query);
  walk.redraw({ arriving: false, scroll: false });
});
find.addEventListener("blur", showFinding);

/** What each of the find's own keys does while it holds the keys. */
const FIND_KEYS: { readonly [key: string]: () => void } = {
  // Return goes to the device the cursor is on, the first found until an arrow moves it, and
  // stays in the find where nothing was.
  Enter: () => {
    if (isFound(walk.cursor)) {
      pressHere();
    }
  },
  Escape: letGo,
  ArrowDown: () => walk.step(1),
  ArrowUp: () => walk.step(-1),
};

find.addEventListener("keydown", (event) => {
  const act = Object.hasOwn(FIND_KEYS, event.key) ? FIND_KEYS[event.key] : undefined;
  if (act !== undefined) {
    event.preventDefault();
    act();
  }
});

themeSwitch();

// ---- What's watched. ----

/** Says how net's feeds stand: at the foot, and in the outline's place while it draws no row. */
function sayStands(): void {
  sayWhen();
  drawSoon();
}

function watch(kind: (typeof KINDS)[number]): Held {
  const page = {
    told: () => told.add(kind),
    stood: (stands: Standing) => standings.set(kind, stands),
    drawSoon,
    sayStands,
  };
  return follow({ feed: "net", kind }, heeding(hearing, kind, page)).held;
}

const watched: Watched = {
  device: watch("device"),
  link: watch("link"),
  source: watch("source"),
  internet: watch("internet"),
  concern: watch("concern"),
};

followMycelium((read) => {
  mycelium = read;
  drawSoon();
});

// Ages are told against now, so they're told again each minute while nothing moves; a drawing
// that says the same writes nothing.
setInterval(drawSoon, MINUTE_MS);

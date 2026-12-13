// Your home network, now: net's records drawn as one outline, the house a
// storey a row, then the line in, each row opened in place under itself, a
// storey to its devices and a device to its trace out to the internet. It
// watches net's devices, links, sources, internet and concerns over the
// sites' server, so the house moves the moment net's does, and the one
// line at its foot says whether what it shows is live and since when.
// Nothing under the reader moves unless they moved it: what's open and the
// cursor stay put through every drawing, through a net that starts again
// and tells no house until it has read eero's, and through a device carried
// to another floor, which is followed there. The outline is written only
// where a record changed what it says, and its ages are told again in place.
// Where the reader is and what they have open are the kit's walk's
// (walk.ts there), as on every page drawn as one outline; what is here
// beside it is what only this page knows: its drawing and its find. Where
// its address lands, and what waits for a house not yet told, are
// arrival.ts's.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { type Actions, listen } from "../../local-sites/kit/keys.ts";
import { rowOf } from "../../local-sites/kit/outline.ts";
import type { Held } from "../../local-sites/kit/records.ts";
import { tell } from "../../local-sites/kit/status.ts";
import { closing, pressable } from "../../local-sites/kit/steps.ts";
import { themeSwitch } from "../../local-sites/kit/theme.ts";
import { minus, Walk } from "../../local-sites/kit/walk.ts";
import { Arrival } from "./arrival.ts";
import { followMycelium } from "./beside.ts";
import { placed } from "./draw.ts";
import { Hearing, heeding } from "./hearing.ts";
import { type KINDS, type Network, networkOf, type Watched } from "./model.ts";
import { type Mycelium, myceliumOf } from "./mycelium.ts";
import { deviceOf, foundIn, idOf } from "./outline.ts";
import { agesAgain, element, oneStop, pointed, pressed, write } from "./page.ts";
import { finding, footOf, saidInside, Standings } from "./standing.ts";
import { type House, houseOf } from "./storeys.ts";
import { following, opening } from "./where.ts";

const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const findWay = element("#find-way", HTMLButtonElement);
const findShown = element("#finding", HTMLSpanElement);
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
let query = "";
// The row the reader is on and the rows opened in place are the walk's, the kit's, as every
// outline's are, and it asks the page only what the page alone knows: how its rows are
// written, whether rows still there may be drawn no more, and what the address says of what
// is open.
const walk = new Walk(tree, { draw: drawRows, hides, follows: () => arrival.follows() });
// Where the address lands, what it says of what is open, and what waits while net tells no
// house, the cursor's row and an address not yet landed on, are the arrival's (arrival.ts).
const arrival = new Arrival({
  walk,
  read: lastRead,
  leaveFind: () => {
    if (seeking()) {
      leaveFind();
    }
  },
  say: sayWhen,
});

/** The network and its house as last read, or neither until net has told every kind. */
function lastRead(): { readonly network: Network; readonly house: House } | undefined {
  return network === undefined || house === undefined ? undefined : { network, house };
}

/** Whether a name is being found: the find holds more than spaces, so the outline is its. */
function seeking(): boolean {
  return query.trim() !== "";
}

/**
 * Says at the foot whether the house is live, where it was read from and what couldn't be,
 * naming only a silent source whose reason the outline says as it stands, then, while it is
 * live, what a landing had to say of the house now.
 */
function sayWhen(): void {
  const stands = standings.worst();
  const held = lastRead();
  // The outline says no source's reason while it is the rows a find matched, and its own
  // while a sentence stands in its place, whatever the find holds.
  const found = finding(stands?.state, network, query);
  const inside = held === undefined ? undefined : saidInside(held.network, held.house, found);
  const foot = footOf(stands, network, hearing.problems(), inside);
  const landing = stands?.state === "live" ? arrival.says : "";
  tell(asof, [foot, landing].filter(Boolean).join(" "), stands?.state ?? "connecting");
}

/** The outline as it stands, or the sentence that stands in its place while it draws no row. */
function drawn(): string {
  const held = lastRead();
  const reading =
    held === undefined ? undefined : { ...held, mycelium, now: Date.now() / MILLISECONDS };
  return placed(standings.worst()?.state, reading, { path: walk.path, query });
}

/**
 * Writes the outline's rows as they stand, for the walk, which shuts what a row that's gone
 * held open, has the address follow and marks the cursor; and says the foot again, which
 * names what the outline as it stands says the reason of.
 */
function drawRows(): boolean {
  write(tree, drawn());
  sayWhen();
  // A visit held unseen until the house drew (index.html's `waits`) is shown now that it
  // has, or that the page has said why it draws none.
  if (tree.childElementCount > 0) {
    document.documentElement.classList.remove("waits");
  }
  return true;
}

/**
 * Whether a row drawn no more may still be there: a name being found hides rows of the
 * house, so nothing shuts for one; nor does it until the mesh has told the house, as when
 * net starts again and tells every kind empty until its first reading is done, and in a
 * round where eero's record isn't read, the first after a login, when net tells the modem
 * and the switch alone. What was open is open again once the house is told.
 */
function hides(): boolean {
  return seeking() || !arrival.housed;
}

let drawing = 0;

function draw(): void {
  drawing = 0;
  network = networkOf(watched, told);
  house = network === undefined ? undefined : houseOf(network);
  // A device open on one storey and heard on another next is followed there, so what the
  // reader opened stays open; the window follows only where the cursor is on that device.
  const was = walk.path;
  if (house !== undefined) {
    walk.path = following(was, house);
  }
  const carried = walk.path !== was && walk.cursor === was.at(-1);
  arrival.keepCursor();
  walk.redraw({ arriving: false, scroll: carried });
  arrival.land();
}

/** Draws once in the next frame, however many watches moved before it. */
function drawSoon(): void {
  if (drawing === 0) {
    drawing = requestAnimationFrame(draw);
  }
}

// ---- Finding. ----

// The row the cursor stood on when a name began to be found, which it goes back to when the
// name is let go, since finding moves it to what was found.
let stood: string | null = null;

/**
 * Shows the find in the head's line, or the word that asks for it once it holds no name. A
 * find left holding only spaces holds none, so the spaces go with it.
 */
function showFinding(): void {
  const asked = seeking() || document.activeElement === find;
  if (!asked) {
    forget();
  }
  findShown.hidden = !asked;
  findWay.hidden = asked;
}

/** Takes what the find holds away, drawing nothing. */
function forget(): void {
  query = "";
  find.value = "";
  roomFor(query);
}

/** Gives the find the room of the words it holds and no more, since it draws no box to fill. */
function roomFor(words: string): void {
  find.size = Math.max(1, words.length);
}

/** Turns the head's word into the find, ready to be typed in. */
function startFinding(): void {
  findShown.hidden = false;
  findWay.hidden = true;
  find.focus();
  find.select();
}

/**
 * Lets go of a name being found, so the outline is the house again, the cursor back on the
 * row it stood on before the find moved it.
 */
function letGo(): void {
  if (seeking()) {
    forget();
    if (stood !== null) {
      walk.putOn(stood);
    }
    walk.redraw({ arriving: false, scroll: true });
  }
  stood = null;
  if (document.activeElement === find || document.activeElement === findStop) {
    tree.focus({ preventScroll: true });
  }
  showFinding();
}

/** Leaves the find for the house without drawing: its words gone, the keys the outline's. */
function leaveFind(): void {
  forget();
  stood = null;
  tree.focus({ preventScroll: true });
  showFinding();
}

/** Goes to a device found, where it is in the house: its storey opened and it inside. */
function goTo(id: string): void {
  const device = deviceOf(id);
  leaveFind();
  if (device !== undefined && house !== undefined) {
    arrival.openTo(opening(device, house));
    arrival.follows();
  }
}

/**
 * Takes what the find holds as the name being found, the cursor going to the first device
 * found, so Return goes to it whatever row the reader was on, until an arrow moves it. A find
 * emptied by hand, its letters deleted or typed over with spaces, names nothing again, so the
 * cursor goes back to the row it stood on.
 */
function findFor(words: string): void {
  const was = seeking();
  if (!was) {
    stood = walk.cursor;
  }
  query = words;
  roomFor(query);
  const [first] = house === undefined ? [] : foundIn(house, query);
  if (first !== undefined) {
    walk.putOn(idOf("device", first.device.id));
  } else if (was && !seeking() && stood !== null) {
    walk.putOn(stood);
  }
  walk.redraw({ arriving: false, scroll: false });
}

// ---- Opening and shutting. ----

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
 * under it aren't drawn for the walk to shut, so stepping out lets go of the name instead. A
 * find holding only spaces finds none, and the house is what is drawn, so the step is the
 * walk's.
 */
function stepOut(): void {
  if (seeking()) {
    letGo();
  } else {
    walk.stepOut();
  }
}

// ---- Keys, presses and the pointer. ----

// The keys that walk the outline are every outline's, the kit's. The page's own beside them
// are its ways out and its find, and the three that step out and Return, which are the walk's
// but for a name being found.
const actions: Actions = {
  ...walk.keys(),
  Enter: pressHere,
  "-": minus([seeking, letGo], [() => walk.path.length > 0, () => walk.stepOut()]),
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

pressed(tree, press);
// Moved onto the row the cursor only stood on, the pointer makes it the reader's own, as it
// does the row the cursor stands on while the one it was put on waits for the house.
pointed(tree, (id) => {
  arrival.cursorMoved();
  if (!(walk.put && id === walk.cursor)) {
    walk.putOn(id);
    walk.mark({ arriving: true, scroll: false });
  }
});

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
find.addEventListener("input", () => findFor(find.value));
find.addEventListener("blur", showFinding);

/** What each of the find's own keys does while it holds the keys. */
const FIND_KEYS: { readonly [key: string]: () => void } = {
  // Return goes to the device the cursor is on, which typing puts on the first found and an
  // arrow moves, and stays in the find where nothing was.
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

// Ages are told against now, so they're told again each minute, in place: nothing else of
// the outline says the time, so nothing else is drawn for a minute passing.
setInterval(() => agesAgain(tree), MINUTE_MS);

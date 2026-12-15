// Your home, now: each device in the house drawn as itself, a row each,
// opened in place to its controls where they stand, a control to the
// values it may take, each with the line that sets it shown whole, which a
// press copies for the reader to run. It watches net's device records over
// the sites' server, so a device moves the moment net reads it again, and
// the one line at its foot says whether what it shows is live and since
// when. The page changes nothing: no load, address, key or press of it
// sets anything, and the only thing it writes is a line to the clipboard,
// shown before it is copied. Where the reader is and what they have open
// are the kit's walk's (walk.ts there), as on every page drawn as one
// outline.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import { type Actions, listen } from "../../local-sites/kit/keys.ts";
import { rowOf } from "../../local-sites/kit/outline.ts";
import { pointed, pressed } from "../../local-sites/kit/pressed.ts";
import type { Held, Moved } from "../../local-sites/kit/records.ts";
import { said, tell } from "../../local-sites/kit/status.ts";
import { minus, Walk } from "../../local-sites/kit/walk.ts";
import { opens, outline, UNTOLD, unlinedSaid } from "./draw.ts";
import { Away, Heard, Kept } from "./heard.ts";
import { type House, houseOf } from "./model.ts";
import { agesAgain, element, write } from "./page.ts";
import { fragmentOf } from "./words.ts";

const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const keys = element("#keys", HTMLDivElement);

const MILLISECONDS = 1000;
/** How often the page tells its ages again while no record moves. */
const MINUTE_MS = 60_000;
/** What the foot says after how live the page is: what the page never does. */
const READS = "This page reads the house and changes nothing; each line it copies is yours to run.";

let house: House | undefined;
let standing: Standing | undefined;
// What the page last said beside how it stands: a line copied, or one that couldn't be, kept
// until the reader opens or shuts a row or the page's standing changes.
let copied = "";
// How many times the reader's way has moved, so words said a frame late are dropped once it has.
let walks = 0;
// What the watch couldn't read, said until net's records come whole again.
const heard = new Heard();
// How the watch of the consoles away stands, and what it couldn't read.
const away = new Away();
// The row the cursor goes back to once a device kept open is drawn again.
const kept = new Kept();

/**
 * Whether what is open is kept though its row isn't drawn. It is while the house holds no
 * device the page draws, as in net's first minute, when it tells every kind empty, or a round
 * before eero has written. It is too while the consoles away aren't drawn, their watch stale or
 * not yet told whole again, for a device open that isn't among the places, which may be one of
 * them: it opens again with its address kept once they are, and shuts if they come without it.
 */
function hides(): boolean {
  if (house === undefined || house.places.length === 0) {
    return true;
  }
  const [open] = walk.path;
  return away.holds(
    open,
    house.places.map((each) => each.id),
  );
}

// The row the reader is on and the rows opened in place are the walk's, as every outline's
// are; it asks the page only how its rows are written and what the address says.
const walk = new Walk(tree, { draw: drawRows, hides, follows });

/** Says at the foot whether the house is live and since when, then what the page did. */
function sayWhen(): void {
  if (standing === undefined) {
    return;
  }
  const unread = house === undefined || house.unread === 0 ? "" : unreadSaid(house.unread);
  const live = standing.state === "live" ? READS : "";
  const words = [said(standing), live, unread, heard.said(), away.said(), copied];
  tell(asof, words.filter(Boolean).join(" "), standing.state);
}

/** How many of net's device records the page couldn't read, in a sentence. */
function unreadSaid(count: number): string {
  return count === 1
    ? "One of net's device records couldn't be read."
    : `${count} of net's device records couldn't be read.`;
}

/**
 * Writes the outline's rows as they stand, for the walk, and says the foot again. Before net
 * has told the house, a feed that isn't live says so in the outline's place.
 */
function drawRows(): boolean {
  if (house === undefined && (standing === undefined || standing.state === "live")) {
    return false;
  }
  const now = Date.now() / MILLISECONDS;
  write(tree, house === undefined ? UNTOLD : outline({ house, now, shown: { path: walk.path } }));
  sayWhen();
  // A visit held unseen until the house drew (index.html's `waits`) is shown now that it has.
  document.documentElement.classList.remove("waits");
  return true;
}

/**
 * Writes in the address the device open, so a link back lands on it, or none. The reader's own
 * walk says where they mean to be, so an address still waiting is spent, never to open later.
 */
function follows(): void {
  copied = "";
  landing = "";
  walks += 1;
  const [open] = walk.path;
  const device = open === undefined ? undefined : house?.places.find((each) => each.id === open);
  const hash =
    house === undefined || device === undefined
      ? ""
      : `#device=${encodeURIComponent(fragmentOf(house, device))}`;
  if (location.hash !== hash) {
    history.replaceState(null, "", hash === "" ? location.pathname : hash);
  }
}

// The address's device, opened once the house holds a device, then spent, as it is by the
// reader walking first: the address is the page's to keep after that, and only says what is open.
let landing = location.hash;

/**
 * Opens the device the address names, the first time the house holds a device after it
 * changed, answering whether it did; a round that tells none leaves the address to try again,
 * as does one naming nothing while the consoles away aren't drawn (`Away.lands`).
 */
function land(): boolean {
  if (house === undefined || landing === "" || house.places.length === 0) {
    return false;
  }
  const device = away.lands(house, landing);
  if (device === "waits") {
    return false;
  }
  landing = "";
  if (device !== undefined && house.places.some((each) => each.id === device.id)) {
    walk.path = holdsNothing(device.id) ? [] : [device.id];
    walk.putOn(device.id);
    return true;
  }
  return false;
}

/**
 * Draws the house again, the window moving only to a device the address opened, and the cursor
 * back to a device kept open once its row is drawn again.
 */
function draw(): void {
  const landed = land();
  const [open] = walk.path;
  const drawn = house?.places.some((each) => each.id === open) ?? false;
  kept.keep(walk, open !== undefined && !drawn && hides());
  walk.redraw({ arriving: false, scroll: landed });
  kept.settled(walk);
}

// ---- Pressing a row. ----

/** What the foot says where the browser keeps the clipboard from the page. */
const KEPT = "The browser kept the clipboard from the page; the line is on its row to type.";

/**
 * Says `words` at the foot, cleared first for a frame so the same words said again, as a
 * second copy of one line, are told again rather than left as they stood. A walk inside that
 * frame cleared them for the row it went to, so they aren't written back under it.
 */
function sayDone(words: string): void {
  copied = "";
  sayWhen();
  const at = walks;
  requestAnimationFrame(() => {
    if (at === walks) {
      copied = words;
      sayWhen();
    }
  });
}

/**
 * Copies the line a value sets, which its row shows whole, and says so at the foot. A
 * clipboard the browser keeps from the page says so too, as does one a page outside a secure
 * context has none of.
 */
function copy(line: string): void {
  if (!("clipboard" in navigator)) {
    sayDone(KEPT);
    return;
  }
  navigator.clipboard.writeText(line).then(
    () => sayDone(`Copied ${line}.`),
    () => sayDone(KEPT),
  );
}

/**
 * A press on the row named `id`: a value's copies the line that sets it, a value with no line
 * says why it has none (net can't name it, it stands there, or no line is sure to reach it),
 * and any other row opens in place or shuts, as the walk does.
 */
function press(id: string): void {
  const row = rowOf(tree, id);
  const line = row?.dataset["line"];
  if (line !== undefined) {
    walk.putOn(id);
    walk.mark({ arriving: false, scroll: false });
    copy(line);
  } else if (row?.classList.contains("value") === true) {
    sayDone(unlinedSaid(row.classList));
  } else if (holdsNothing(id)) {
    walk.putOn(id);
    walk.mark({ arriving: false, scroll: false });
  } else {
    walk.toggle(id);
  }
}

/**
 * Whether `id` is a device that holds nothing to open, a console away never seen on, which a
 * press or an address only puts the cursor on: opening it would shut what is open for nothing.
 */
function holdsNothing(id: string): boolean {
  const place = house?.places.find((each) => each.id === id);
  return (
    house !== undefined && place !== undefined && !opens(house, place, Date.now() / MILLISECONDS)
  );
}

/**
 * Takes the open device's way out on `key`. The kit's walk looks for a way only under the row
 * open deepest, which here is a control once one is open, while the way is the device's.
 */
function wayOut(key: string): void {
  tree
    .querySelector<HTMLAnchorElement>(`:scope > .open > [role=group] > .ways a[data-way="${key}"]`)
    ?.click();
}

/** Return on the row the cursor is on, which is a press on it. */
function pressHere(): void {
  if (walk.cursor !== null) {
    press(walk.cursor);
  }
}

const actions: Actions = {
  ...walk.keys(),
  Enter: pressHere,
  "-": minus([() => walk.path.length > 0, () => walk.stepOut()]),
  n: () => wayOut("n"),
};

listen({
  help: keys,
  actions,
  answersAt: (target) =>
    target.closest("a, button, select, summary")?.matches("#outline :is(.line, .kid)") ?? true,
});

pressed(tree, press);
pointed(tree, (id) => {
  if (!(walk.put && id === walk.cursor)) {
    walk.putOn(id);
    walk.mark({ arriving: true, scroll: false });
  }
});

addEventListener("hashchange", () => {
  landing = location.hash;
  draw();
});

// ---- What's watched. ----

// The devices as net last told them. The consoles off the network are drawn as `away` says,
// only while their watch is live and told whole since, and the foot counts only the devices'
// watch in how the page stands, saying of the consoles away only that they aren't shown.
let devices: Held | undefined;

// The frame the house is next drawn in, once both watches have spoken, or none asked for.
let drawing = 0;

/**
 * The house again from what both watches hold, drawn once in the next frame however many of
 * them moved before it, as the network page draws: a console crossing from the devices to the
 * consoles away comes as a change on each watch, and where both come inside one frame it is
 * drawn in one place or the other, never gone between, so what is open in it stays open.
 */
function told(): void {
  if (devices === undefined || drawing !== 0) {
    return;
  }
  drawing = requestAnimationFrame(() => {
    drawing = 0;
    if (devices !== undefined) {
      house = houseOf(devices.all(), away.now(awayWatch.held.all()));
      draw();
    }
  });
}

const awayWatch = follow(
  { feed: "net", kind: "away" },
  {
    moved: (_held: Held, change: Moved) => {
      away.moved(change.whole);
      told();
    },
    stands: (stood) => {
      if (away.stands(stood)) {
        told();
      } else {
        sayWhen();
      }
    },
    problem: (what) => {
      away.heard.problem(what);
      sayWhen();
    },
  },
);

follow(
  { feed: "net", kind: "device" },
  {
    moved: (held: Held, change: Moved) => {
      heard.moved(change.whole);
      devices = held;
      told();
    },
    stands: (now) => {
      if (now.state !== standing?.state) {
        copied = "";
      }
      standing = now;
      // Before the house is told, a feed that isn't live is said in the outline's place.
      if (house === undefined) {
        draw();
      } else {
        sayWhen();
      }
    },
    problem: (what) => {
      heard.problem(what);
      sayWhen();
    },
  },
);

// Ages are told against now, so they're told again each minute, in place.
setInterval(() => agesAgain(tree), MINUTE_MS);

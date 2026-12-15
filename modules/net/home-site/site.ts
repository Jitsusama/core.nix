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
import type { Held } from "../../local-sites/kit/records.ts";
import { said, tell } from "../../local-sites/kit/status.ts";
import { minus, Walk } from "../../local-sites/kit/walk.ts";
import { outline } from "./draw.ts";
import { type House, houseOf } from "./model.ts";
import { agesAgain, element, write } from "./page.ts";
import { fragmentOf, namedBy } from "./words.ts";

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
// What the page last said beside how it stands: a line copied, or one that couldn't be.
let copied = "";
// The last thing the watch couldn't read, said until net's records come whole again.
let heard = "";

// The row the reader is on and the rows opened in place are the walk's, as every outline's
// are; it asks the page only how its rows are written and what the address says.
const walk = new Walk(tree, { draw: drawRows, follows });

/** Says at the foot whether the house is live and since when, then what the page did. */
function sayWhen(): void {
  if (standing === undefined) {
    return;
  }
  const unread = house === undefined || house.unread === 0 ? "" : unreadSaid(house.unread);
  const words = [said(standing), standing.state === "live" ? READS : "", unread, heard, copied];
  tell(asof, words.filter(Boolean).join(" "), standing.state);
}

/** How many of net's device records the page couldn't read, in a sentence. */
function unreadSaid(count: number): string {
  return count === 1
    ? "One of net's device records couldn't be read."
    : `${count} of net's device records couldn't be read.`;
}

/** Writes the outline's rows as they stand, for the walk, and says the foot again. */
function drawRows(): boolean {
  if (house === undefined) {
    return false;
  }
  write(tree, outline({ house, now: Date.now() / MILLISECONDS, shown: { path: walk.path } }));
  sayWhen();
  // A visit held unseen until the house drew (index.html's `waits`) is shown now that it has.
  document.documentElement.classList.remove("waits");
  return true;
}

/** Writes in the address the device open, so a link back lands on it, or none. */
function follows(): void {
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

// The address's device, opened once the house is told, then spent: the address is the page's
// to keep after that, and only says what is open.
let landing = location.hash;

/** Opens the device the address names, the first time the house is told after it changed. */
function land(): void {
  if (house === undefined || landing === "") {
    return;
  }
  const device = namedBy(house, landing);
  landing = "";
  if (device !== undefined && house.places.some((each) => each.id === device.id)) {
    walk.path = [device.id];
    walk.putOn(device.id);
  }
}

function draw(): void {
  land();
  walk.redraw({ arriving: false, scroll: true });
}

// ---- Pressing a row. ----

/**
 * Copies the line a value sets, which its row shows whole, and says so at the foot. A
 * clipboard the browser keeps from the page says so too, and the line stays on the row to
 * select.
 */
function copy(line: string): void {
  navigator.clipboard.writeText(line).then(
    () => {
      copied = `Copied ${line}.`;
      sayWhen();
    },
    () => {
      copied = "The browser kept the clipboard from the page, so select the line to copy it.";
      sayWhen();
    },
  );
}

/**
 * A press on the row named `id`: a value's copies the line that sets it, a value that stands
 * already says so, and any other row opens in place or shuts, as the walk does.
 */
function press(id: string): void {
  const row = rowOf(tree, id);
  const line = row?.dataset["line"];
  if (line !== undefined) {
    walk.putOn(id);
    walk.mark({ arriving: false, scroll: false });
    copy(line);
  } else if (row?.classList.contains("value") === true) {
    copied = "It stands there already.";
    sayWhen();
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

const actions: Actions = {
  ...walk.keys(),
  Enter: pressHere,
  "-": minus([() => walk.path.length > 0, () => walk.stepOut()]),
  n: () => walk.way("n"),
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

follow(
  { feed: "net", kind: "device" },
  {
    moved: (held: Held) => {
      heard = "";
      house = houseOf(held.all());
      draw();
    },
    stands: (now) => {
      standing = now;
      sayWhen();
    },
    problem: (what) => {
      heard = `Couldn't read what net said: ${what}.`;
      sayWhen();
    },
  },
);

// Ages are told against now, so they're told again each minute, in place.
setInterval(() => agesAgain(tree), MINUTE_MS);

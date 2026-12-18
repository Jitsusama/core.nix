// Your mycelium, now: every cell at work for Joel, set where its talk puts
// it. The page watches the machine's node over the sites' server (feeds.ts),
// makes of each reading the web it draws (web.ts), lays that out once and
// keeps every mark's place after (placing.ts), and draws it (stage.ts). The
// keys walk the marks, Return goes in to one, and the same cells stand as an
// outline a key away (outlining.ts), walked as every outline is, by the
// kit's walk. Nothing under the reader moves unless they moved it: the
// cursor, what is open and every mark stay put through each reading. An
// earlier moment of the day (playing.ts) is drawn in the map and listed in
// the outline alike, whichever stands when the day is played.

import { followed } from "../../local-sites/kit/acting.ts";
import { hearActs, sayTo } from "./acting.ts";
import { allowed } from "./acts.ts";
import { Address } from "./address.ts";
import { turnNames } from "./bare.ts";
import { type Watches, watch } from "./feeds.ts";
import { footOf } from "./foot.ts";
import { Finder } from "./finder.ts";
import { atClosest, stayed, walkedOn } from "./follow.ts";
import { writeFoot } from "./footing.ts";
import { LET_GO, Pointer } from "./held.ts";
import { hearKeys } from "./keymap.ts";
import type { Now } from "./model.ts";
import { holdingOf, NETWORK_LET_GO, networkWords, ownOf, untoldWords } from "./network.ts";
import { Outlining } from "./outlining.ts";
import { browsers, footStands, frameOf, pageParts, turnTo, windowChanges } from "./page.ts";
import { Placing } from "./placing.ts";
import { Playing } from "./playing.ts";
import { busiest } from "./said.ts";
import { stepBy } from "./scale.ts";
import { Seeing } from "./seeing.ts";
import { Stage } from "./stage.ts";
import { type Step, walked, wayOf } from "./walk.ts";
import { needing, type Web } from "./web.ts";
import { Talking } from "./talking.ts";
import { Work } from "./work.ts";

const root = document.documentElement;
const parts = pageParts();
const { map, tree, asof, keys, outlineWay, nearWay, farWay, hung } = parts;

const stage = new Stage(parts.drawn);

let now: Now | undefined;
let web: Web | undefined;
// The cell the keys hold, none until a key or a press takes one and none once Escape lets
// it go, and the pointer, whose mark is drawn as theirs while it is on one (held.ts).
let cursor: string | null = null;
const pointer = new Pointer(
  map,
  () => draw(),
  (event) => stage.markAt(event),
);
// The cell opened.
let open: string | null = null;
// What the page last had to say of an act, kept at the foot until the next.
let note = "";
let last: Step | undefined;
let watches: Watches | undefined;
// What is open is said in the address, and what the address names is opened (address.ts).
const addressing = new Address();
// The one network the map is opened on, by its name, where an address named one
// (network.ts): held while the node tells of it, and waited on while it tells none by the
// name, until his first act. The view is fitted to it once, as the node first tells of it.
let network: string | null = null;
let fitted = false;

/** What the map holds of that network, as the node now tells it; nothing with none held. */
const holding = () =>
  now === undefined || web === undefined ? undefined : holdingOf(now.networks, network, web);

/** Its cells the map draws, which every other cell steps back from; none where it has none. */
const ownNow = (): ReadonlySet<string> | null => ownOf(holding());

/** Whether the page shows the outline in the map's place. */
const outlined = (): boolean => root.dataset["view"] === "outline";

/** Gives the keys back to the map, or to the outline standing in its place. */
const back = (): void => (outlined() ? tree : map).focus({ preventScroll: true });

const placing = new Placing(() => draw());
// The day played back: the moment the map is drawn at, by its scale and its keys.
const playing = new Playing(parts.day, {
  landed: (at) => watches?.landed(at) ?? null,
  show: (words) => show(words),
  back,
});
// How the map is seen (seeing.ts). The scale of the view's steps goes where a press or a
// key on it says, as plus and minus do. What is found is worked out where a draw reads it,
// not at each ask of the pointer's or a glide's.
const seeing = new Seeing(
  { map, ways: [nearWay, farWay], scale: parts.scale, stage, placing, pointer },
  () => ({ now, web, open, cursor, found: foundOf, outlined: outlined() }),
  (by) => nearer(by > 1, true, by),
);
const { hands } = seeing;

/** Says how the page stands at its foot, and in the tab's title how many need him. */
function sayFoot(): void {
  const foot = footOf({
    network: networkWords(holding()),
    now,
    web: placing.places === undefined ? undefined : web,
    standing: watches?.standing(),
    home: root.dataset["home"],
    unread: watches?.unread() ?? [],
    tieless: watches?.tieless() ?? false,
    past: playing.past,
    live: playing.live?.web,
    // A name the node, having said its networks, tells none by is said so while it is waited on.
    note: untoldWords(now?.networks, network) ?? note,
  });
  writeFoot(asof, foot);
}

/** Says `words` at the foot until the next act. */
function say(words: string): void {
  note = words;
  sayFoot();
}

/**
 * The marks that stand while the rest step back: those a find has found, else those of the
 * network held; none while nothing is being found and no network is held.
 */
const foundOf = (): ReadonlySet<string> | null =>
  web === undefined ? null : (finder.found(web) ?? ownNow());

/** Draws the page as it stands: its foot, and the map or the outline in its place. */
function draw(arrived = false): void {
  sayFoot();
  playing.say(open !== null || outlined());
  const { places, frame } = placing;
  if (now === undefined || web === undefined || places === undefined || frame === undefined) {
    return;
  }
  // A cell that has gone takes the cursor and what was open of it with it.
  if (open !== null && !places.has(open)) {
    open = null;
    addressing.says(open, network);
  }
  // A network waited on is fitted as the node first tells of it, the keys on the cell that
  // stands for it; one told again is held as it stood, the view and the keys where he left them.
  const told = fitted ? undefined : holding();
  if (told !== undefined) {
    [fitted, cursor, last] = [true, told.lead, undefined];
    hands.fit(told.own);
  }
  cursor = cursor !== null && places.has(cursor) ? cursor : open;
  if (outlined()) {
    outlining.draw({ now, web, query: finder.query, own: ownNow() });
    return;
  }
  seeing.follow(arrived);
  land();
}

/** Opens the cell `id`, the cursor on it, or shuts what is open for none; `his`, by his act. */
function openCell(id: string | null, his = true): void {
  if (id !== null) {
    cursor = id;
  }
  // What the foot said was of the view before his act, which takes it; the page's own doesn't.
  if (his) {
    say("");
  }
  if (open === id) {
    return;
  }
  open = id;
  last = undefined;
  playing.say(open !== null);
  addressing.says(open, network);
  // Stepping out comes back to the view he had, moved to hold the cell where it is out of it.
  hands.hold(cursor);
  seeing.show(true);
}

/**
 * Opens what the address names, once the node has told of it and the web is laid out: a
 * cell on the map, a row of the outline, or the map on one network.
 */
function land(): void {
  const laid = placing.places !== undefined;
  const held = now === undefined || web === undefined ? undefined : { marks: web.marks, now };
  const at = laid && held !== undefined ? addressing.lands(held) : undefined;
  if (at?.kind === "cell") {
    showOutline(false);
    openCell(at.id, false);
  } else if (at?.kind === "row") {
    showOutline(true);
    outlining.landOn(at.id);
  } else if (at?.kind === "network") {
    takeNetwork(at.name);
  }
}

/**
 * Opens the map on the network named `name` (network.ts): fitted to its cells, the rest
 * stepped back, the keys on the cell that stands for it where the map draws that one, else
 * on none. A name the node tells of no network by is waited on, over the whole web.
 */
function takeNetwork(name: string): void {
  showOutline(false);
  network = name;
  const held = holding();
  [cursor, last, open, note] = [held?.lead ?? null, undefined, null, ""];
  addressing.says(open, network);
  // A view fitted to no marks is the whole web, which a name waited on keeps.
  fitted = held !== undefined;
  hands.fit(held?.own ?? []);
  draw();
}

/**
 * Ends the wait on a network the node doesn't tell, at his first act, a key, a press or a
 * turn of the wheel: word of it that came later would aim again a view his hands have
 * since moved. A key the browser takes is no act on the map (page.ts).
 */
function acted(event: Event): void {
  const waits = network !== null && now !== undefined && web !== undefined;
  if (!browsers(event) && waits && holding() === undefined) {
    network = null;
    addressing.says(open, network);
    sayFoot();
  }
}

/** Lets go of the network held, and says so: every cell is drawn as it stands again. */
function dropNetwork(): void {
  [network, note] = [null, NETWORK_LET_GO];
  addressing.says(open, network);
  draw();
}

/** Lets go of the network held, or with none of the earlier moment shown: now again. */
const dropHeld = (): void => (network === null ? playing.go(null) : dropNetwork());

/** Shows the outline in the map's place, or the map again, and gives it the keys. */
function showOutline(shown: boolean): void {
  if (shown === outlined()) {
    return;
  }
  turnTo(parts, shown);
  seeing.sayNear();
  draw();
  (shown ? tree : map).focus({ preventScroll: true });
}

/**
 * Walks the cursor one step `key`'s way among the marks the keys reach, or says none lies
 * there: with a cell open those of its own in sight, and else every mark, the view following.
 */
function walk(key: string): void {
  const heading = wayOf(key);
  const resting = (pointer.on ?? cursor) === null;
  const from = pointer.taken(cursor, web);
  if (heading === undefined || from === null || web === undefined) {
    return;
  }
  // With no cell held the key takes the one the page rests on, and the next walks from it.
  const to = resting ? from : (open === null ? walkedOn : walked)(key, from, stage.walked, last);
  if (to === null) {
    note = stayed(heading, web.marks.get(from)?.cell?.short ?? "a cell that has ended", note);
  } else {
    [last, note] = [resting ? undefined : { key, from, to }, ""];
  }
  cursor = to ?? from;
  draw(to !== null);
}

/** Opens the cell a key acts on (held.ts), or shuts it when it is the one open. */
function press(): void {
  const on = pointer.taken(cursor, web);
  openCell(on === open ? null : on);
}

/**
 * Lets go of the cell the keys hold, and says so: nothing is ringed, named whole or lit.
 * With no cell held it lets go of the network held, a layer a press, and says it did, and
 * with no network held of the earlier moment shown.
 */
function letGo(): boolean {
  if (cursor === null && (network !== null || playing.past)) {
    dropHeld();
    return true;
  }
  [cursor, last, note] = [null, undefined, LET_GO];
  draw();
  return false;
}

/** Steps back out of the cell that is open. */
const stepOut = (): void => openCell(null);

/**
 * Goes a step `closer` about the mark a key acts on, where in sight, or one back out, each
 * to the next of the view's stops (scale.ts), or says why not, and gives the map the keys,
 * but where the scale `kept` them; the scale says `by` how much, where it is to another stop.
 */
function nearer(closer = true, kept = false, by = stepBy(hands.view.z, closer)): void {
  // A step lets go of what the foot last said; one the closest view, or an opened cell,
  // refuses is said instead.
  const refused = open !== null || hands.closest;
  say(hands.step(by, seeing.inSight()) || !refused ? "" : atClosest(note, open !== null));
  if (!kept) {
    map.focus({ preventScroll: true });
  }
}

/** Shows the whole web again, stepping out of the cell that is open: in one glide. */
function whole(): void {
  hands.whole();
  stepOut();
  map.focus({ preventScroll: true });
}

/** Opens the next cell that needs him after the one open, round and round. */
function nextNeeding(): void {
  // Who needs him is of now: from an earlier moment the page comes back to it first.
  playing.toNow();
  if (outlined()) {
    outlining.nextNeeding();
    return;
  }
  const ids = web === undefined ? [] : needing(web);
  const at = open === null ? -1 : ids.indexOf(open);
  const next = ids[(at + 1) % Math.max(1, ids.length)];
  if (next === undefined) {
    say("No cell needs you now.");
  } else {
    openCell(next);
  }
}

/** Follows the way out wearing `key` on what is open, when it has one. */
function way(key: string): void {
  if (outlined()) {
    outlining.walk.way(key);
  } else if (!hung.hidden) {
    hung.querySelector<HTMLElement>(`.ways [data-way="${key}"]`)?.click();
  }
}

const finder = new Finder(...parts.find, {
  changed: () => draw(),
  // Return goes to the first cell found, the busiest, which the keys then open.
  first: () => {
    const [first] = web === undefined ? [] : busiest(web, foundOf() ?? []);
    if (outlined()) {
      outlining.toFirst();
      return;
    }
    if (first !== undefined) {
      cursor = first;
    }
    draw(first !== undefined);
  },
  back,
});

// In the outline, stepping out with nothing open lets go a layer a press, as on the map: of
// a name being found, as on Code, then of the network held, then of the earlier moment shown.
const outlining = new Outlining(tree, [
  () => finder.query !== "" || network !== null || playing.past,
  () => (finder.query === "" ? dropHeld() : finder.letGo()),
]);

/** What the cell at `address` is called. */
const nameOf = (address: string): string => web?.marks.get(address)?.cell?.short ?? address;

const talking = new Talking(parts.talk, {
  nameOf,
  send: (address, words) => sayTo(address, words, say),
  say,
  back,
});

const work = new Work(parts.work, {
  open: () => (outlined() ? outlining.openCell : open),
  stands: (address) => web?.marks.get(address)?.cell !== undefined,
  nameOf,
  say,
  back,
});

// Which key does each of these, on the map and in the outline, is keymap.ts's.
hearKeys(keys, {
  outlined,
  walk,
  press,
  nearer,
  whole,
  // Being closer than the whole web, and then the network held, are the last layers minus
  // steps out of before it goes up.
  layers: [
    talking.layer,
    work.layer,
    [() => open !== null, stepOut],
    finder.layer,
    [() => hands.closer, () => nearer(false)],
    [() => network !== null, dropNetwork],
    [() => playing.past, () => playing.go(null)],
  ],
  play: (spans) => playing.step(spans),
  // Escape lets go: of a name being found, then, with nothing open, of the cell the keys
  // hold, and then of the network held.
  letGo: () => (finder.query === "" && open === null ? letGo() : finder.letGo()),
  names: () => {
    note = turnNames();
    draw();
  },
  // The outline's own keys, but minus, which shuts new work's line first.
  rows: outlining.keys(work.layer),
  nextNeeding,
  way,
  work: () => work.show(),
  turn: () => showOutline(!outlined()),
  find: () => finder.open(),
});

map.addEventListener("click", (event) => {
  const id = stage.markAt(event);
  // A press on a mark goes in to it, or back out of the one open; one on open ground shuts
  // what is open, and with nothing open lets go of the cell the keys hold, then of the
  // network. That last clears and leaves the view as it is, so its press is half of no
  // double press: a step closer as well is more than a press that clears asks.
  if (id === undefined && open === null) {
    if (letGo()) {
      hands.spent();
    }
  } else {
    openCell(id === undefined || id === open ? null : id);
  }
  map.focus({ preventScroll: true });
});

asof.addEventListener("click", (event) => {
  if (event.target instanceof Element && event.target.closest('[data-act="needs"]') !== null) {
    nextNeeding();
  }
});
parts.sproutWay.addEventListener("click", () => work.show());
outlineWay.addEventListener("click", () => showOutline(!outlined()));
nearWay.addEventListener("click", () => (open === null ? nearer : whole)());
farWay.addEventListener("click", () => nearer(false));

/** Takes the web as it stands now in the window as it is now, whatever moment is shown. */
function place(): void {
  const live = playing.live?.web;
  if (live !== undefined) {
    placing.take(live, frameOf());
  }
}

/**
 * Takes what is drawn, the reading now or as it stood at the moment the day is played to
 * (playing.ts), saying `note` at the foot. A cell that wasn't there then is held no more.
 */
function show(words = note): void {
  ({ now, web } = playing.drawn ?? { now: undefined, web: undefined });
  placing.lend(playing.whole?.web, playing.whole?.stood);
  if (playing.past) {
    // A cell open stays open as the day is played, saying how it stood then, until a moment
    // it wasn't there shuts it.
    if (open !== null && web?.marks.has(open) !== true) {
      openCell(null, false);
    }
    [cursor, last] = [
      cursor !== null && web?.marks.has(cursor) === true ? cursor : null,
      undefined,
    ];
  }
  note = words;
  sayFoot();
  place();
}

// A window resized keeps the picture; the faces arriving change how wide a name draws and
// where the head's words end; the look changing changes the lines' inks.
windowChanges({
  resized: place,
  faces: () => {
    stage.forgetWidths();
    place();
  },
  look: () => draw(),
  keys,
});
footStands(parts.foot);
hearActs({
  root,
  redraw: () => {
    if (allowed("talk")) {
      watches?.spoken();
    }
    draw();
  },
  say,
  here: () => location.href,
  go: (to) => location.replace(to),
  follow: followed,
  talk: (address) => talking.show(address),
  now: () => Date.now(),
});
globalThis.addEventListener("hashchange", land);
for (const act of ["keydown", "pointerdown", "wheel"]) {
  globalThis.addEventListener(act, acted, { capture: true, passive: true });
}

watches = watch({
  reading: (reading) => {
    playing.hear(reading);
    // An earlier moment is drawn of the reading held as he left now: nothing moves under it.
    if (!playing.past) {
      show();
    }
  },
  stands: sayFoot,
});
sayFoot();

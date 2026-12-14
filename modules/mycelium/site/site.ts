// Your mycelium, now: every cell at work for Joel, set where its talk puts
// it. The page watches the machine's node over the sites' server (feeds.ts),
// makes of each reading the web it draws (web.ts), lays that out once and
// keeps every mark's place after (placing.ts), and draws it (stage.ts). The
// keys walk the marks, Return goes in to one, and the same cells stand as an
// outline a key away (outlining.ts), walked as every outline is, by the
// kit's walk. Nothing under the reader moves unless they moved it: the
// cursor, what is open and every mark stay put through each reading.

import { Address } from "./address.ts";
import { bare, turnNames } from "./bare.ts";
import { type Watches, watch } from "./feeds.ts";
import { footOf } from "./foot.ts";
import { Finder } from "./finder.ts";
import { atClosest, Owed, stayed, walkedOn } from "./follow.ts";
import { writeFoot, writeNear } from "./footing.ts";
import { Gestures } from "./gestures.ts";
import { Glide } from "./glide.ts";
import { actedOn, LET_GO, Pointer } from "./held.ts";
import { hearKeys } from "./keymap.ts";
import type { Now } from "./model.ts";
import { holdingOf, NETWORK_LET_GO, networkWords, ownOf, untoldWords } from "./network.ts";
import { Outlining } from "./outlining.ts";
import { element, footStands, frameOf, mapParts, markAt, windowChanges } from "./page.ts";
import { Placing } from "./placing.ts";
import { asked, reachOf } from "./reach.ts";
import { busiest } from "./said.ts";
import { Scale, stepBy } from "./scale.ts";
import { Stage } from "./stage.ts";
import { type View, viewOf } from "./view.ts";
import { type Reached, type Step, walked, wayOf } from "./walk.ts";
import { needing, type Web, webOf } from "./web.ts";
import { Work } from "./work.ts";

const root = document.documentElement;
const map = element("#web", HTMLDivElement);
const tree = element("#outline", HTMLDivElement);
const asof = element("#asof", HTMLSpanElement);
const keys = element("#keys", HTMLDivElement);
const outlineWay = element("#outline-way", HTMLButtonElement);
const nearWay = element("#near-way", HTMLButtonElement);
const farWay = element("#far-way", HTMLButtonElement);

const hung = element("#opened", HTMLElement);

const stage = new Stage(mapParts(map, hung));

let now: Now | undefined;
let web: Web | undefined;
// The cell the keys hold, none until a key or a press takes one and none once Escape lets
// it go, and the pointer, whose mark is drawn as theirs while it is on one (held.ts).
let cursor: string | null = null;
const pointer = new Pointer(map, () => draw());
// The cell opened.
let open: string | null = null;
// What the page last had to say of an act, kept at the foot until the next.
let note = "";
let last: Step | undefined;
let watches: Watches | undefined;
// What is open is said in the address, and what the address names is opened (address.ts).
const addressing = new Address();
// The one network the map is opened on, by its name, where an address named one (network.ts).
let network: string | null = null;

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
// A reading or a resized window that lands in a glide moves no view; the follow it would
// have had is owed, where the keys' mark was in sight as the glide began (follow.ts), and
// taken up as the glide comes to rest.
const owed = new Owed();
const glide = new Glide((settled) => {
  drawWeb(settled);
  if (settled && owed.taken()) {
    hands.hold(cursor);
  }
});
// The view he has of the web with nothing open: the whole of it until his hands go closer.
const hands = new Gestures(map, () => (open === null ? placing : undefined), show);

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
    note,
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

/** The mark `id`, else the one a key acts on, as last drawn, where a person can see it there. */
const inSight = (id = actedOn(pointer.on, cursor, web)): Reached | undefined =>
  stage.walked.find((each) => each.id === id && each.unseen !== true);

/** Draws the map as it stands, `settled` once the view has come to rest. */
function drawWeb(settled: boolean): void {
  const { places, frame } = placing;
  if (web === undefined || places === undefined || frame === undefined) {
    return;
  }
  const scene = { web, places, frame, view: glide.view, open, found: foundOf(), settled };
  stage.draw({ ...scene, cursor: pointer.shown(cursor), bare: bare() });
  map.dataset["state"] = settled ? "settled" : "gliding";
  map.dataset["marks"] = String(stage.shown.size);
  sayNear();
  if (asked(location.search) && now !== undefined) {
    root.dataset["reach"] = JSON.stringify(
      reachOf(now, { web, placed: new Set(stage.shown.keys()) }),
    );
  }
}

/**
 * Says how near the map is seen: the foot's words for the view, and the scale of its steps
 * at the map's edge, which a cell that is open hides, the view being in on that cell until
 * it is stepped out of. The outline has no view, so there none of them shows.
 */
function sayNear(): void {
  const seen = { open: open !== null, closer: hands.closer, last: hands.closest };
  writeNear([nearWay, farWay], { ...seen, outline: outlined() });
  scale.say(seen.open || outlined() ? undefined : hands.view.z);
}

/** Draws the page as it stands: its foot, and the map or the outline in its place. */
function draw(arrived = false): void {
  // A network the node tells of no more, or never did, is let go and said to be none.
  const ended = untoldWords(now?.networks, network);
  if (ended !== undefined) {
    [network, note] = [null, ended];
    addressing.says(open, network);
  }
  sayFoot();
  const { places, frame } = placing;
  if (now === undefined || web === undefined || places === undefined || frame === undefined) {
    return;
  }
  // A cell that has gone takes the cursor and what was open of it with it.
  if (open !== null && !places.has(open)) {
    open = null;
    addressing.says(open, network);
  }
  cursor = cursor !== null && places.has(cursor) ? cursor : open;
  if (outlined()) {
    outlining.draw({ now, web, query: finder.query, own: ownNow() });
    return;
  }
  // The view follows the keys (follow.ts) where they have just `arrived` out of sight, and
  // where a reading or a resized window took their mark out of it: never where his hands
  // did, nor while it glides, when a reading would aim again a view a hand has since moved.
  const seen = arrived || !(glide.moving || inSight(cursor) === undefined);
  if (glide.moving && !arrived) {
    owed.lands();
  }
  const followed = seen && hands.hold(cursor);
  if (!(followed || glide.moving)) {
    show(false);
  }
  land();
}

/** The view of what is open now: in on the open cell, or the view he has of the web. */
function viewNow(): View {
  const { places, frame } = placing;
  const at = open === null ? undefined : places?.get(open);
  return at === undefined || frame === undefined ? hands.view : viewOf(frame, at);
}

/** Draws the map in the view it now has: glided there where `glided`, else at once. */
function show(glided: boolean): void {
  if (glided) {
    owed.begins(inSight(cursor) !== undefined);
    glide.to(viewNow());
  } else {
    // A view set at once, as his hands set it, owes the keys no follow.
    owed.taken();
    glide.set(viewNow());
    drawWeb(true);
  }
}

/** Opens the cell `id` on the map, the cursor on it, or shuts what is open for none. */
function openCell(id: string | null): void {
  if (id !== null) {
    cursor = id;
  }
  // What the foot last said was of the view before: it goes with the reason for it.
  say("");
  if (open === id) {
    return;
  }
  open = id;
  last = undefined;
  addressing.says(open, network);
  // Stepping out comes back to the view he had, moved to hold the cell where it is out of it.
  hands.hold(cursor);
  show(true);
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
    openCell(at.id);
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
 * on none. A name the node tells of no network by is said so, over the whole web.
 */
function takeNetwork(name: string): void {
  showOutline(false);
  network = name;
  const held = holding();
  [cursor, last, open, note] = [held?.lead ?? null, undefined, null, ""];
  addressing.says(open, network);
  // A view fitted to no marks is the whole web, which a name let go as it is drawn keeps.
  hands.fit(held?.own ?? []);
  draw();
}

/** Lets go of the network held, and says so: every cell is drawn as it stands again. */
function dropNetwork(): void {
  [network, note] = [null, NETWORK_LET_GO];
  addressing.says(open, network);
  draw();
}

/** Shows the outline in the map's place, or the map again, and gives it the keys. */
function showOutline(shown: boolean): void {
  if (shown === outlined()) {
    return;
  }
  if (shown) {
    root.dataset["view"] = "outline";
  } else {
    root.removeAttribute("data-view");
  }
  tree.hidden = !shown;
  map.hidden = shown;
  // An opened cell's outline hangs from the map, so it goes with it, and is drawn again with it.
  hung.hidden = true;
  outlineWay.firstChild?.replaceWith(shown ? "As a map " : "As an outline ");
  sayNear();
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
 * With no cell held it lets go of the network held, a layer a press.
 */
function letGo(): void {
  if (cursor === null && network !== null) {
    dropNetwork();
    return;
  }
  [cursor, last, note] = [null, undefined, LET_GO];
  draw();
}

/** Steps back out of the cell that is open. */
function stepOut(): void {
  openCell(null);
}

/**
 * Goes a step `closer` about the mark a key acts on, where in sight, or one back out, each
 * to the next of the view's stops (scale.ts), or says why not, and gives the map the keys,
 * but where the scale `kept` them; the scale says `by` how much, where it is to another stop.
 */
function nearer(closer = true, kept = false, by = stepBy(hands.view.z, closer)): void {
  // A step lets go of what the foot last said; one the closest view, or an opened cell,
  // refuses is said instead.
  const refused = open !== null || hands.closest;
  say(hands.step(by, inSight()) || !refused ? "" : atClosest(note, open !== null));
  if (!kept) {
    map.focus({ preventScroll: true });
  }
}

// The scale of the view's steps goes where a press or a key on it says, as plus and minus
// do, and a press on it leaves the keys with the map.
const scale = new Scale(
  element("#scale", HTMLElement),
  (by) => nearer(by > 1, true, by),
  () => map.focus({ preventScroll: true }),
);

/** Shows the whole web again, stepping out of the cell that is open: in one glide. */
function whole(): void {
  hands.whole();
  stepOut();
  map.focus({ preventScroll: true });
}

/** Opens the next cell that needs him after the one open, round and round. */
function nextNeeding(): void {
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
    hung.querySelector<HTMLAnchorElement>(`.ways a[data-way="${key}"]`)?.click();
  }
}

const finder = new Finder(
  element("#finding", HTMLParagraphElement),
  element("#find", HTMLInputElement),
  {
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
  },
);

// In the outline, stepping out with nothing open lets go of a name being found, as on Code,
// and then of the network held.
const outlining = new Outlining(tree, [
  () => finder.query !== "" || network !== null,
  () => (finder.query === "" ? dropNetwork() : finder.letGo()),
]);

const work = new Work(
  {
    line: element("#sprouting", HTMLFormElement),
    words: element("#sprout", HTMLInputElement),
    fromLine: element("#sprout-from-line", HTMLLabelElement),
    from: element("#sprout-from", HTMLInputElement),
    fromWords: element("#sprout-from-words", HTMLSpanElement),
  },
  {
    open: () => (outlined() ? outlining.openCell : open),
    stands: (address) => web?.marks.get(address)?.cell !== undefined,
    nameOf: (address) => web?.marks.get(address)?.cell?.short ?? address,
    say,
    back,
  },
);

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
    work.layer,
    [() => open !== null, stepOut],
    finder.layer,
    [() => hands.closer, () => nearer(false)],
    [() => network !== null, dropNetwork],
  ],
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
  const id = markAt(event.target);
  // A press on a mark goes in to it, or back out of the one open; one on open ground shuts
  // what is open, and with nothing open lets go of the cell the keys hold.
  if (id === undefined && open === null) {
    letGo();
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
element("#sprout-way", HTMLButtonElement).addEventListener("click", () => work.show());
outlineWay.addEventListener("click", () => showOutline(!outlined()));
nearWay.addEventListener("click", () => (open === null ? nearer : whole)());
farWay.addEventListener("click", () => nearer(false));

/** Takes the web as it stands in the window as it is now. */
function place(): void {
  if (web !== undefined) {
    placing.take(web, frameOf());
  }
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
footStands(element(".foot", HTMLParagraphElement));
globalThis.addEventListener("hashchange", land);

watches = watch({
  reading: (reading) => {
    now = reading;
    web = webOf(reading);
    if (web === undefined) {
      sayFoot();
    } else {
      place();
    }
  },
  stands: sayFoot,
});
sayFoot();

// What the home page heard of net's watches beside their records: what
// each couldn't read, said until a whole answer comes in a later turn, and
// whether the consoles away are drawn, as their own watch stands, and when
// an address lands.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { STRAY, type Standing } from "../../../local-sites/kit/feed.ts";
import { Away, Heard, Kept, Landing } from "../heard.ts";
import { houseOf } from "../model.ts";
import { AWAY, DECK, LIVING, RECORDS } from "./house.ts";

const GARBLED = "the feed sent a line that isn't JSON";
const KEYLESS = "1 of what the feed told had no key";

it("says what the watch couldn't read until a whole answer comes", async () => {
  const heard = new Heard();
  heard.problem(GARBLED);
  assert.equal(heard.said(), `Couldn't read what net said: ${GARBLED}.`);
  await Promise.resolve();
  heard.moved(true);
  assert.equal(heard.said(), "");
});

// A change tells only the records it names, so a record lost from an earlier line may still be
// missing after it.
it("keeps saying an unread answer over a change that isn't whole", async () => {
  const heard = new Heard();
  heard.problem(GARBLED);
  await Promise.resolve();
  heard.moved(false);
  assert.equal(heard.said(), `Couldn't read what net said: ${GARBLED}.`);
});

// The kit's feed says a record had no key, then hands over the rest of that answer in the same
// turn.
it("keeps what the watch couldn't read of the answer it hands over with it", async () => {
  const heard = new Heard();
  heard.problem(KEYLESS);
  heard.moved(true);
  assert.equal(heard.said(), `Couldn't read what net said: ${KEYLESS}.`);
  await Promise.resolve();
  heard.moved(true);
  assert.equal(heard.said(), "");
});

// An answer to another ask was never the watch's, so it hid none of its records.
it("keeps saying a line that may hide a record when a stray answer follows it", () => {
  const heard = new Heard();
  heard.problem(GARBLED);
  heard.problem(`${STRAY}: {"id":9}`);
  assert.equal(heard.said(), `Couldn't read what net said: ${GARBLED}.`);
});

const SINCE = 1_700_000_000;
const LIVE: Standing = { state: "live", since: SINCE };
const UNREACHED = "the sites' server can't be reached";

/** The consoles away as the house draws them while `away` stands as it does. */
function drawnAway(away: Away): readonly string[] {
  return houseOf(RECORDS, away.now(AWAY))
    .places.filter((place) => place.is.kind === "console")
    .map((place) => place.id);
}

// What a watch that broke or went stale last held may be a console switched on since, and the
// sites' server may say live a message before it tells the records again.
it("draws the consoles away only while their watch is live and told whole since it broke", () => {
  const away = new Away();
  assert.deepEqual(drawnAway(away), [], "drawn before the watch stood");
  assert.equal(away.stands({ state: "connecting", since: SINCE }), false);
  assert.equal(away.stands(LIVE), false, "live with nothing told changed what's drawn");
  assert.deepEqual(drawnAway(away), [], "drawn live before the watch told them");
  away.moved(false);
  assert.deepEqual(drawnAway(away), [], "drawn on a change, not a whole answer");
  away.moved(true);
  assert.deepEqual(drawnAway(away), [DECK]);
  for (const state of ["stale", "broken"] as const) {
    assert.equal(away.stands({ state, since: SINCE }), true, `${state} left what's drawn`);
    assert.deepEqual(drawnAway(away), [], `drawn while ${state}`);
    assert.equal(away.stands(LIVE), false, `live again after ${state} drew what it last held`);
    assert.deepEqual(drawnAway(away), [], `the last held drawn on live after ${state}`);
    away.moved(true);
    assert.deepEqual(drawnAway(away), [DECK], `not drawn when told whole after ${state}`);
  }
  assert.equal(away.stands({ state: "connecting", since: SINCE }), true);
  assert.deepEqual(drawnAway(away), [], "drawn while connecting");
});

// The sites' server tells a page joining a watch already followed its records, then live.
it("draws what the watch told whole before it said it was live, once it does", () => {
  const away = new Away();
  away.stands({ state: "connecting", since: SINCE });
  away.moved(true);
  assert.deepEqual(drawnAway(away), [], "drawn before the watch said it was live");
  assert.equal(away.stands(LIVE), true, "live after a whole answer didn't draw it");
  assert.deepEqual(drawnAway(away), [DECK]);
  away.stands({ state: "stale", since: SINCE, reason: UNREACHED });
  away.moved(true);
  assert.equal(away.stands(LIVE), true, "told whole again after a break, live didn't draw it");
});

// A console away open while its watch blinks stale comes back open, where it used to shut.
it("keeps a device open while the consoles away aren't drawn, and no longer", () => {
  const away = new Away();
  const ids = ["thermostat", "tv"];
  assert.equal(away.holds(DECK, ids), true, "shut before the watch drew");
  away.stands(LIVE);
  away.moved(true);
  assert.equal(away.holds(DECK, ids), false, "kept open once the watch drew without it");
  away.stands({ state: "stale", since: SINCE, reason: UNREACHED });
  assert.equal(away.holds(DECK, ids), true, "shut while the watch was stale");
  assert.equal(away.holds("tv", ids), false, "held a device that is drawn");
  assert.equal(away.holds(undefined, ids), false, "held with nothing open");
  away.moved(true);
  away.stands(LIVE);
  assert.equal(away.holds(DECK, [...ids, DECK]), false, "held one drawn again");
});

/** A walk's cursor alone, which the walk moves to `elsewhere` while the device kept isn't drawn. */
class Cursor {
  cursor: string | null = null;
  put = false;

  putOn(id: string): void {
    this.cursor = id;
    this.put = true;
  }

  /** Draws the walk again around `kept`, as the page does, with `held` saying whether it holds. */
  drawn(kept: Kept, held: boolean, elsewhere = "thermostat"): void {
    kept.keep(this, held);
    if (held) {
      this.cursor = elsewhere;
    }
    kept.settled(this);
  }
}

// The walk moves a cursor whose row isn't drawn to the first that is, and left there, Return
// opened that row once the console came back and shut the console.
it("puts the cursor back on a kept device drawn again, unless the reader moved it", () => {
  const kept = new Kept();
  const walk = new Cursor();
  walk.putOn(DECK);
  walk.drawn(kept, true);
  walk.drawn(kept, true);
  walk.drawn(kept, false);
  assert.equal(walk.cursor, DECK, "the cursor stayed where the walk moved it");
  walk.drawn(kept, true);
  walk.putOn("tv");
  walk.drawn(kept, false);
  assert.equal(walk.cursor, "tv", "the cursor the reader moved went back");
  const unput = new Cursor();
  unput.drawn(kept, true);
  unput.drawn(kept, false);
  assert.equal(unput.put, false, "a cursor no hand put was put");
});

/** Where `landing` lands in the house drawn while `away` stands as it does, by the place's id. */
function landsAt(landing: Landing, away: Away): string | undefined {
  return landing.lands(houseOf(RECORDS, away.now(AWAY)), away.drawn())?.id;
}

/** A landing on the address naming `fragment`. */
function landingOn(fragment: string): Landing {
  return new Landing(`#device=${fragment}`);
}

// An address naming a console away was spent on the devices' first draw, before its own watch
// told it, and one arriving while that watch was down was spent at once though it came back.
it("keeps an address naming nothing only while the consoles away aren't drawn", () => {
  const away = new Away();
  const deck = landingOn("steam-deck");
  assert.equal(landsAt(deck, away), undefined, "landed before the consoles away drew");
  assert.equal(landsAt(landingOn("living-room"), away), LIVING, "a device drawn waited");
  away.moved(true);
  assert.equal(landsAt(deck, away), undefined, "landed on an answer before live");
  away.stands(LIVE);
  assert.equal(landsAt(deck, away), DECK, "didn't open the console once drawn");
  assert.equal(landsAt(deck, away), undefined, "landed twice");
  away.stands({ state: "stale", since: SINCE, reason: UNREACHED });
  deck.asked("#device=steam-deck");
  assert.equal(landsAt(deck, away), undefined, "landed while the watch was stale");
  away.moved(true);
  away.stands(LIVE);
  assert.equal(landsAt(deck, away), DECK, "didn't open it once drawn again");
});

// A record's move walks the page too; only the reader's own act spends what waits.
it("spends an address the reader acted over before the consoles away drew", () => {
  const away = new Away();
  const deck = landingOn("steam-deck");
  landsAt(deck, away);
  deck.walked();
  away.stands(LIVE);
  away.moved(true);
  assert.equal(landsAt(deck, away), undefined, "opened a console under the reader");
});

it("spends an address naming nothing, or no place, once the consoles away are drawn", () => {
  const away = new Away();
  away.stands(LIVE);
  away.moved(true);
  for (const fragment of ["nowhere", "phone-1"]) {
    const landing = landingOn(fragment);
    assert.equal(landsAt(landing, away), undefined, `${fragment} opened something`);
    landing.asked("#device=steam-deck");
    assert.equal(landsAt(landing, away), DECK, `the address after ${fragment} didn't land`);
  }
});

it("says the consoles away aren't shown while their watch can't be read, and why", () => {
  const away = new Away();
  assert.equal(away.said(), "", "said something before the watch stood");
  away.stands({ state: "connecting", since: SINCE });
  assert.equal(away.said(), "", "said something while it connects");
  away.stands(LIVE);
  assert.equal(away.said(), "", "said something while live, about to tell");
  away.stands({ state: "stale", since: SINCE, reason: UNREACHED });
  assert.equal(away.said(), `Consoles away aren't shown: ${UNREACHED}.`);
  away.stands({ state: "broken", since: SINCE, reason: "net refused the kind away." });
  assert.equal(away.said(), "Consoles away aren't shown: net refused the kind away.");
  away.stands({ state: "broken", since: SINCE });
  assert.equal(away.said(), "Consoles away aren't shown.");
});

it("says what the consoles away's watch couldn't read, naming it", async () => {
  const away = new Away();
  away.stands(LIVE);
  away.heard.problem(GARBLED);
  assert.equal(away.said(), `Couldn't read what net said of the consoles away: ${GARBLED}.`);
  await Promise.resolve();
  away.moved(true);
  assert.equal(away.said(), "");
  away.heard.problem(KEYLESS);
  away.stands({ state: "stale", since: SINCE, reason: UNREACHED });
  assert.equal(
    away.said(),
    `Consoles away aren't shown: ${UNREACHED}. ` +
      `Couldn't read what net said of the consoles away: ${KEYLESS}.`,
  );
});

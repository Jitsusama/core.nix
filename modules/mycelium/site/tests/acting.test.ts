// The map's acts as the page asks them: where a page told the acting name
// goes, once; which press of an act asked twice is the one that asks; and
// what is said of an act done or refused.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { ARMED_MS, Armed, armedWords, movedTo, type Press, saidOf } from "../acting.ts";

const LIVE = "http://live.localhost:8484";
const PLAIN = "http://sites.localhost:8484/mycelium/#cell=SKIFF7";

/** A press of `act` for SKIFF7, asked twice where `twice`. */
const press = (act: Press["act"], twice: boolean, address = "SKIFF7"): Press => ({
  act,
  address,
  key: "x",
  words: "Stop",
  twice,
});

it("a page told the acting name goes there, to the same cell, marked as moved", () => {
  assert.equal(movedTo(PLAIN, LIVE), "http://live.localhost:8484/mycelium/?moved=#cell=SKIFF7");
  assert.equal(
    movedTo("http://localhost:8484/mycelium/?a=1#network=harbour", LIVE),
    "http://live.localhost:8484/mycelium/?a=1&moved=#network=harbour",
  );
});

it("a page that moved once follows no second word to move", () => {
  const moved = movedTo(PLAIN, LIVE);
  assert.ok(moved);
  assert.equal(movedTo(moved, "http://other.localhost:8484"), null);
});

it("a page stays where it was told nowhere, is there already, or was told no web origin", () => {
  assert.equal(movedTo(PLAIN, null), null);
  assert.equal(movedTo(`${LIVE}/mycelium/`, LIVE), null);
  assert.equal(movedTo(PLAIN, "live.localhost"), null);
  assert.equal(movedTo(PLAIN, "javascript:alert(1)"), null);
});

it("an act asked once is asked at its first press", () => {
  assert.equal(new Armed().asks(press("pause", false), 0), true);
});

it("an act asked twice is asked at its second press, and the first says so", () => {
  const armed = new Armed();
  assert.equal(armed.asks(press("stop", true), 1000), false);
  assert.equal(armedWords(press("stop", true)), "Press x again to stop it.");
  assert.equal(armed.asks(press("stop", true), 1000 + ARMED_MS), true);
  assert.equal(
    armed.asks(press("stop", true), 1001 + ARMED_MS),
    false,
    "a third press asked again",
  );
});

it("a second press too late, of another act or for another cell is a first", () => {
  const armed = new Armed();
  armed.asks(press("stop", true), 0);
  assert.equal(armed.asks(press("stop", true), ARMED_MS + 1), false, "a late press asked");
  armed.asks(press("stop", true), 0);
  assert.equal(armed.asks(press("close", true), 1), false, "another act's press asked");
  assert.equal(armed.asks(press("close", true, "TERN02"), 2), false, "another cell's press asked");
  armed.asks(press("stop", true), 10);
  armed.asks(press("pause", false), 11);
  assert.equal(armed.asks(press("stop", true), 12), false, "a press between two didn't let go");
});

it("says an act done, with the machine it was put on where the node said", () => {
  assert.equal(saidOf("pause", { acted: true, machine: "kestrel" }), "Paused on kestrel.");
  assert.equal(saidOf("close", { acted: true, machine: null }), "Closed.");
});

it("says what refused an act in the refuser's own words, whole", () => {
  const why = "SKIFF7 is parked, so it can't be paused; wake it first";
  assert.equal(saidOf("pause", { acted: false, why }), why);
});

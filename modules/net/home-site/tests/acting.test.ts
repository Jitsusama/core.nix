// What a press on a value comes to: an ask of net only where the page may
// act and the row keeps one, an unlock only at its second press and only
// then marked sure, a line copied everywhere else; the ask read back from
// the row; and what the foot says of each.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { House as Act } from "../../../local-sites/kit/act.ts";
import { ARMED_MS, Acting, armedWords, askingWords, askOf, doneWords, sureOf } from "../acting.ts";

const FRONT = "mac:02:00:00:00:00:0a";
const UNLOCK: Act = { do: "set", device: FRONT, control: "bolt", to: "unlocked" };
const HEAT: Act = { do: "set", device: "mac:02:00:00:00:00:0d", control: "mode", to: "heat" };

/** A page the server lets act on the house. */
function acting(): Acting {
  const page = new Acting();
  page.heard(new Set(["home"]));
  return page;
}

it("copies a line wherever the page may not act, or the row keeps no ask", () => {
  const page = new Acting();
  assert.equal(page.may, false);
  assert.equal(page.pressed({ id: "a", ask: HEAT, twice: false }, 0), "copy");
  page.heard(new Set(["pause"]));
  assert.equal(page.pressed({ id: "a", ask: HEAT, twice: false }, 0), "copy");
  assert.equal(acting().pressed({ id: "a", ask: undefined, twice: false }, 0), "copy");
});

it("asks net at once for an act asked once", () => {
  assert.equal(acting().pressed({ id: "a", ask: HEAT, twice: false }, 0), "ask");
});

it("asks an unlock only at a second press of the same value inside its wait", () => {
  const page = acting();
  const unlock = { id: `${FRONT} bolt unlocked`, ask: UNLOCK, twice: true };
  assert.equal(page.pressed(unlock, 1000), "armed");
  assert.equal(page.pressed(unlock, 1000 + ARMED_MS), "ask");
  assert.equal(page.pressed(unlock, 1001 + ARMED_MS), "armed", "a third press asked again");
});

it("takes a late second press, or one between, as a first", () => {
  const page = acting();
  const unlock = { id: `${FRONT} bolt unlocked`, ask: UNLOCK, twice: true };
  page.pressed(unlock, 0);
  assert.equal(page.pressed(unlock, ARMED_MS + 1), "armed", "a late press asked");
  page.pressed(unlock, 10_000);
  page.pressed({ id: "a", ask: HEAT, twice: false }, 10_001);
  assert.equal(page.pressed(unlock, 10_002), "armed", "a press between two didn't let go");
});

it("marks only a set sure, as an unlock is sent at its second press", () => {
  assert.deepEqual(sureOf(UNLOCK), { ...UNLOCK, sure: true });
  const press: Act = { do: "press", device: FRONT, key: "play" };
  assert.deepEqual(sureOf(press), press);
});

it("reads back an ask its row was drawn with, and none that is out of shape", () => {
  assert.deepEqual(askOf(JSON.stringify(UNLOCK)), UNLOCK);
  const open = { do: "open", device: FRONT, app: "111299001912" };
  assert.deepEqual(askOf(JSON.stringify(open)), open);
  for (const bad of [
    undefined,
    "{",
    "[]",
    JSON.stringify({ do: "set", device: FRONT, control: "bolt" }),
    JSON.stringify({ do: "press", device: 7, key: "play" }),
    JSON.stringify({ do: "open", device: FRONT }),
    JSON.stringify({ do: "wake", device: FRONT }),
  ]) {
    assert.equal(askOf(bad), undefined, `${bad} was read`);
  }
});

it("says what it asks, what a first unlock waits for, and what became of each", () => {
  assert.equal(askingWords(HEAT, "Hall", "Heat"), "Asking net to set Hall's mode to Heat.");
  assert.equal(
    armedWords(UNLOCK, "Front Door", "Unlocked"),
    "Press it again to unlock Front Door; that opens the door.",
  );
  assert.equal(
    doneWords({ acted: true, machine: null }, UNLOCK, "Front Door", "Unlocked"),
    "Unlock Front Door: done.",
  );
  const press: Act = { do: "press", device: FRONT, key: "volume-up" };
  assert.equal(
    doneWords({ acted: true, machine: null }, press, "Living Room", "Louder"),
    "Press Louder on Living Room: done.",
  );
  const why = "no device of the house goes by mac:02:00:00:00:00:0d";
  assert.equal(doneWords({ acted: false, why }, HEAT, "Hall", "Heat"), why);
  assert.equal(
    doneWords(
      { acted: false, why: "a minute passed", reprove: true },
      UNLOCK,
      "Front Door",
      "Unlocked",
    ),
    "To unlock Front Door, this browser is proven again first: once the tab that opens says so, " +
      "press Unlocked twice more.",
  );
});

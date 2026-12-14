// What holds a cell on the map: the cell a key acts on, which is the mark
// the pointer is on, else the one the keys hold, else the one the page
// rests on; and the words the foot says as the keys let go. What the
// pointer and the keys then do on the page is the live test's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { restOf, webOf } from "../web.ts";
import { realm } from "./realm.ts";

// Letting go is new to the page: where it can't, each case here says so.
const held = await import("../held.ts").catch(() => undefined);

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

it("has a key act on the mark pointed at, else on the cell the keys hold", () => {
  assert.ok(held, "the page lets go of no cell: nothing says what a key acts on with none held");
  assert.equal(held.actedOn("POINTED", "HELD", web), "POINTED", "a key keeps what is pointed at");
  assert.equal(held.actedOn(null, "HELD", web), "HELD");
});

it("has a key with nothing held act on the cell the page rests on, and on none before a web", () => {
  assert.ok(held, "the page lets go of no cell: nothing says what a key acts on with none held");
  assert.equal(held.actedOn(null, null, web), restOf(web), "the first cell that needs him");
  assert.equal(restOf(web), drawn.asks[0]);
  assert.equal(held.actedOn(null, null, undefined), null);
});

it("says plainly that the keys let go, in words a screen reader hears whole", () => {
  assert.ok(held, "the page lets go of no cell, so it has nothing to say of it");
  assert.equal(held.LET_GO, "No cell held.");
});

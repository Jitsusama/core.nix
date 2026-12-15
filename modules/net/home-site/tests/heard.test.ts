// What the home page heard of net's device watch beside its records: what
// it couldn't read, said until a whole answer comes in a later turn.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { STRAY } from "../../../local-sites/kit/feed.ts";
import { Heard } from "../heard.ts";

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

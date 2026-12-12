// What the network page heard of net's watches beside their records: what
// each couldn't read, said until a whole answer comes.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { STRAY } from "../../../local-sites/kit/feed.ts";
import { Held } from "../../../local-sites/kit/records.ts";
import { Hearing, heeding } from "../hearing.ts";

it("says what a watch couldn't read until a whole answer comes", async () => {
  const hearing = new Hearing();
  hearing.problem("concern", "the feed sent a line that isn't JSON");
  assert.deepEqual(hearing.problems(), ["concern: the feed sent a line that isn't JSON"]);
  await Promise.resolve();
  hearing.moved("concern", true);
  assert.deepEqual(hearing.problems(), []);
});

// A change tells only the records it names, so a record lost from an
// earlier line may still be missing after it.
it("keeps saying a watch's unread answer over a change that isn't whole", async () => {
  const hearing = new Hearing();
  hearing.problem("concern", "the feed sent a line that isn't JSON");
  await Promise.resolve();
  hearing.moved("concern", false);
  assert.deepEqual(hearing.problems(), ["concern: the feed sent a line that isn't JSON"]);
});

// The kit's feed says a record had no key, then hands over the rest of that
// answer in the same turn.
it("keeps what a watch couldn't read of the answer it hands over with it", async () => {
  const hearing = new Hearing();
  hearing.problem("concern", "1 of what the feed told had no key");
  hearing.moved("concern", true);
  assert.deepEqual(hearing.problems(), ["concern: 1 of what the feed told had no key"]);
  await Promise.resolve();
  hearing.moved("concern", true);
  assert.deepEqual(hearing.problems(), []);
});

it("says what each watch couldn't read, one watch's whole answer clearing only its own", async () => {
  const hearing = new Hearing();
  hearing.problem("device", "the feed sent a line that isn't JSON");
  hearing.problem("link", "1 of what the feed told had no key");
  await Promise.resolve();
  hearing.moved("device", true);
  assert.deepEqual(hearing.problems(), ["link: 1 of what the feed told had no key"]);
});

// An answer to another ask was never the watch's, so it hid none of its records.
it("keeps saying a line that may hide a record when a stray answer follows it", () => {
  const hearing = new Hearing();
  hearing.problem("concern", `${STRAY}: {"id":9}`);
  assert.deepEqual(hearing.problems(), [`concern: ${STRAY}: {"id":9}`]);
  hearing.problem("concern", "the feed sent a line that isn't JSON");
  hearing.problem("concern", `${STRAY}: {"id":9}`);
  assert.deepEqual(
    hearing.problems(),
    ["concern: the feed sent a line that isn't JSON"],
    "the stray answer took the place of the line that may hide a record",
  );
});

const HELD = new Held();
const SINCE = 1_700_000_000_000;

// The page draws and says from what the hearing holds, so each watch's
// heeding tells the hearing first.
it("tells the hearing what a watch heard before the page draws or says it", async () => {
  const hearing = new Hearing();
  const asked: { said: string; told: number; problems: string[] }[] = [];
  let told = 0;
  const as = (said: string) => () => asked.push({ said, told, problems: hearing.problems() });
  const heed = heeding(hearing, "concern", {
    told: () => {
      told += 1;
    },
    stood: () => undefined,
    drawSoon: as("draw"),
    sayStands: as("stands"),
  });
  const unread = "concern: the feed sent a line that isn't JSON";
  heed.stands({ state: "connecting", since: SINCE });
  heed.problem("the feed sent a line that isn't JSON");
  await Promise.resolve();
  heed.stands({ state: "live", since: SINCE });
  heed.moved(HELD, { changed: [], gone: [], whole: true });
  assert.deepEqual(asked, [
    { said: "stands", told: 0, problems: [] },
    { said: "draw", told: 0, problems: [unread] },
    { said: "stands", told: 0, problems: [unread] },
    { said: "draw", told: 1, problems: [] },
  ]);
});

// How the page says it stands: the worst of net's feeds, the line at its
// foot, and the sentence in the outline's place while it draws nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { emptyOf, footOf, NAMELESS, Standings, UNANSWERED, UNREACHED } from "../standing.ts";
import { changed, networkFrom, records } from "./house.ts";

// A moment whose hour and minute read the same in any zone a test runs in.
const SINCE = new Date(2026, 11, 12, 1, 13).getTime();

it("says the worst of the feeds, whichever said it last", () => {
  const standings = new Standings();
  assert.equal(standings.worst(), undefined, "a feed stood before any said so");
  standings.set("device", { state: "live", since: 1 });
  standings.set("link", { state: "stale", since: 2 });
  standings.set("source", { state: "connecting", since: 3 });
  assert.equal(standings.worst()?.state, "stale");
  standings.set("link", { state: "live", since: 4 });
  assert.equal(standings.worst()?.state, "connecting");
  standings.set("internet", { state: "broken", since: 5 });
  assert.equal(standings.worst()?.state, "broken");
});

it("the foot says the page is live, since when, and where the house was read from", () => {
  assert.equal(
    footOf({ state: "live", since: SINCE }, networkFrom(), []),
    "Live since 01:13. Read from eero and the modem. Couldn't read device device:mac:00:00:5e:00:53:99.",
  );
});

it("the foot names a source that gave nothing, and one net isn't signed in to", () => {
  const quiet = changed("source:modem", (record) => ({ ...record, state: "unreachable" }));
  const readable = quiet.filter(
    (record) => record["name"] !== undefined || record.kind !== "device",
  );
  const network = networkFrom([
    ...readable,
    { key: "source:switch", kind: "source", name: "switch", state: "signed-out" },
  ]);
  assert.equal(
    footOf({ state: "live", since: SINCE }, network, []),
    "Live since 01:13. Read from eero. No answer from the modem. Not signed in to the switch.",
  );
});

it("the foot says what the page is still reaching for, and what a watch couldn't read", () => {
  assert.equal(footOf(undefined, undefined, []), "Reaching its daemon.");
  assert.equal(
    footOf({ state: "connecting", since: SINCE }, undefined, [
      "link: the feed sent a line that isn't JSON",
    ]),
    "Reaching its daemon. Couldn't read link: the feed sent a line that isn't JSON.",
  );
});

it("a feed that has stopped says only that, since its sources are as they last stood", () => {
  const readable = records.filter(
    (record) => record["name"] !== undefined || record.kind !== "device",
  );
  assert.equal(
    footOf(
      { state: "broken", since: SINCE, reason: "net's socket is gone" },
      networkFrom(readable),
      [],
    ),
    "Not live since 01:13: net's socket is gone. This is how it stood then.",
  );
});

it("while the outline draws no row, a sentence in its place says why", () => {
  const empty = networkFrom(records.filter((record) => record.kind !== "device"));
  assert.equal(emptyOf("broken", undefined), UNANSWERED);
  assert.equal(emptyOf("broken", empty), UNANSWERED);
  assert.equal(emptyOf("stale", undefined), UNREACHED);
  assert.equal(emptyOf("live", empty), NAMELESS);
  assert.equal(emptyOf("live", undefined), "", "records still coming read as a nameless house");
  assert.equal(emptyOf("connecting", undefined), "");
  assert.equal(emptyOf(undefined, undefined), "");
});

it("a house that holds a device is drawn however its feeds stand", () => {
  const network = networkFrom();
  assert.deepEqual(
    (["live", "broken", "stale", "connecting"] as const).map((state) => emptyOf(state, network)),
    ["", "", "", ""],
  );
});

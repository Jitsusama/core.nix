// How the page says it stands: the worst of net's feeds, the line at its
// foot, and the sentence in the outline's place while it draws nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { houseOf } from "../storeys.ts";
import {
  emptyOf,
  footOf,
  NAMELESS,
  saidInside,
  Standings,
  staleOf,
  UNANSWERED,
  UNREACHED,
  unansweredOf,
} from "../standing.ts";
import { NOW, networkFrom, records, silent } from "./house.ts";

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
    "Live since 01:13. Read from eero, the modem and the switch.",
  );
  const nameless = { key: "device:mac:00:00:5e:00:53:99", kind: "device", id: "mac:99" };
  assert.equal(
    footOf({ state: "live", since: SINCE }, networkFrom([...records, nameless]), []),
    "Live since 01:13. Read from eero, the modem and the switch. Couldn't read device device:mac:00:00:5e:00:53:99.",
  );
});

it("the foot names a source that gave nothing and one not signed in to, with net's reason", () => {
  const network = networkFrom(
    silent(
      "switch",
      "its password isn't set",
      silent("modem", "its system page didn't answer"),
      "signed-out",
    ),
  );
  assert.equal(
    footOf({ state: "live", since: SINCE }, network, []),
    "Live since 01:13. Read from eero. No answer from the modem: its system page didn't answer. Not signed in to the switch: its password isn't set.",
  );
});

it("the foot only names a silent source whose reason the outline says, so it's said once", () => {
  const network = networkFrom(
    silent(
      "eero",
      "eero's record stopped being written at its last read; see systemctl --user status eero-daemon",
      silent("modem", "its system page didn't answer."),
    ),
  );
  assert.equal(
    footOf({ state: "live", since: SINCE }, network, [], new Set(["eero", "modem"])),
    "Live since 01:13. Read from the switch. No answer from eero and the modem.",
  );
  // A reason net ended with its own stop isn't given a second.
  assert.equal(
    footOf({ state: "live", since: SINCE }, network, [], new Set(["eero"])),
    "Live since 01:13. Read from the switch. No answer from eero. No answer from the modem: its system page didn't answer.",
  );
  // And one net gave no reason for is named alone.
  assert.equal(
    footOf({ state: "live", since: SINCE }, networkFrom(silent("switch", null)), []),
    "Live since 01:13. Read from eero and the modem. No answer from the switch.",
  );
});

it("a source named like something every object has is called by its own name", () => {
  const odd = {
    key: "source:constructor",
    kind: "source",
    name: "constructor",
    state: "answering",
  };
  assert.equal(
    footOf({ state: "live", since: SINCE }, networkFrom([...records, odd]), []),
    "Live since 01:13. Read from constructor, eero, the modem and the switch.",
  );
});

it("while eero isn't answering the house is as it last read it, said with when and why", () => {
  const why =
    "eero's record stopped being written at its last read; see systemctl --user status eero-daemon";
  const stale = networkFrom(silent("eero", why));
  assert.deepEqual(staleOf(stale), {
    lead: "The house is as eero last read it",
    at: NOW - 900,
    why: `: ${why}.`,
  });
  assert.deepEqual(staleOf(networkFrom(silent("eero", null))), {
    lead: "The house is as eero last read it",
    at: NOW - 900,
    why: ".",
  });
  assert.equal(staleOf(networkFrom()), undefined, "an answering eero's house was said to be stale");
  assert.equal(staleOf(networkFrom(silent("modem", "its system page didn't answer"))), undefined);
});

it("while the modem's pages don't answer, the line in says for how long and why", () => {
  const network = networkFrom(silent("modem", "its system page didn't answer"));
  assert.deepEqual(unansweredOf(network, "modem"), {
    since: NOW - 900,
    why: ": its system page didn't answer",
  });
  assert.equal(unansweredOf(networkFrom(), "modem"), undefined);
});

it("the outline says a silent source's reason where it draws what that source feeds", () => {
  const both = silent("eero", "timed out", silent("modem", "timed out")).filter(
    (record) => record.key !== "device:modem",
  );
  const drawn = networkFrom(both);
  assert.deepEqual(
    [...saidInside(drawn, houseOf(drawn))].sort((one, other) => one.localeCompare(other)),
    ["eero", "modem"],
  );
  // With no storey drawn eero's reason is the empty place's to say, and with no line in drawn
  // the modem's is the foot's.
  const bare = networkFrom(
    both.filter((record) => record.kind !== "device" && record.kind !== "internet"),
  );
  assert.deepEqual([...saidInside(bare, houseOf(bare))], []);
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
  assert.equal(
    footOf({ state: "broken", since: SINCE, reason: "net's socket is gone" }, networkFrom(), []),
    "Not live since 01:13: net's socket is gone. This is how it stood then.",
  );
});

it("while the outline draws no row, a sentence in its place says why", () => {
  const empty = networkFrom(records.filter((record) => record.kind !== "device"));
  assert.equal(emptyOf("broken", undefined), UNANSWERED);
  assert.equal(emptyOf("broken", empty), UNANSWERED);
  assert.equal(emptyOf("stale", undefined), UNREACHED);
  assert.equal(emptyOf("live", empty), NAMELESS);
  // A house eero names no device of because eero isn't answering says that, and why.
  const unheard = networkFrom(
    silent("eero", "eero's record isn't there yet").filter((record) => record.kind !== "device"),
  );
  assert.equal(
    emptyOf("live", unheard),
    "eero isn't answering, so no device is drawn: eero's record isn't there yet.",
  );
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

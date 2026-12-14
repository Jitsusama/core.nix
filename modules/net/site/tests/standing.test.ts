// How the page says it stands: the worst of net's feeds, the line at its
// foot, and the sentence in the outline's place while it draws nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { placed } from "../draw.ts";
import { KINDS } from "../model.ts";
import { houseOf } from "../storeys.ts";
import {
  emptyOf,
  finding,
  footOf,
  NAMELESS,
  saidInside,
  Standings,
  staleOf,
  UNANSWERED,
  UNREACHED,
  unansweredOf,
  unhousedOf,
} from "../standing.ts";
import { drawn } from "./drawn.ts";
import { beforeEero, beforeEeroAway, NOW, networkFrom, reading, records, silent } from "./house.ts";

// A moment whose hour and minute read the same in any zone a test runs in.
const SINCE = new Date(2026, 11, 12, 1, 13).getTime();

it("says the worst of the feeds, whichever said it last", () => {
  const standings = new Standings(KINDS);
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

it("the consoles away standing anyhow leave the page live and the house drawn", () => {
  // A daemon from before net served them, a switch's minutes or a restart that failed: the
  // away feed is broken or connecting while the five the page waits for are live.
  const standings = new Standings(KINDS);
  for (const [at, kind] of KINDS.entries()) {
    standings.set(kind, { state: "live", since: SINCE + at });
  }
  const without = reading(records.filter((record) => record.kind !== "away"));
  for (const state of ["broken", "connecting"] as const) {
    standings.set("away", { state, since: SINCE + 10 });
    const stands = standings.worst();
    assert.equal(stands?.state, "live", `the away feed ${state} said the page isn't live`);
    assert.ok(
      footOf(stands, without.network, []).startsWith("Live since 01:13."),
      `the away feed ${state} took the foot's live`,
    );
    const place = placed(stands?.state, without, { path: [], query: "" });
    assert.ok(place.includes('class="node floor'), `the away feed ${state} drew no house`);
    assert.ok(!place.includes('class="away"'), `the away feed ${state} drew a line of none`);
  }
});

it("the consoles away are drawn only while their feed stands live, the foot live anyhow", () => {
  // A console the broken feed last held may since be on: its line goes rather than stand.
  const standings = new Standings(KINDS);
  for (const kind of KINDS) {
    standings.set(kind, { state: "live", since: SINCE });
  }
  const held = reading();
  const lined = (state: "broken" | "stale" | "connecting" | "live") => {
    standings.set("away", { state, since: SINCE + 10 });
    const network = standings.awayAsNow(held.network);
    const place = placed(standings.worst()?.state, { ...held, network }, { path: [], query: "" });
    assert.equal(standings.worst()?.state, "live", `the away feed ${state} took the page's live`);
    return place.includes('class="away"');
  };
  assert.ok(lined("live"), "the consoles away weren't drawn while their feed stood live");
  for (const state of ["broken", "stale", "connecting"] as const) {
    assert.ok(!lined(state), `the consoles away were drawn as now while their feed was ${state}`);
  }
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
  const whole = networkFrom(both);
  const inside = (network: typeof whole, seeking = false): string[] =>
    [...saidInside(network, houseOf(network), seeking)].sort((one, other) =>
      one.localeCompare(other),
    );
  assert.deepEqual(inside(whole), ["eero", "modem"]);
  // With no storey told, eero's reason stands in the house's place, over the line in.
  assert.deepEqual(inside(networkFrom(beforeEero())), ["eero", "modem"]);
  // With no device told at all the sentence in the outline's place says eero's, and no line
  // in is drawn to say the modem's, which is the foot's.
  assert.deepEqual(inside(networkFrom(beforeEeroAway())), ["eero"]);
  // Were the internet told with no device, the sentence would still stand alone.
  const internet = records.filter((record) => record.kind === "internet");
  assert.deepEqual(inside(networkFrom([...beforeEeroAway(), ...internet])), ["eero"]);
  // While a name is being found the outline is what matches alone, and says no source's
  // reason, so the foot says each.
  assert.deepEqual(inside(whole, true), []);
});

/** How many times `words` stand in `whole`. */
const times = (whole: string, words: string): number => whole.split(words).length - 1;

it("in the round before eero has written, the house's place says why, and the foot only names it", () => {
  // The first round after a login can beat eero's daemon to its record: net tells the modem
  // and the switch alone, and why eero's record wasn't read.
  const why = "eero hasn't written what it read; see systemctl --user status eero-daemon";
  const said = `eero isn't answering, so no device is drawn: ${why}.`;
  const network = networkFrom(beforeEero());
  const house = houseOf(network);
  assert.deepEqual(
    network.devices.map((device) => device.roles),
    [["modem"], ["switch"]],
    "net tells the modem and the switch alone in that round",
  );
  assert.equal(house.storeys.length, 0, "a storey was made of a house no Wi-Fi point is told in");
  assert.equal(emptyOf("live", network), "", "the line in went undrawn for a sentence");
  assert.equal(unhousedOf(network, house), said);
  const foot = footOf({ state: "live", since: SINCE }, network, [], saidInside(network, house));
  assert.equal(foot, "Live since 01:13. Read from the modem and the switch. No answer from eero.");
  assert.equal(times(drawn({}, beforeEero()) + foot, why), 1, "the reason wasn't said once");
  // Away from home that round tells no device at all: the sentence stands alone, with eero's
  // reason, and the foot says the others'.
  const away = networkFrom(beforeEeroAway());
  assert.equal(emptyOf("live", away), said);
  assert.equal(
    footOf({ state: "live", since: SINCE }, away, [], saidInside(away, houseOf(away))),
    "Live since 01:13. No answer from eero. No answer from the modem: its system page didn't answer. No answer from the switch: its reader's report isn't there.",
  );
  // A house eero told is never said to be undrawn, answering or not.
  const stale = networkFrom(silent("eero", why));
  assert.equal(unhousedOf(stale, houseOf(stale)), "");
  assert.equal(unhousedOf(networkFrom(), houseOf(networkFrom())), "");
});

it("the round before eero is the house's own records, and none the house doesn't hold", () => {
  // net.json says what that round tells otherwise, and the live test tells its stand-in
  // every record of it. Here the round is made from the house's own records, so one told
  // under a key the house holds none of would be left out, the two tiers then reading
  // different houses for one minute: it is refused instead.
  const concern = { key: "concern:slow:switch:port 3", kind: "concern", concern: "slow" };
  assert.throws(() => beforeEero({ gone: [], told: [concern] }), {
    message:
      "the house holds no concern:slow:switch:port 3 for the round before eero to tell otherwise",
  });
  const eero = { key: "source:eero", kind: "source", name: "eero", state: "signed-out" };
  const round = beforeEero({ gone: ["device:modem"], told: [eero] });
  assert.equal(round.length, records.length - 1, "a record gone that round was told");
  assert.deepEqual(
    round.find((record) => record.key === "source:eero"),
    eero,
  );
});

it("while a name is being found, the foot says a silent source's reason itself", () => {
  const why = "eero's cloud didn't answer in time";
  const network = networkFrom(silent("eero", why));
  const house = houseOf(network);
  const found = drawn({ query: "print" }, silent("eero", why));
  assert.equal(times(found, why), 0, "the found rows said eero's reason");
  assert.equal(
    footOf({ state: "live", since: SINCE }, network, [], saidInside(network, house, true)),
    `Live since 01:13. Read from the modem and the switch. No answer from eero: ${why}.`,
  );
  // Let go, the house says it again, under its storeys, and the foot only names eero.
  assert.equal(times(drawn({}, silent("eero", why)), why), 1);
  assert.equal(
    footOf({ state: "live", since: SINCE }, network, [], saidInside(network, house)),
    "Live since 01:13. Read from the modem and the switch. No answer from eero.",
  );
});

it("a name found over a network with no device leaves eero's reason said once, in its place", () => {
  // Away from home in the round before eero has written, net tells no device: the sentence
  // in the outline's place stands whatever the find holds, and says eero's reason itself.
  const why = "eero hasn't written what it read; see systemctl --user status eero-daemon";
  const away = reading(beforeEeroAway());
  for (const query of ["", "t", "no device is named like this"]) {
    const place = placed("live", away, { path: [], query });
    assert.equal(
      place,
      `<p class="empty">eero isn't answering, so no device is drawn: ${why}.</p>`,
      `the find holding "${query}"`,
    );
    const found = finding("live", away.network, query);
    const foot = footOf(
      { state: "live", since: SINCE },
      away.network,
      [],
      saidInside(away.network, away.house, found),
    );
    assert.equal(times(place + foot, why), 1, `eero's reason with the find holding "${query}"`);
  }
  // The outline is the found rows only where it draws them: a name held, over a device told.
  const whole = reading();
  assert.equal(finding("live", whole.network, "t"), true);
  assert.equal(finding("broken", whole.network, "t"), true, "a house stopped is found in still");
  assert.equal(finding("live", whole.network, "  "), false, "spaces alone name nothing");
  assert.equal(finding("live", whole.network, ""), false);
  assert.equal(finding("live", networkFrom(beforeEero()), "t"), true, "the modem is told to find");
  assert.equal(finding("live", undefined, "t"), false, "nothing is drawn before net has told");
  assert.ok(
    placed("live", whole, { path: [], query: "t" }).includes('class="node floor found"'),
    "a name found over the house drew no found row",
  );
  assert.equal(placed("live", undefined, { path: [], query: "" }), "");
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
  // A net that starts again tells every kind empty until its first reading is done.
  const empty = networkFrom([]);
  assert.equal(emptyOf("broken", undefined), UNANSWERED);
  assert.equal(emptyOf("broken", empty), UNANSWERED);
  assert.equal(emptyOf("stale", undefined), UNREACHED);
  assert.equal(emptyOf("live", empty), NAMELESS);
  // A house net names no device of because eero isn't answering says that, and why: as away
  // from home in the round before eero has written, when nothing else answers either.
  assert.equal(
    emptyOf("live", networkFrom(beforeEeroAway())),
    "eero isn't answering, so no device is drawn: eero hasn't written what it read; see systemctl --user status eero-daemon.",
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

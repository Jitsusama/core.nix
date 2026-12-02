// How the page reads machines the node says were stopped on purpose, as
// the 27 cloud machines of 1 December 2026 were: out of reach, yet nothing
// wrong, so they are counted apart in the headline, named in one quiet
// line, and drawn nowhere else, while one lost beside them stays out of
// reach as before.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { landingOf } from "../address.ts";
import { bridgeOfSystem } from "../bridge.ts";
import {
  awayOf,
  MACHINES_DRAWN,
  partsOf,
  placesOf,
  reachedOf,
  STOPPED_ROW,
  stoppedOf,
} from "../draw.ts";
import { looksOf, sectionOf } from "../looks.ts";
import { machineHeadline } from "../machine.ts";
import { keyOf, type System, type Thing } from "../model.ts";
import { tiesOf } from "../ties.ts";
import { systemMade } from "./told.ts";

/** A machine the node reaches, standing as `health` says, worth a look for `side`. */
function reached(name: string, health: Thing["health"], side: string[] = []): Thing {
  const ties = tiesOf({ reached: true, stopped: false });
  const key = keyOf("machine", name);
  return { kind: "machine", key, name, health, says: "", side, address: undefined, ties };
}

/**
 * A machine the node says was stopped, as the daemon says one (machines.rs):
 * good, unless its record says something worth a look for `side`.
 */
function stopped(name: string, health: Thing["health"] = "good", side: string[] = []): Thing {
  const ties = tiesOf({ reached: false, stopped: true });
  const key = keyOf("machine", name);
  return {
    kind: "machine",
    key,
    name,
    health,
    says: "is stopped",
    side,
    address: undefined,
    ties,
  };
}

/** A machine out of reach the node didn't say was stopped. */
function away(name: string): Thing {
  const ties = tiesOf({ reached: false, stopped: false });
  const key = keyOf("machine", name);
  const side = ["out of reach"];
  return {
    kind: "machine",
    key,
    name,
    health: "bad",
    says: "is out of reach",
    side,
    address: undefined,
    ties,
  };
}

function system(things: readonly Thing[]): System {
  return systemMade({ machine: "plover", readAt: "2026-12-01T23:15:00Z", health: "bad", things });
}

const when = (at: string): string => `at ${at.slice(11, 16)}`;

/** Two ready, two stopped and one lost, worst first as the machines part lists them. */
const FIVE: readonly Thing[] = [
  away("cloud-9"),
  reached("plover", "good"),
  reached("tern", "good"),
  stopped("kite"),
  stopped("wren"),
];

it("the headline counts the stopped apart, good, after those out of reach", () => {
  assert.deepEqual(machineHeadline(system(FIVE)), {
    machines: "Five machines",
    stand: "one out of reach and two stopped",
    health: "bad",
  });
  assert.deepEqual(
    machineHeadline(system([reached("plover", "good"), stopped("kite"), stopped("wren")])),
    { machines: "Three machines", stand: "two stopped", health: "good" },
    "stopped alone is nothing wrong",
  );
});

it("the stopped are named in one quiet line, with no section, row or place", () => {
  const read = system(FIVE);
  assert.deepEqual(
    stoppedOf(read).map((thing) => thing.name),
    ["kite", "wren"],
  );
  assert.deepEqual(
    awayOf(read).map((thing) => thing.name),
    ["cloud-9"],
    "out of reach is only the one lost",
  );
  assert.deepEqual(
    reachedOf(read).map((thing) => thing.name),
    ["plover", "tern"],
  );
  const drawn = partsOf(read, when);
  assert.ok(
    drawn.includes('Two machines stopped: <span translate="no">kite and wren</span>.'),
    drawn,
  );
  const awaySection = drawn.slice(
    drawn.indexOf('id="away"'),
    drawn.indexOf("</section>", drawn.indexOf('id="away"')),
  );
  assert.ok(awaySection.includes("one machine the mycelium can&#39;t reach"), awaySection);
  for (const name of ["kite", "wren"]) {
    assert.ok(!drawn.includes(`data-row="machine:${name}"`), `${name} is no row`);
    assert.ok(!awaySection.includes(name), `${name} isn't out of reach`);
  }
  assert.ok(
    drawn.indexOf("machines stopped") < drawn.indexOf('id="across"'),
    "after the machines, before the parts across them",
  );
  const places = placesOf(read);
  assert.ok(!(places.includes("kite") || places.includes("wren")), places);
  const bridge = bridgeOfSystem(read);
  assert.ok(!bridge.includes(">kite<"), "a stopped machine stands no pier");
  assert.ok(bridge.includes("One machine out of reach, named below."), "the stopped not counted");
});

it("no stopped machine is a look, and one lost beside them still is", () => {
  const list = looksOf(system(FIVE), MACHINES_DRAWN);
  assert.deepEqual(
    list.looks.map((look) => [look.whose, look.words]),
    [["cloud-9", "Out of reach"]],
  );
  assert.deepEqual(
    looksOf(system([reached("plover", "good"), stopped("kite")]), MACHINES_DRAWN).looks,
    [],
  );
});

it("one stopped is said alone, and many past what the line names are counted", () => {
  const one = partsOf(system([reached("plover", "good"), stopped("kite")]), when);
  assert.ok(one.includes('One machine stopped: <span translate="no">kite</span>.'), one);
  const fleet = Array.from({ length: 27 }, (_, at) => stopped(`cloud-${at + 1}`));
  const drawn = partsOf(system(fleet), when);
  assert.ok(drawn.includes("cloud-24 and 3 more</span>."), drawn);
  assert.ok(!drawn.includes("cloud-25"), "past those named, counted");
});

it("a stopped machine's own looks stay, leading to the line naming it, and colour the headline", () => {
  const read = system([reached("plover", "good"), stopped("kite", "bad", ["disk nearly full"])]);
  assert.deepEqual(
    looksOf(read, MACHINES_DRAWN).looks.map((look) => [look.whose, look.words, look.href]),
    [["kite", "Disk nearly full", "#stopped"]],
    "stopped, its disk is still Joel's to know of",
  );
  assert.deepEqual(
    machineHeadline(read),
    { machines: "Two machines", stand: "one stopped", health: "bad" },
    "a stopped machine with a fault isn't called good",
  );
  assert.ok(partsOf(read, when).includes('id="stopped"'), "the line its look leads to");
  assert.equal(sectionOf("#stopped"), STOPPED_ROW, "where a click on it puts the cursor");
});

it("an address naming a stopped machine lands on the line naming it, saying so", () => {
  const read = system(FIVE);
  const apart = { away: awayOf(read), stopped: stoppedOf(read) };
  assert.deepEqual(landingOf(reachedOf(read), "kite", "in", apart), {
    row: STOPPED_ROW,
    note: "kite is stopped on purpose, so it is only named here; the map has it.",
  });
  assert.ok(
    partsOf(read, when).includes(`data-row="${STOPPED_ROW}" href="../mycelium/"`),
    "a row the cursor lands on, leading to the map, where those past the named are",
  );
  const fleet = system(Array.from({ length: 27 }, (_, at) => stopped(`cloud-${at + 1}`)));
  const many = { away: awayOf(fleet), stopped: stoppedOf(fleet) };
  assert.deepEqual(
    ["cloud-24", "cloud-25"].map((name) => landingOf(reachedOf(fleet), name, "in", many).note),
    [
      "cloud-24 is stopped on purpose, so it is only named here; the map has it.",
      "cloud-25 is stopped on purpose, so it is only counted here; the map has it.",
    ],
    "one past those the line names is said to be counted, not named",
  );
});

it("a machine from a daemon that doesn't say it's stopped isn't", () => {
  assert.equal(tiesOf({ reached: false }).stopped, false);
});

it("a machine is counted once, stopped or in reach, whatever its record leaves out", () => {
  const alone = tiesOf({ stopped: true });
  assert.deepEqual([alone.reached, alone.stopped], [false, true], "stopped, so not in reach");
  const both = tiesOf({ reached: true, stopped: true });
  assert.deepEqual([both.reached, both.stopped], [true, false], "a link up is the last word");
  // Worth a look, since a machine in reach and good adds no word to the
  // headline: counted twice, it would read "one worth a look and one stopped".
  const kite = { ...stopped("kite", "watch"), ties: alone };
  const read = system([reached("plover", "good"), kite]);
  assert.deepEqual(machineHeadline(read), {
    machines: "Two machines",
    stand: "one stopped",
    health: "watch",
  });
  assert.ok(!placesOf(read).includes("kite"), "no place for one stopped");
  assert.ok(!bridgeOfSystem(read).includes(">kite<"), "no pier for one stopped");
});

it("the stopped line names three or more with commas, and all of 24 with none counted", () => {
  const three = partsOf(system([stopped("kite"), stopped("wren"), stopped("tern")]), when);
  assert.ok(three.includes("kite, wren and tern</span>."), three);
  const fleet = Array.from({ length: 24 }, (_, at) => stopped(`cloud-${at + 1}`));
  const drawn = partsOf(system(fleet), when);
  assert.ok(drawn.includes("cloud-23 and cloud-24</span>."), drawn);
  assert.ok(!drawn.includes("more</span>"), "none past those named");
});

it("a look's link puts the cursor on a machine drawn here, those out of reach or the stopped", () => {
  assert.equal(sectionOf("#machine-3"), "machine-3");
  assert.equal(sectionOf("#away"), "away");
  assert.equal(sectionOf("#stopped"), "stopped");
  for (const elsewhere of ["../mycelium/", "#machine-", "#stopped-1", "../mycelium/#stopped"]) {
    assert.equal(sectionOf(elsewhere), undefined, elsewhere);
  }
});

// Which row of the outline a machine falls in and what its row draws of it: at hand or one of
// the cloud's three rows by the word its node passes, its cells and whether it's reached; the
// order of the rows and which aren't listed when empty; each machine's square; and which of
// the idle are named.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Thing } from "../model.ts";
import {
  ACROSS,
  AWAY,
  IDLE,
  idleNamed,
  listedOf,
  placeOf,
  rowsOf,
  STOPPED,
  squaresOf,
  strandedOf,
  tailOf,
  WORK,
} from "../outline.ts";
import {
  CLOUD,
  cloudFigures,
  cloudTold,
  fleetTold,
  machineTold,
  NEARLY_FULL,
  systemTold,
  type Told,
  thingOf,
} from "./told.ts";

it("a machine falls at hand unless its node says it costs money", () => {
  for (const [costs, place] of [
    [true, WORK],
    [false, "hand"],
    [null, "hand"],
    [undefined, "hand"],
  ] as const) {
    const thing = thingOf({ cells: [1, 0], figures: { costs_money: costs } });
    assert.equal(placeOf(thing, "kestrel"), place, `one saying ${String(costs)} fell elsewhere`);
  }
});

it("a cloud machine falls by whether it is reached and whether it holds cells", () => {
  assert.equal(placeOf(thingOf({ cells: [0, 2] }), "kestrel"), WORK, "idle cells are held");
  assert.equal(placeOf(thingOf({ cells: [0, 0] }), "kestrel"), IDLE, "none held is idle");
  assert.equal(placeOf(thingOf({ cells: null }), "kestrel"), IDLE, "cells not read is idle");
  const lost = thingOf({ reached: false, cells: [3, 0] });
  assert.equal(placeOf(lost, "kestrel"), AWAY, "one the node can't reach is out of reach");
  const stopped = thingOf({ reached: false, stopped: true });
  assert.equal(placeOf(stopped, "kestrel"), STOPPED, "one stopped on purpose is never lost");
  const home = thingOf({ reached: false, stopped: true }, false);
  assert.equal(placeOf(home, "kestrel"), STOPPED, "one at hand stopped is named with them");
});

it("the machine the page is read on is at hand, whatever it costs", () => {
  const worker = thingOf({ cells: [4, 0] });
  assert.equal(placeOf(worker, worker.name), "hand", "this machine was counted into the cloud");
  assert.equal(placeOf(worker, "kestrel"), WORK, "another's machine was taken for this one");
});

it("lists the rows in order, and none for a row with nothing in it", () => {
  const all = listedOf(systemTold(fleetTold()));
  assert.deepEqual(rowsOf(all), ["machine:kestrel", WORK, IDLE, AWAY, ACROSS]);
  const none = listedOf(systemTold([machineTold("osprey"), machineTold("kestrel")]));
  assert.deepEqual(
    rowsOf(none),
    ["machine:kestrel", "machine:osprey", ACROSS],
    "with no cloud machine: the machines at hand, this one first, and the parts across them",
  );
  const busy = listedOf(
    systemTold([machineTold("kestrel"), cloudTold("000001", { cells: [1, 0] })]),
  );
  assert.deepEqual(
    rowsOf(busy),
    ["machine:kestrel", WORK, ACROSS],
    "idle and away weren't left out",
  );
  const halted = listedOf(systemTold([machineTold("wren", { reached: false, stopped: true })]));
  assert.deepEqual(rowsOf(halted), [STOPPED, ACROSS], "those stopped are one line of their own");
});

it("sorts a hundred machines into the drawing's rows", () => {
  const listed = listedOf(systemTold(fleetTold()));
  const counts = [listed.hand, listed.work, listed.idle, listed.away].map((each) => each.length);
  assert.deepEqual(counts, [1, 15, 32, 59], "107 machines fell in other rows");
  assert.equal(listed.work[0]?.name, `${CLOUD}417287`, "what is worth a look didn't lead");
  assert.deepEqual(
    listed.work.slice(1, 4).map((each) => tailOf(each.name).said),
    ["531904", "602118", "588340"],
    "the rest weren't in order of the cells they hold",
  );
  assert.equal(strandedOf(listed.away).length, 6, "only those still holding cells are named");
});

it("draws a square a machine: bright when busy, hollow out of reach, gold worth a look", () => {
  const work = (told: Told): Thing => thingOf({ cells: [1, 0], ...told });
  const squares = squaresOf(
    [
      work({ figures: cloudFigures([0.4, 0.1, 0.1]) }),
      work({ figures: cloudFigures([0.1, 0.1, 0.1]) }),
      work({ health: "watch", side: ["booted 2 hours ago after a firmware error"] }),
      work({ health: "bad", side: [NEARLY_FULL.side] }),
    ],
    WORK,
  );
  assert.deepEqual(squares, ["busy", "lit", "look", "trouble"]);
  assert.deepEqual(squaresOf([thingOf({})], IDLE), ["dim"], "an idle machine is drawn dim");
  const away = [thingOf({ reached: false }), thingOf({ reached: false, cells: [0, 2] })];
  assert.deepEqual(squaresOf(away, AWAY), ["hollow", "look"], "cells left out of reach are gold");
});

it("keeps each machine's square in its place between readings", () => {
  const named = (digits: string, cells: number): Thing =>
    listedOf(systemTold([cloudTold(digits, { cells: [cells, 0] })])).work[0] as Thing;
  const [one, other] = [named("000002", 1), named("000001", 9)];
  const busy = { ...one, ties: { ...one.ties, figures: { ...one.ties.figures, cpuBusy: 0.9 } } };
  assert.deepEqual(squaresOf([busy, other], WORK), ["lit", "busy"], "squares go by name");
  assert.deepEqual(squaresOf([other, busy], WORK), ["lit", "busy"], "their order moved a square");
});

it("names nine idle machines, and any one opened past them", () => {
  const { idle } = listedOf(systemTold(fleetTold()));
  assert.equal(idleNamed(idle, new Set()).length, 9);
  const last = idle.at(-1) as Thing;
  const kept = idleNamed(idle, new Set([last.key]));
  assert.equal(kept.length, 10, "the one opened wasn't kept among those named");
  assert.equal(kept.at(-1), last);
});

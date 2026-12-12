// Which row of the outline a machine falls in and what its row draws of it: at hand or one of
// the cloud's three rows by the word its node passes, its cells and whether it's reached; the
// eight at hand drawn whole and the rest folded into one row; the order of the rows and which
// aren't listed when empty; each machine's square; and which of the idle are named.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Thing } from "../model.ts";
import {
  ACROSS,
  AWAY,
  HAND_WHOLE,
  IDLE,
  idleNamed,
  listedOf,
  MORE,
  namedAway,
  placeOf,
  rowsOf,
  STOPPED,
  squaresOf,
  tailOf,
  WORK,
} from "../outline.ts";
import {
  CLOUD,
  cloudFigures,
  cloudTold,
  fleetTold,
  lentUntold,
  machineTold,
  NEARLY_FULL,
  systemTold,
  type Told,
  thingOf,
} from "./told.ts";

it("a machine is the cloud's where its node's entry says it is lent, and at hand otherwise", () => {
  for (const [figures, place, what] of [
    [{ lent: true }, WORK, "one lent that says nothing of what it costs"],
    [{ lent: true, costs_money: false }, WORK, "a worker that declares no cost"],
    [{ lent: false }, "hand", "one its node's entry says is his own"],
    [{ lent: false, costs_money: false }, "hand", "one that declares no cost and isn't lent"],
    [{ lent: null }, "hand", "one whose word is no yes or no"],
    [{ costs_money: true }, "hand", "one from a daemon that tells no such word yet"],
    [{}, "hand", "one whose figures say nothing"],
  ] as const) {
    const thing = thingOf({ cells: [1, 0], figures });
    assert.equal(placeOf(thing, "kestrel"), place, `${what} fell elsewhere`);
  }
  const lost = thingOf({ reached: false, health: "bad", figures: { lent: true } });
  assert.equal(
    placeOf(lost, "kestrel"),
    AWAY,
    "a cloud room whose entry lost what it declared with its link stood as a laptop's row",
  );
});

it("draws eight machines at hand whole and folds the rest into one row", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  // As the daemon lists them: the worst first, so those out of reach lead.
  const told = [
    ...["gull0", "gull1", "gull2"].map((name) => machineTold(name, gone)),
    ...Array.from({ length: 9 }, (_, at) => machineTold(`tern${at}`)),
    machineTold("kestrel"),
  ];
  const listed = listedOf(systemTold(told));
  assert.equal(HAND_WHOLE, 8);
  assert.deepEqual(
    listed.hand.map((each) => each.name),
    ["kestrel", "tern0", "tern1", "tern2", "tern3", "tern4", "tern5", "tern6"],
    "the eight drawn whole weren't this machine and then those in reach",
  );
  assert.deepEqual(
    listed.more.map((each) => each.name),
    ["gull0", "gull1", "gull2", "tern7", "tern8"],
    "the rest weren't folded, in the order they were told",
  );
  assert.deepEqual(rowsOf(listed), [...listed.hand.map((each) => each.key), MORE, ACROSS]);
  const few = listedOf(systemTold(told.slice(0, 8)));
  assert.deepEqual(
    [few.hand.map((each) => each.name).slice(0, 4), few.more],
    [["gull0", "gull1", "gull2", "tern0"], []],
    "eight or fewer weren't all drawn whole, in the order they were told",
  );
});

it("holds a fleet whose daemon tells no such word yet to nine rows, never one a machine", () => {
  const listed = listedOf(systemTold(fleetTold().map(lentUntold)));
  assert.deepEqual(
    [listed.hand.length, listed.more.length, listed.work.length, listed.away.length],
    [8, 99, 0, 0],
    "107 machines the daemon doesn't tell apart weren't eight rows and one fold",
  );
  assert.equal(listed.hand[0]?.name, "kestrel");
  assert.ok(
    listed.hand.every((each) => each.ties.reached),
    "a machine out of reach took a whole row while one in reach was folded",
  );
  assert.equal(rowsOf(listed).length, 8 + 1 + 1);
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
  assert.equal(namedAway(listed.away).length, 6, "only those still holding cells are named");
});

it("names one out of reach that carries a look of its own, though it holds no cells", () => {
  const full = cloudTold("000001", {
    reached: false,
    health: "bad",
    side: ["out of reach", NEARLY_FULL.side],
  });
  const quiet = cloudTold("000002", { reached: false, health: "bad", side: ["out of reach"] });
  const { away } = listedOf(systemTold([full, quiet]));
  assert.deepEqual(
    namedAway(away).map((each) => tailOf(each.name).said),
    ["000001"],
    "a nearly full disk on a machine gone quiet was only counted",
  );
});

it("draws a square a machine: bright when busy, hollow out of reach, gold worth a look", () => {
  const work = (told: Told): Thing => thingOf({ cells: [1, 0], ...told });
  const squares = squaresOf([
    work({ figures: cloudFigures([0.4, 0.1, 0.1]) }),
    work({ figures: cloudFigures([0.1, 0.1, 0.1]) }),
    work({ health: "watch", side: ["booted 2 hours ago after a firmware error"] }),
    work({ health: "bad", side: [NEARLY_FULL.side] }),
  ]);
  assert.deepEqual(squares, ["busy", "lit", "look", "trouble"]);
  assert.deepEqual(squaresOf([thingOf({})]), ["dim"], "an idle machine is drawn dim");
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const away = [thingOf(gone), thingOf({ ...gone, cells: [0, 2] })];
  assert.deepEqual(squaresOf(away), ["hollow", "look"], "cells left out of reach are gold");
  const full = thingOf({ ...gone, side: ["out of reach", NEARLY_FULL.side] });
  assert.deepEqual(
    squaresOf([full]),
    ["trouble"],
    "a look one out of reach still carries wasn't drawn in its tone",
  );
});

it("keeps each machine's square in its place between readings", () => {
  const named = (digits: string, cells: number): Thing =>
    listedOf(systemTold([cloudTold(digits, { cells: [cells, 0] })])).work[0] as Thing;
  const [one, other] = [named("000002", 1), named("000001", 9)];
  const busy = { ...one, ties: { ...one.ties, figures: { ...one.ties.figures, cpuBusy: 0.9 } } };
  assert.deepEqual(squaresOf([busy, other]), ["lit", "busy"], "squares go by name");
  assert.deepEqual(squaresOf([other, busy]), ["lit", "busy"], "their order moved a square");
});

it("names nine idle machines, and any one opened past them", () => {
  const { idle } = listedOf(systemTold(fleetTold()));
  assert.equal(idleNamed(idle, new Set()).length, 9);
  const last = idle.at(-1) as Thing;
  const kept = idleNamed(idle, new Set([last.key]));
  assert.equal(kept.length, 10, "the one opened wasn't kept among those named");
  assert.equal(kept.at(-1), last);
  const asking = Array.from({ length: 11 }, (_, at) =>
    cloudTold(`0000${String(at).padStart(2, "0")}`, { health: "bad", side: [NEARLY_FULL.side] }),
  );
  const troubled = listedOf(systemTold(asking)).idle;
  assert.equal(
    idleNamed(troubled, new Set()).length,
    11,
    "an idle machine worth a look was counted among those holding nothing, past the nine",
  );
});

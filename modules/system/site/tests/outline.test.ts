// Which row of the outline a machine falls in and what its row draws of it: at hand or one of
// the cloud's three rows by the word its node passes, its cells and whether it's reached; the
// eight at hand drawn whole and the rest folded into one row, every one not told from the
// cloud's among them; rows standing by name through a reading, at hand and in each part of
// the cloud, and the row the reader has open or is on left where they have it, whole, folded
// or in its part; the order of the rows and which aren't listed when empty; each machine's
// square; and which of the idle and of those out of reach are named.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Thing } from "../model.ts";
import {
  ACROSS,
  AWAY,
  HAND_WHOLE,
  IDLE,
  idleNamed,
  type Listed,
  listedOf,
  MORE,
  namedAway,
  placeOf,
  rowsOf,
  STOPPED,
  squaresOf,
  staysOf,
  untold,
  WORK,
} from "../outline.ts";
import { tailOf } from "../readings.ts";
import {
  CLOUD,
  cloudFigures,
  cloudTold,
  fleetTold,
  lentUntold,
  machineTold,
  NEARLY_FULL,
  own,
  systemTold,
  type Told,
  thingOf,
} from "./told.ts";

it("a machine is the cloud's where its node's entry says it is lent, and at hand otherwise", () => {
  for (const [figures, place, what] of [
    [{ lent: true }, WORK, "one lent that says nothing of what it costs"],
    [{ lent: true, costs_money: false }, WORK, "a worker that declares no cost"],
    [{ lent: false }, "hand", "one its node's entry says is his own"],
    [{ lent: false, costs_money: true }, "hand", "one told his own, whatever it costs"],
    [{ lent: null }, "hand", "one whose entry can't say"],
    [{ lent: null, costs_money: false }, "hand", "one whose entry can't say, declaring no cost"],
    [{ lent: undefined }, "hand", "one whose figures say nothing"],
  ] as const) {
    const thing = thingOf({ cells: [1, 0], figures });
    assert.equal(placeOf(thing, "kestrel"), place, `${what} fell elsewhere`);
  }
  const lost = thingOf({ reached: false, health: "bad", figures: { lent: true } });
  assert.equal(
    placeOf(lost, "kestrel"),
    AWAY,
    "a cloud machine out of reach stood as a laptop's row",
  );
});

it("a record that says it costs money is the cloud's where the daemon tells no such word", () => {
  const old = thingOf({ cells: [1, 0], figures: { costs_money: true, lent: undefined } });
  assert.equal(
    placeOf(old, "kestrel"),
    WORK,
    "a machine that declares its cost stood at hand against a daemon too old to say it is lent",
  );
  assert.equal(untold(old, "kestrel"), false, "and was said not told from the cloud's");
  const listed = listedOf(systemTold(fleetTold().map(lentUntold)));
  assert.deepEqual(
    [listed.hand.length, listed.more.length, listed.work.length, listed.idle.length],
    [1, 0, 15, 32],
    "the drawing's fleet fell elsewhere against such a daemon than against one that tells it",
  );
  assert.equal(listed.away.length, 59);
});

it("folds every machine not told from the cloud's, however few, and never draws one whole", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const told = [
    machineTold("kestrel"),
    machineTold("osprey"),
    machineTold("wren", { ...gone, figures: { lent: null } }),
    machineTold("gull", { figures: { lent: undefined } }),
  ];
  const listed = listedOf(systemTold(told));
  assert.deepEqual(
    [listed.hand.map((each) => each.name), listed.more.map((each) => each.name)],
    [
      ["kestrel", "osprey"],
      ["gull", "wren"],
    ],
    "a machine its node's entry can't tell from the cloud's stood whole, as one of his own",
  );
  assert.deepEqual(rowsOf(listed), ["machine:kestrel", "machine:osprey", MORE, ACROSS]);
  assert.ok(listed.more.every((each) => untold(each, "kestrel")));
  const here = listedOf(systemTold([machineTold("kestrel", { figures: { lent: null } })]));
  assert.deepEqual(
    [here.hand.length, here.more.length],
    [1, 0],
    "the machine the page is read on was folded for want of the word",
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
    "the rest weren't folded, by name",
  );
  assert.deepEqual(rowsOf(listed), [...listed.hand.map((each) => each.key), MORE, ACROSS]);
  const few = listedOf(systemTold(told.slice(0, 8)));
  assert.deepEqual(
    [few.hand.map((each) => each.name).slice(0, 4), few.more],
    [["gull0", "gull1", "gull2", "tern0"], []],
    "eight or fewer weren't all drawn whole, by name",
  );
});

it("stands each row by its name, so a reading that tells them in another order moves none", () => {
  const names = ["wren", "osprey", "kestrel", "gull", "tern"];
  const told = names.map((name) => machineTold(name));
  const rows = (machines: readonly { readonly key: string }[]) =>
    listedOf(systemTold(machines)).hand.map((each) => each.name);
  const order = ["kestrel", "gull", "osprey", "tern", "wren"];
  assert.deepEqual(rows(told), order, "the rows weren't this machine and then the rest by name");
  // As the daemon tells them once tern turns: the worst first, then by name.
  const turned = [
    machineTold("tern", { health: "watch", side: ["on battery at 9%"] }),
    ...told.filter((each) => each.key !== "machine:tern").reverse(),
  ];
  assert.deepEqual(rows(turned), order, "a machine whose health turned moved the rows under it");
});

/** The names of the machines `listed` folds, in order. */
function folded(listed: Listed): string[] {
  return listed.more.map((each) => each.name);
}

it("leaves the row the reader has open or is on where they have it, through a reading", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const before = listedOf(
    systemTold([machineTold("kestrel"), machineTold("gull", gone), ...terns]),
  );
  assert.deepEqual([before.hand.at(-1)?.name, folded(before)], ["tern6", ["gull", "tern7"]]);
  // gull comes back in reach, and by name it stands ahead of every tern.
  const after = systemTold([machineTold("kestrel"), machineTold("gull"), ...terns]);
  assert.deepEqual(
    folded(listedOf(after)),
    ["tern6", "tern7"],
    "with nobody on it, the eighth row isn't folded by the one that came back",
  );
  for (const [rows, what] of [
    [["machine:tern6"], "the row the reader has open"],
    [[null, "machine:tern6"], "the row the cursor is on"],
  ] as const) {
    const kept = listedOf(after, staysOf(before, rows));
    assert.ok(
      kept.hand.some((each) => each.name === "tern6"),
      `${what} was folded away under them by another machine coming back`,
    );
    assert.equal(kept.hand.length, HAND_WHOLE + 1, "and another row gave way for it");
  }
  // gull and tern6 go, so eight are at hand and tern7 would stand whole.
  const fewer = systemTold([machineTold("kestrel"), ...terns.filter((_, at) => at !== 6)]);
  assert.deepEqual(folded(listedOf(fewer)), [], "with nobody on it, eight at hand fold none");
  assert.deepEqual(
    folded(listedOf(fewer, staysOf(before, [MORE, "machine:tern7"]))),
    ["tern7"],
    "a machine open inside the fold was lifted out of it, beside the fold still open",
  );
  assert.deepEqual(
    [...listedOf(fewer, staysOf(before, [MORE, "machine:tern7"])).strays],
    [],
    "a machine at hand kept in the fold was said kept away from where it falls",
  );
  assert.deepEqual(staysOf(undefined, ["machine:tern6"]), new Map());
});

/** The last six digits of each machine of `machines`, in order. */
function tails(machines: readonly Thing[]): string[] {
  return machines.map((each) => tailOf(each.name).said);
}

it("stands a part's rows by name, so another machine's cells or its trouble moves none", () => {
  const machines = (cells: readonly number[], told: Told = {}) => [
    cloudTold("000003", { cells: [cells[0] ?? 0, 0] }),
    cloudTold("000001", { cells: [cells[1] ?? 0, 0] }),
    cloudTold("000002", { cells: [cells[2] ?? 0, 0], ...told }),
  ];
  const order = ["000001", "000002", "000003"];
  assert.deepEqual(tails(listedOf(systemTold(machines([1, 2, 3]))).work), order);
  const moved = machines([9, 1, 1], { health: "bad", side: [NEARLY_FULL.side] });
  assert.deepEqual(
    tails(listedOf(systemTold(moved)).work),
    order,
    "a machine that took cells, or one whose disk filled, moved the rows around it",
  );
  // The last by name is in trouble and told first, as the daemon tells the worst: a part
  // listed by tone would lead with it, as one listed as told would.
  const idle = machines([0, 0, 0]).map((each, at) =>
    at === 0
      ? cloudTold("000003", { health: "bad", side: [NEARLY_FULL.side], looks: [NEARLY_FULL] })
      : each,
  );
  assert.deepEqual(
    tails(listedOf(systemTold(idle)).idle),
    order,
    "an idle machine's trouble moved it ahead of those before it by name",
  );
  // The later by name still holds cells and is told first: a part listed by cells would
  // lead with it too.
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const away = [cloudTold("000002", { ...gone, cells: [0, 4] }), cloudTold("000001", gone)];
  assert.deepEqual(
    tails(listedOf(systemTold(away)).away),
    ["000001", "000002"],
    "the cells left on a machine out of reach moved it ahead of one before it by name",
  );
});

it("leaves a cloud machine the reader has open or is on in the part it was in", () => {
  const key = `machine:${CLOUD}000002`;
  const told = (how: Told) =>
    systemTold([machineTold("kestrel"), cloudTold("000001"), cloudTold("000002", how)]);
  const before = listedOf(told({}));
  assert.deepEqual(tails(before.idle), ["000001", "000002"]);
  // It takes its first cell, which makes it one at work.
  const busy = told({ cells: [1, 0] });
  assert.deepEqual(tails(listedOf(busy).work), ["000002"], "with nobody on it, it is at work");
  for (const [rows, what] of [
    [[IDLE, key], "the machine the reader has open"],
    [[IDLE, null, key], "the machine the cursor is on"],
  ] as const) {
    const kept = listedOf(busy, staysOf(before, rows));
    assert.deepEqual(
      [tails(kept.idle), tails(kept.work)],
      [["000001", "000002"], []],
      `${what} left its part under them when it took a cell`,
    );
    assert.deepEqual(
      [[...kept.held], [...kept.strays]],
      [[key], [key]],
      "and the listing doesn't say which it holds, away from where it falls",
    );
  }
  const lost = told({ reached: false, health: "bad", side: ["out of reach"] });
  const out = listedOf(lost, staysOf(before, [IDLE, key]));
  assert.deepEqual(
    [tails(out.idle), tails(out.away)],
    [["000001", "000002"], []],
    "a machine the reader has open left its part when it went out of reach",
  );
  assert.deepEqual(
    tails(namedAway(listedOf(lost).away, new Set([key]))),
    ["000002"],
    "one out of reach the reader holds, asking nothing, was only counted",
  );
  const halted = listedOf(told({ reached: false, stopped: true }), staysOf(before, [IDLE, key]));
  assert.deepEqual(
    [tails(halted.idle), tails(halted.stopped)],
    [["000001"], ["000002"]],
    "one stopped on purpose is named with those stopped, held or not",
  );
  const his = listedOf(told({ figures: { lent: false } }), staysOf(before, [IDLE, key]));
  assert.deepEqual(
    [his.hand.map((each) => each.name), tails(his.idle)],
    [["kestrel"], ["000001", "000002"]],
    "a machine told his own while the reader is on it left its part for a row at hand",
  );
  const lent = listedOf(
    systemTold([machineTold("kestrel"), machineTold("osprey", { figures: cloudFigures() })]),
    staysOf(listedOf(systemTold([machineTold("kestrel"), machineTold("osprey")])), [
      "machine:osprey",
    ]),
  );
  assert.deepEqual(
    lent.hand.map((each) => each.name),
    ["kestrel", "osprey"],
    "a machine at hand told lent while the reader has it open left for the cloud",
  );
});

it("keeps the drawing's fleet, told all his own, to eight rows and one fold", () => {
  const listed = listedOf(systemTold(fleetTold().map(own)));
  assert.deepEqual(
    [listed.hand.length, listed.more.length, listed.work.length, listed.away.length],
    [8, 99, 0, 0],
    "107 machines at hand weren't eight rows and one fold",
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
  assert.deepEqual(
    tails(listed.work.slice(0, 4)),
    ["417287", "498213", "531904", "574026"],
    "the machines at work weren't in order of their names",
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

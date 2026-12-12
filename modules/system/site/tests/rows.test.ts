// The words of the rows that stand for many machines: each part of the cloud and what asks
// among its machines, the one quiet sentence naming those stopped on purpose, what the machines
// of a row share, and the days those out of reach were heard over.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { listedOf } from "../outline.ts";
import {
  awayPhrase,
  cellsAmong,
  daysSaid,
  eachSaid,
  idlePhrase,
  stoppedSaid,
  workPhrase,
} from "../rows.ts";
import {
  cloudFigures,
  cloudTold,
  fleetTold,
  machineTold,
  NEARLY_FULL,
  systemTold,
} from "./told.ts";

const FIRMWARE = {
  side: "booted 2 hours ago after a firmware error",
  matters: "",
  health: "watch",
};

/** A cloud machine at work with the looks `looks`, as bad as the worst of them. */
function asking(digits: string, looks: readonly { side: string; health: string }[]) {
  const health = looks.some((look) => look.health === "bad") ? "bad" : "watch";
  return cloudTold(digits, { cells: [1, 0], health, side: looks.map((look) => look.side), looks });
}

it("says how many machines a part of the cloud holds, and the cells between them", () => {
  const { work, idle, away } = listedOf(systemTold(fleetTold()));
  assert.deepEqual(workPhrase(work), {
    said: "15 machines",
    asks: "one disk nearly full",
    tone: "trouble",
  });
  assert.equal(cellsAmong(work), 79);
  assert.deepEqual(idlePhrase(idle), { said: "32 ready, holding nothing", asks: "", tone: "well" });
  assert.deepEqual(awayPhrase(away), {
    said: "59 machines",
    asks: "6 still hold cells",
    tone: "look",
  });
  assert.equal(cellsAmong(away), 11);
});

it("says what asks among a row's machines: disks nearly full, else how many and how badly", () => {
  const said = (...machines: readonly { readonly key: string }[]) =>
    workPhrase(listedOf(systemTold(machines)).work);
  assert.equal(said(cloudTold("000001", { cells: [1, 0] })).asks, "", "nothing asks in a fine row");
  const full = [asking("000001", [NEARLY_FULL]), asking("000002", [NEARLY_FULL])];
  assert.equal(said(...full).asks, "2 disks nearly full");
  const mixed = said(...full, asking("000003", [FIRMWARE]));
  assert.deepEqual([mixed.asks, mixed.tone], ["2 in trouble and one worth a look", "trouble"]);
  const gold = said(asking("000003", [FIRMWARE]));
  assert.deepEqual([gold.asks, gold.tone], ["one worth a look", "look"]);
});

it("says so where an idle machine's cells weren't read, since it may hold some", () => {
  const read = cloudTold("000001");
  const unread = cloudTold("000002", { cells: null });
  const { idle } = listedOf(systemTold([read, unread]));
  assert.equal(idlePhrase(idle).said, "2 ready, one with cells not read");
  const none = listedOf(systemTold([unread])).idle;
  assert.equal(idlePhrase(none).said, "1 ready, their cells not read");
  const one = listedOf(systemTold([cloudTold("000003", { reached: false, cells: [0, 1] })])).away;
  assert.equal(awayPhrase(one).asks, "one still holds cells");
});

it("names those stopped on purpose in one sentence, nine by name and the rest counted", () => {
  const stopped = (count: number) =>
    listedOf(
      systemTold([
        machineTold("kite", { reached: false, stopped: true }),
        ...Array.from({ length: count - 1 }, (_, at) =>
          cloudTold(`00000${at}`, { reached: false, stopped: true }),
        ),
      ]),
    ).stopped;
  assert.deepEqual(stoppedSaid(stopped(1)), { count: "One machine stopped", names: "kite" });
  assert.deepEqual(stoppedSaid(stopped(2)), {
    count: "Two machines stopped",
    names: "kite and \u2026000000",
  });
  const many = stoppedSaid(stopped(12));
  assert.equal(many.count, "12 machines stopped");
  assert.ok(
    many.names.endsWith("\u2026000007 and 3 more"),
    `twelve stopped were named ${many.names}`,
  );
});

it("says once what every machine of a row shares, and only what they do", () => {
  const { work, idle } = listedOf(systemTold(fleetTold()));
  assert.equal(eachSaid(work), "96 cores, 378 GB of memory, a 492 GB disk");
  const smaller = cloudTold("000009", { figures: { ...cloudFigures(), cores: 88, memory: 346e9 } });
  const mixed = listedOf(systemTold([...fleetTold(), smaller])).idle;
  assert.equal(mixed.length, idle.length + 1);
  assert.equal(eachSaid(mixed), "a 492 GB disk", "what only some share was said of each");
});

it("says the days machines were last heard over, beside their bars", () => {
  const now = new Date(2026, 11, 12, 2, 47).getTime();
  const heard = { days: [4, 23, 3, 0, 3, 9, 9, 7, 1], oldest: 0, never: 0 };
  const from = (month: number, day: number): number => new Date(2026, month, day).getTime();
  assert.equal(
    daysSaid({ ...heard, from: from(11, 4), earlier: false }, now),
    "a bar a day, 4 to 12 Dec",
  );
  assert.equal(
    daysSaid({ ...heard, from: from(10, 29), earlier: true }, now),
    "a bar a day, from before 29 Nov to 12 Dec",
  );
  assert.equal(
    daysSaid({ ...heard, days: [59], from: from(11, 12), earlier: false }, now),
    "all today",
  );
  assert.equal(daysSaid({ ...heard, days: [], from: now, earlier: false }, now), "");
});

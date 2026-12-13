// The words of the rows that stand for many machines: each part of the cloud and what asks
// among its machines, those at hand past the eight drawn whole, the one quiet sentence naming
// those stopped on purpose, what the machines of a row share, and the days those out of reach
// were heard over. Nothing is said of cells that weren't read but that they weren't.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { listedOf } from "../outline.ts";
import {
  awayPhrase,
  cellsAmong,
  daysSaid,
  eachSaid,
  holdingSaid,
  idlePhrase,
  morePhrase,
  mostAmong,
  stoppedAsks,
  stoppedSaid,
  workPhrase,
  worthOf,
} from "../rows.ts";
import {
  cloudFigures,
  cloudTold,
  fleetTold,
  lentUntold,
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
  assert.equal(holdingSaid(idle), "one with cells not read");
  assert.equal(holdingSaid([]), "holding nothing");
});

it("says of those out of reach that their cells weren't read, never that they hold none", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const unread = [
    cloudTold("000001", { ...gone, cells: null }),
    cloudTold("000002", { ...gone, cells: null }),
  ];
  assert.deepEqual(awayPhrase(listedOf(systemTold(unread)).away), {
    said: "2 machines, their cells not read",
    asks: "",
    tone: "well",
  });
  const mixed = [...unread, cloudTold("000003", { ...gone, cells: [0, 2] })];
  assert.deepEqual(awayPhrase(listedOf(systemTold(mixed)).away), {
    said: "3 machines, 2 with cells not read",
    asks: "one still holds cells",
    tone: "look",
  });
});

it("says what else those out of reach and those stopped carry, beside the cells left", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach", NEARLY_FULL.side] };
  const away = [
    cloudTold("000001", gone),
    cloudTold("000002", { ...gone, side: ["out of reach"], cells: [1, 0] }),
    cloudTold("000003", { ...gone, side: ["out of reach"] }),
  ];
  assert.deepEqual(
    awayPhrase(listedOf(systemTold(away)).away),
    { said: "3 machines", asks: "one still holds cells · one disk nearly full", tone: "trouble" },
    "a disk nearly full on one out of reach went unsaid on the row that counts it",
  );
  const halted = listedOf(
    systemTold([
      machineTold("kite", { reached: false, stopped: true }),
      machineTold("wren", {
        reached: false,
        stopped: true,
        health: "bad",
        side: [NEARLY_FULL.side],
        looks: [NEARLY_FULL],
      }),
    ]),
  ).stopped;
  assert.deepEqual(
    stoppedAsks(halted),
    { asks: "one disk nearly full among them", tone: "trouble" },
    "stopped, its disk is still his to know of",
  );
  assert.deepEqual(
    stoppedAsks(halted.slice(1)),
    { asks: "nearly full disk, 20 GB free", tone: "trouble" },
    "one stopped alone didn't say its own look",
  );
  assert.deepEqual(stoppedAsks(halted.slice(0, 1)), { asks: "", tone: "well" });
});

it("says how many at hand are folded past the eight, and what asks among them", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const fine = (name: string, told = {}) =>
    machineTold(name, { figures: { lent: false }, ...told });
  const many = [
    machineTold("kestrel"),
    ...Array.from({ length: 9 }, (_, at) => fine(`tern${at}`)),
    fine("wren", { health: "watch", side: ["on battery at 9%"] }),
    fine("gull", { ...gone, cells: [1, 0] }),
  ];
  assert.deepEqual(morePhrase(listedOf(systemTold(many)).more), {
    said: "4 machines",
    asks: "one out of reach still holds cells · one worth a look",
    tone: "look",
  });
  assert.equal(
    morePhrase(listedOf(systemTold(many.map(lentUntold))).more).said,
    "11 machines, not yet told from the cloud's",
    "machines the daemon doesn't tell from the cloud's were said to be at hand, no more",
  );
  const mixed = [...many.slice(0, -1), fine("gull", { ...gone, figures: { lent: null } })];
  assert.equal(
    morePhrase(listedOf(systemTold(mixed)).more).said,
    "4 machines, one not yet told from the cloud's",
    "one not told among those folded was said as his own with the rest",
  );
});

it("says each machine once on its row, as the tab counts it, though it asks twice", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach", NEARLY_FULL.side] };
  const both = cloudTold("000001", { ...gone, cells: [1, 0] });
  const away = listedOf(systemTold([both])).away;
  assert.deepEqual(
    awayPhrase(away),
    { said: "1 machine", asks: "one still holds cells", tone: "trouble" },
    "one machine with cells left and a disk nearly full was said as two on its row",
  );
  assert.equal(worthOf(listedOf(systemTold([both])), []), 1);
  const two = [both, cloudTold("000002", gone)];
  assert.equal(
    awayPhrase(listedOf(systemTold(two)).away).asks,
    "one still holds cells · one disk nearly full",
    "a look on another machine went unsaid beside the one that holds cells",
  );
  assert.equal(worthOf(listedOf(systemTold(two)), []), 2);
});

it("counts among those that ask a machine whose look is neither worth a look nor trouble", () => {
  const torn = cloudTold("000001", {
    cells: [1, 0],
    health: "not read",
    side: ["booted 2 hours ago after a firmware error"],
  });
  const { work } = listedOf(systemTold([torn]));
  assert.deepEqual(
    workPhrase(work),
    { said: "1 machine", asks: "one worth a look", tone: "look" },
    "the tab counted a look its row didn't say, for want of a tone that asks",
  );
  assert.equal(worthOf(listedOf(systemTold([torn])), []), 1);
});

it("sums the most cells a row's machines could hold only where every one declares its most", () => {
  const declaring = (digits: string, most: number | null) =>
    cloudTold(digits, { figures: { ...cloudFigures(), cells_at_most: most } });
  const all = listedOf(systemTold([declaring("000001", 8), declaring("000002", 12)])).idle;
  assert.equal(mostAmong(all), 20);
  const some = listedOf(systemTold([declaring("000001", 8), declaring("000002", null)])).idle;
  assert.equal(mostAmong(some), undefined, "a machine that takes any number was given a most");
  assert.equal(mostAmong([]), undefined, "no machines could hold none");
});

it("says a machine not told his own by its last digits, as the cloud's go", () => {
  const stopped = (figures: object) =>
    listedOf(systemTold([cloudTold("300042", { reached: false, stopped: true, figures })])).stopped;
  assert.equal(stoppedSaid(stopped({ lent: null })).names, "\u2026300042");
  assert.equal(stoppedSaid(stopped({ lent: false })).names, "nest-cloud-k4t9wq-1796300042");
  const plain = listedOf(
    systemTold([machineTold("wren", { reached: false, stopped: true, figures: { lent: null } })]),
  ).stopped;
  assert.equal(stoppedSaid(plain).names, "wren", "a name with no digits to go by was cut");
});

it("names those stopped on purpose in one sentence, nine by name and the rest counted", () => {
  const stopped = (count: number) =>
    listedOf(
      systemTold([
        machineTold("kite", { reached: false, stopped: true }),
        ...Array.from({ length: count - 1 }, (_, at) =>
          cloudTold(String(at).padStart(6, "0"), { reached: false, stopped: true }),
        ),
      ]),
    ).stopped;
  assert.deepEqual(stoppedSaid(stopped(1)), { count: "One machine stopped", names: "kite" });
  assert.deepEqual(stoppedSaid(stopped(2)), {
    count: "Two machines stopped",
    names: "kite and \u2026000000",
  });
  assert.equal(
    stoppedSaid(stopped(3)).names,
    "kite, \u2026000000 and \u2026000001",
    "three stopped weren't named with a comma and an and",
  );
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

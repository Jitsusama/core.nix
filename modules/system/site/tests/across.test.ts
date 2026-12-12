// The words of the parts across the machines, the mycelium, the network, the code and the
// builders: what each says and its one figure, a part not read, not told yet or read from a
// kept answer, which of them the last row names as asking, and what the tab counts as worth a
// look.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { listedOf } from "../outline.ts";
import { acrossOf, acrossPhrase, machinesKept, tabOf, worthOf } from "../rows.ts";
import { cloudTold, fleetTold, machineTold, partTold, systemTold } from "./told.ts";

const PARTS = [
  partTold("mycelium", {
    health: "watch",
    side: ["4 sessions say they run with their processes gone"],
  }),
  partTold("network", {
    health: "watch",
    holds: "12 devices",
    side: ["the attic's radio is busy 53% of the time", "and 3 more worth a look"],
  }),
  partTold("code", { holds: "5 repositories with 40 trees" }),
];
const HERON = {
  key: "builder:heron",
  kind: "builder",
  name: "heron",
  health: "good",
  says: "answers and takes 4 builds at once",
  side: [],
};

it("says each part across the machines: what asks in it, and its one figure", () => {
  const code = { repositories: 5, checkouts: 6, trees: 40, behind: 2, changes: 3 };
  const kestrel = machineTold("kestrel", { cells: [6, 12], ties: { code } });
  const system = systemTold([kestrel, cloudTold("000001", { cells: [2, 1] })], {
    parts: PARTS,
    builders: [HERON],
  });
  assert.deepEqual(acrossOf(system), [
    {
      part: "mycelium",
      name: "Mycelium",
      tone: "look",
      says: "4 sessions say they run with their processes gone",
      figure: "21 cells",
    },
    {
      part: "network",
      name: "Network",
      tone: "look",
      says: "the attic's radio is busy 53% of the time, and 3 more",
      figure: "12 devices",
    },
    {
      part: "code",
      name: "Code",
      tone: "well",
      says: "nothing in it is worth a look",
      figure: "40 trees",
    },
    {
      part: "builders",
      name: "Builders",
      tone: "well",
      says: "heron answers and takes 4 builds at once",
      figure: "1",
    },
  ]);
  assert.deepEqual(acrossPhrase(acrossOf(system)), {
    said: "",
    asks: "the mycelium and the network",
    tone: "look",
  });
});

it("says a part that wasn't read, one read from a kept answer, and a builder in trouble", () => {
  const kept = "as read at 00:19; just now repos --json gave no answer in 20 s";
  const gull = {
    ...HERON,
    key: "builder:gull",
    name: "gull",
    health: "bad",
    says: "isn't answering",
  };
  const system = systemTold([machineTold("kestrel")], {
    parts: [
      partTold("mycelium", { health: "not read", says: "mycelium health gave no answer in 20 s" }),
      partTold("code", { side: [kept] }),
    ],
    builders: [HERON, gull],
  });
  const rows = acrossOf(system);
  assert.deepEqual(
    rows.map((row) => [row.part, row.tone, row.says]),
    [
      ["mycelium", "unread", "not read: mycelium health gave no answer in 20 s"],
      ["network", "unread", "not read yet"],
      ["code", "well", `nothing in it is worth a look; ${kept}`],
      ["builders", "trouble", "gull isn't answering, and 1 more"],
    ],
    "the network, which wasn't told, is said not read",
  );
  assert.deepEqual(acrossPhrase(rows), {
    said: "the network not read yet",
    asks: "the mycelium and the builders",
    tone: "trouble",
  });
  assert.deepEqual(acrossPhrase(rows.slice(2, 3)), {
    said: "nothing in them is worth a look",
    asks: "",
    tone: "well",
  });
});

it("says nothing is worth a look only once every part has told", () => {
  const untold = systemTold([machineTold("kestrel")]);
  assert.deepEqual(
    acrossPhrase(acrossOf(untold)),
    { said: "the mycelium, the network and your code not read yet", asks: "", tone: "unread" },
    "parts whose records haven't come were said to hold nothing worth a look",
  );
  assert.equal(
    worthOf(listedOf(untold), acrossOf(untold)),
    0,
    "a part not told yet was counted as a look, which no row says",
  );
  const some = systemTold([machineTold("kestrel")], { parts: [PARTS[2] as object] });
  assert.deepEqual(acrossPhrase(acrossOf(some)), {
    said: "the mycelium and the network not read yet",
    asks: "",
    tone: "unread",
  });
  const asking = systemTold([machineTold("kestrel")], { parts: [PARTS[0] as object] });
  assert.deepEqual(acrossPhrase(acrossOf(asking)), {
    said: "the network and your code not read yet",
    asks: "the mycelium",
    tone: "look",
  });
});

it("counts in the tab what is worth a look: machines, cells left out of reach, and parts", () => {
  const system = systemTold(fleetTold(), { parts: PARTS });
  assert.equal(worthOf(listedOf(system), acrossOf(system)), 9, "one disk, six stranded, two parts");
  assert.equal(tabOf(9), "Your Machines: 9 worth a look");
  assert.equal(tabOf(0), "Your Machines");
});

it("counts what one out of reach or stopped still carries, each machine once", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const full = { health: "bad", side: ["out of reach", "nearly full disk, 3 GB free"] };
  const system = systemTold([
    machineTold("kestrel"),
    machineTold("wren", { ...gone, side: ["out of reach", "on battery at 9%"] }),
    machineTold("gull", { ...gone, cells: [1, 0] }),
    machineTold("tern", gone),
    cloudTold("000001", { ...gone, ...full }),
    cloudTold("000002", { ...gone, ...full, cells: [2, 0] }),
    cloudTold("000003", gone),
    cloudTold("000004", { reached: false, stopped: true, ...full, side: [full.side[1] ?? ""] }),
    cloudTold("000005", { reached: false, stopped: true }),
  ]);
  assert.equal(
    worthOf(listedOf(system), acrossOf(system)),
    5,
    "wren's battery, gull's cell, a disk out of reach, one with cells too, and one stopped",
  );
});

it("says the machines were read from a kept answer, which is no look", () => {
  const kept = "as read at 00:19; just now mycelium machines gave no answer in 20 s";
  const system = systemTold([machineTold("kestrel")]);
  const [machines] = system.parts;
  assert.ok(machines, "the machines part is told");
  assert.equal(machinesKept(system), "");
  const stale = { ...system, parts: [{ ...machines, side: ["kestrel on battery at 9%", kept] }] };
  assert.equal(machinesKept(stale), `Machines ${kept}.`);
});

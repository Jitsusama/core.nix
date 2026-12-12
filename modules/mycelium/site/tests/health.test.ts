// How things stand, as the page says it: how full a context is, a verdict
// for a machine with the words saying why, and the balance's shares and
// flags. The words are written out whole, so an edit to any of them shows
// here. Times are in the reader's own zone, with no offset.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Flag, MachineFacts } from "../health.ts";
import {
  contextWords,
  flagNames,
  flagWords,
  heldFlags,
  loadWords,
  machineFacts,
  machineHealth,
  machineTrouble,
  shareWords,
} from "../health.ts";
import type { Cell } from "../words.ts";
import { cell } from "./cell.ts";

const AT = "2026-11-19T10:00:00";
const GIB = 2 ** 30;

/** A cell whose context holds `used` tokens of 200,000. */
const filled = (address: string, used: number): Cell =>
  cell(address, { usage: { context: { used, limit: 200_000 } } });

/** A ready machine saying nothing more, but for what `more` says. */
const machine = (more: Partial<MachineFacts> = {}): MachineFacts => ({
  name: "kestrel",
  state: "ready",
  ...more,
});

it("says how full a context is, by the thousand and the million", () => {
  const said = [
    contextWords(filled("A", 150_000)),
    contextWords(cell("A", { usage: { context: { used: 500_000, limit: 1_000_000 } } })),
    contextWords(cell("A", { usage: { context: { used: 300_000, limit: 1_500_000 } } })),
    contextWords(cell("A", { usage: { context: { used: 10 } } })),
    contextWords(cell("A")),
  ];
  assert.deepEqual(
    said,
    ["context 75% of 200k", "context 50% of 1M", "context 20% of 1.5M", "", ""],
    "a context with no limit should say nothing",
  );
});

it("says a ready machine with nothing to tell is well", () => {
  assert.deepEqual(
    machineHealth(machine(), AT),
    { v: 0, words: "nothing said" },
    "a machine saying nothing should be well",
  );
});

it("tends a machine that isn't ready, runs short, is nearly out of charge or disk", () => {
  const said = [
    machineHealth(machine({ state: "lost" }), AT),
    machineHealth(machine({ over: ["memory", "disk"] }), AT),
    machineHealth(machine({ power: { on_battery: true, charge: 15 } }), AT),
    machineHealth(machine({ power: { on_battery: true, charge: 60 } }), AT),
    machineHealth(machine({ power: { on_battery: false, charge: 15 } }), AT),
    machineHealth(machine({ power: { on_battery: true, charge: 0 } }), AT),
    machineHealth(machine({ power: { on_battery: true, charge: 19 } }), AT),
    machineHealth(machine({ power: { on_battery: true, charge: 20 } }), AT),
    machineHealth(machine({ disk: 100 * GIB, disk_free: 9 * GIB, disk_band: "nearly-full" }), AT),
    machineHealth(
      machine({ disk: 100 * GIB, disk_free: 2 * GIB, disk_band: "critically-full" }),
      AT,
    ),
  ];
  assert.deepEqual(
    said,
    [
      { v: 2, words: "lost" },
      { v: 2, words: "memory and disk short" },
      { v: 2, words: "on battery, 15%" },
      { v: 0, words: "on battery, 60%" },
      { v: 0, words: "nothing said" },
      { v: 2, words: "on battery, 0%" },
      { v: 2, words: "on battery, 19%" },
      { v: 0, words: "on battery, 20%" },
      { v: 2, words: "9\u00a0GiB of 100\u00a0GiB disk free, nearly full" },
      { v: 2, words: "2\u00a0GiB of 100\u00a0GiB disk free, critically full" },
    ],
    "a machine on the mains should say nothing of its charge, and under 20% on battery tend",
  );
});

it("says why a machine wants tending in a few words, and nothing of one that doesn't", () => {
  assert.deepEqual(
    [
      machineTrouble(machine()),
      machineTrouble(machine({ state: "unreachable" })),
      machineTrouble(machine({ state: "" })),
      machineTrouble(machine({ over: ["cpu", "memory"] })),
      machineTrouble(machine({ power: { on_battery: true, charge: 12 } })),
      machineTrouble(machine({ power: { on_battery: false, charge: 12 } })),
      machineTrouble(machine({ disk_band: "critically-full" })),
      machineTrouble(machine({ disk_band: "filling", pressure: { cpu: 99, memory: 99, io: 9 } })),
    ],
    [
      [],
      ["unreachable"],
      ["not ready"],
      ["cpu and memory short"],
      ["battery at 12%"],
      [],
      ["disk critically full"],
      [],
    ],
    "pressure and a filling disk are worth a look, and no trouble",
  );
});

it("watches a machine under pressure or near its lease's end, and says a filling disk", () => {
  const said = [
    machineHealth(machine({ pressure: { cpu: 90.4, memory: 10, io: 0.2 } }), AT),
    machineHealth(machine({ pressure: { cpu: 10, memory: 85, io: 3 } }), AT),
    machineHealth(machine({ disk: 100 * GIB, disk_free: 50 * GIB, disk_band: "filling" }), AT),
    machineHealth(machine({ leaves_at: "2026-11-19T10:20:00" }), AT),
    machineHealth(machine({ declared: { leaves_at: "2026-11-19T12:00:00" } }), AT),
    machineHealth(machine({ leaves_at: "2026-11-19T10:29:00" }), AT),
    machineHealth(machine({ leaves_at: "2026-11-19T10:30:00" }), AT),
    machineHealth(machine({ leaves_at: "2026-11-19T09:00:00" }), AT),
  ];
  assert.deepEqual(
    said,
    [
      { v: 1, words: "cpu 90%, memory 10%, io 0%" },
      { v: 1, words: "cpu 10%, memory 85%, io 3%" },
      { v: 0, words: "50\u00a0GiB of 100\u00a0GiB disk free, filling" },
      { v: 1, words: "20\u00a0min left, until 10:20" },
      { v: 0, words: "2\u00a0h left, until 12:00" },
      { v: 1, words: "29\u00a0min left, until 10:29" },
      { v: 0, words: "30\u00a0min left, until 10:30" },
      { v: 1, words: "its time is up" },
    ],
    "a filling disk or a lease with half an hour or more left should be well, one past watched",
  );
});

it("says what leads first, then each fact in its order", () => {
  const x = machine({
    state: "draining",
    pressure: { cpu: 20, memory: 30, io: 1 },
    over: ["memory"],
    available: 8 * GIB,
    disk: 200 * GIB,
    disk_free: 120 * GIB,
    power: { on_battery: true, charge: 50 },
    leaves_at: "2026-11-19T12:00:00",
  });
  assert.deepEqual(
    machineHealth(x, AT, ["3 cells"]),
    {
      v: 2,
      words:
        "3 cells; draining; cpu 20%, memory 30%, io 1%; memory short; 8\u00a0GiB memory free; " +
        "120\u00a0GiB of 200\u00a0GiB disk free; on battery, 50%; 2\u00a0h left, until 12:00",
    },
    "the lead should come first and each fact after it",
  );
});

// A machine's row in the outline says only why it wants tending; the rest is its facts,
// shown once it is open, each one a thing a line may break before and never inside.
it("says a machine's facts each alone, in their order, and none of one that says nothing", () => {
  const x = machine({
    state: "unreachable",
    pressure: { cpu: 0, memory: 0, io: 0 },
    available: 366 * GIB,
    disk: 492 * GIB,
    disk_free: 310 * GIB,
  });
  assert.deepEqual(machineFacts(x, AT), [
    "unreachable",
    "cpu 0%, memory 0%, io 0%",
    "366\u00a0GiB memory free",
    "310\u00a0GiB of 492\u00a0GiB disk free",
  ]);
  assert.deepEqual(machineFacts(machine(), AT), [], "a machine saying nothing has none");
  assert.equal(
    machineHealth(x, AT, ["1 cell"]).words,
    ["1 cell", ...machineFacts(x, AT)].join("; "),
    "its health is those facts after what leads",
  );
});

it("says a machine's nothing left as none, not as nothing said", () => {
  const x = machine({ available: 0, disk: 100 * GIB, disk_free: 0 });
  assert.deepEqual(
    machineHealth(x, AT),
    { v: 0, words: "0\u00a0GiB memory free; 0\u00a0GiB of 100\u00a0GiB disk free" },
    "no memory or disk free should still be said",
  );
});

it("takes only the facts a peer's node said in their shape", () => {
  const said = [
    machineHealth(machine({ pressure: { cpu: 99 } }), AT),
    machineHealth(machine({ pressure: "high" }), AT),
    machineHealth(machine({ over: "disk" }), AT),
    machineHealth(machine({ over: ["disk", 3] }), AT),
  ];
  assert.deepEqual(
    said,
    [
      { v: 0, words: "nothing said" },
      { v: 0, words: "nothing said" },
      { v: 0, words: "nothing said" },
      { v: 2, words: "disk short" },
    ],
    "a pressure missing a share, or what it runs short of not as names, should say nothing",
  );
});

it("says a machine's share as the balance reads it", () => {
  const said = [
    shareWords({ load: 0.62, room: true, busy: 3, idle: 1, busy_per_core: 0.375 }),
    shareWords({ load: 1.2, over: true, room: true }),
    shareWords({ busy: 1 }),
    loadWords("high"),
  ];
  assert.deepEqual(
    said,
    [
      "62% loaded, with room for more; 3 cells busy and 1 idle, 0.38 busy a core",
      "120% loaded, over its limits",
      "with no room for more; 1 cell busy and 0 idle",
      "",
    ],
    "a share should say its load, how it stands and its cells",
  );
});

it("keeps only the balance's flags that say what they are", () => {
  const held = heldFlags({ held: [{ flag: "stale", machine: "tern" }, null, { flag: 3 }, "hot"] });
  assert.deepEqual(held, [{ flag: "stale", machine: "tern" }], "a flag should name itself");
  assert.deepEqual(
    [heldFlags(null), heldFlags({ held: "stale" }), heldFlags("held")],
    [[], [], []],
    "a balance holding no list should hold no flags",
  );
  assert.deepEqual(
    flagNames({ flag: "hot_while_cool", hot: "tern", cool: "skiff" }),
    ["tern", "skiff"],
    "a flag should name the machines it says",
  );
});

it("says each flag as `mycelium balance` says it, and a machine's own as it", () => {
  const hot: Flag = { flag: "hot_while_cool", hot: "tern", cool: "skiff" };
  const said = [
    flagWords(hot),
    flagWords(hot, "tern"),
    flagWords(hot, "skiff"),
    flagWords({ flag: "stranded", machine: "tern", spent: "memory" }),
    flagWords({ flag: "stranded", machine: "tern", spent: "cpu" }, "tern"),
    flagWords({ flag: "stale", machine: "tern" }),
    flagWords({ flag: "imbalanced" }),
    flagWords({ flag: "too_many_moves" }),
  ];
  assert.deepEqual(
    said,
    [
      "tern is over while skiff has room, so new work should go to skiff",
      "it is over while skiff has room, so new work should go to skiff",
      "tern is over while this has room, so new work should come here",
      "tern's memory is nearly all used while its processors idle",
      "its processors are spent while half its memory or more is free",
      "tern's facts are too old to place by",
      "the machines' loads are uneven, so new work leans to the least loaded",
      "too many moves",
    ],
    "a flag the page doesn't know should be said by its own name",
  );
});

// The same cells as an outline: a row for each that needs him or is stuck,
// a row for a machine or builder in trouble or that a link names, the rest
// folded by how they stand, and, last, two closed rows the map never draws:
// the realm's balance and what was spent today, each opening in place in the
// words the page has always said them in.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now } from "../model.ts";
import { BALANCE, flat, found, type Line, outlineOf, type Shown, SPEND } from "../outline.ts";
import { webOf } from "../web.ts";
import { cell } from "./cell.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** What the reader has made of the outline: nothing, but for what `more` says. */
const shown = (more: Partial<Shown> = {}): Shown => ({
  path: [],
  unfolded: new Set(),
  query: "",
  named: null,
  ...more,
});

/** The outline of the realm with `more`, as `made` of it. */
const outline = (made: Partial<Shown> = {}, more: Partial<Now> = {}): Line[] => {
  const now = { ...drawn.now, ...more };
  const read = webOf(now);
  assert.ok(read);
  return outlineOf(now, read, shown(made));
};

const ids = (lines: readonly Line[]): string[] => lines.map((each) => each.id);

/** What the rows that count say, whatever the realm's counts come to. */
const MORE_CELLS = /^And \d+ more cells$/u;
const MORE_NAMED = /^And \d+ more cells named like it$/u;
const READ_AT = /^as the balance service read it at \d\d:\d\d$/u;

it("opens on what needs him, then what is stuck, then the rest folded, then the two closed rows", () => {
  const lines = outline();
  assert.deepEqual(ids(lines), [
    // Each kind the busiest first: the realm names them in that order.
    ...drawn.asks.map((id) => `c:${id}`),
    ...drawn.stuck.map((id) => `c:${id}`),
    "f:moving",
    "f:quiet",
    "f:receptor",
    BALANCE,
    SPEND,
  ]);
  const [first] = lines;
  assert.deepEqual(
    [first?.name, first?.says, first?.tone, first?.when, first?.open],
    ["Mend The Sails", "asks to merge the sail patch", "asks", "14m", false],
  );
  assert.equal(lines[3]?.tone, "alert", "a stuck cell's words tell of trouble");
});

it("says how many cells each fold stands for, and lists none until it is opened", () => {
  const folds = outline().filter((each) => each.kind === "fold");
  const counts = folds.map((each) => Number.parseInt(each.says, 10));
  assert.deepEqual(
    folds.map((each) => [each.name, each.open, each.kids.length]),
    [
      ["At work", false, 0],
      ["Waiting", false, 0],
      ["Receptors", false, 0],
    ],
  );
  assert.equal(counts[0] + counts[1] + 5, 243, "every cell is in a fold or needs him or is stuck");
  assert.equal(folds[2]?.says, "4 cells");
});

it("opens a fold to rows at its own level, the busiest first, twelve and then the rest", () => {
  const lines = outline({ unfolded: new Set(["f:moving"]) });
  const at = ids(lines).indexOf("f:moving");
  const rows = lines.slice(at + 1, at + 14);
  assert.ok(rows.slice(0, 12).every((each) => each.kind === "cell" && each.small));
  assert.deepEqual(
    [rows[12]?.id, rows[12]?.kind, rows[12]?.open],
    ["more:f:moving", "fold", false],
  );
  assert.match(rows[12]?.name ?? "", MORE_CELLS);
  assert.equal(lines[at + 14]?.id, "f:quiet", "the fold after it follows the one more row");
});

it("keeps the row for the rest where it is once opened, the rest after it at its level", () => {
  const shut = outline({ unfolded: new Set(["f:moving"]) });
  const all = outline({ unfolded: new Set(["f:moving", "more:f:moving"]) });
  const at = ids(all).indexOf("f:moving");
  const more = all[at + 13];
  assert.deepEqual(
    [more?.id, more?.kind, more?.open, more?.name],
    ["more:f:moving", "fold", true, shut[at + 13]?.name],
    "the row stays the thirteenth, saying what it did, so the cursor that opened it stays on it",
  );
  const until = ids(all).indexOf("f:quiet");
  const held = Number.parseInt(all[at]?.says ?? "", 10);
  assert.equal(until - at - 2, held, "every one of the fold's cells, and the one row among them");
  assert.ok(
    all.slice(at + 14, until).every((each) => each.kind === "cell" && each.small),
    "the rest follow it at the fold's own level",
  );
});

it("draws a machine only while it is in trouble or a link names it, opened to its cells", () => {
  assert.equal(
    outline().some((each) => each.kind === "machine"),
    false,
  );
  const troubled = {
    machines: [
      { name: "kestrel", state: "ready" },
      { name: "osprey", state: "off" },
    ],
  };
  const [row] = outline({}, troubled).filter((each) => each.kind === "machine");
  assert.deepEqual(
    [row?.id, row?.name, row?.code, row?.says, row?.tone, row?.open],
    ["m:osprey", "osprey", true, "81 cells; off", "alert", false],
  );
  const named = outline({ named: "m:kestrel", path: ["m:kestrel"] });
  const kestrel = named.find((each) => each.id === "m:kestrel");
  assert.deepEqual([kestrel?.says, kestrel?.tone, kestrel?.open], ["166 cells; well", "", true]);
  assert.equal(kestrel?.kids.length, 13, "twelve of its cells, and one more row for the rest");
  assert.ok(kestrel?.kids[0]?.id.startsWith("m:kestrel/c:"), "its cells' rows are its own");
  assert.equal(kestrel?.kids[0]?.tone, "asks", "the worst first");
});

// A real machine's health is a sentence of figures. Beside its name it wrapped to two lines in
// every row; a row says the count and the trouble, and the figures wait for the row to open.
it("says of a machine only how many cells it holds and why it wants tending, the rest its facts", () => {
  const gib = 2 ** 30;
  const machines = [
    { name: "kestrel", state: "ready" },
    {
      name: "osprey",
      state: "unreachable",
      pressure: { cpu: 0, memory: 0, io: 0 },
      over: ["cpu"],
      available: 366 * gib,
      disk: 492 * gib,
      disk_free: 310 * gib,
    },
  ];
  const [row] = outline({}, { machines }).filter((each) => each.kind === "machine");
  assert.deepEqual(
    [row?.says, row?.tone, row?.facts],
    [
      "81 cells; unreachable; cpu short",
      "alert",
      [
        "unreachable",
        "cpu 0%, memory 0%, io 0%",
        "cpu short",
        "366\u00a0GiB memory free",
        "310\u00a0GiB of 492\u00a0GiB disk free",
      ],
    ],
  );
  const well = outline({ named: "m:kestrel" }).find((each) => each.id === "m:kestrel");
  assert.deepEqual([well?.says, well?.facts], ["166 cells; well", []], "one that is well says so");
});

it("draws a builder only while it didn't answer or a link names it, saying how it stands", () => {
  const builders = [
    { name: "tern", state: "not answering", systems: [], jobs: 16, lent: true, said: "timed out" },
    { name: "gull", state: "answering", systems: [], jobs: 2, lent: false, said: null },
  ];
  const rows = outline({ named: "b:gull" }, { builders }).filter((each) => each.kind === "builder");
  assert.deepEqual(
    rows.map((each) => [each.id, each.says, each.tone, each.facts]),
    [
      [
        "b:tern",
        "a builder, lent, not answering, 16 builds at once",
        "alert",
        ["It didn't answer when last reached: timed out."],
      ],
      [
        "b:gull",
        "a builder, answering, 2 builds at once",
        "",
        ["It answered when last reached, so it takes builds."],
      ],
    ],
  );
});

it("ends on the balance, closed: not read where no service reads it", () => {
  const row = outline().at(-2);
  assert.deepEqual(
    [row?.id, row?.name, row?.says, row?.open, row?.kids, row?.facts],
    [
      BALANCE,
      "Balance",
      "not read",
      false,
      [],
      ["The balance service has given no reading in the last three minutes."],
    ],
  );
});

const share = (load: number, more: object = {}) => ({
  busy: 40,
  idle: 120,
  busy_per_core: 2.5,
  load,
  over: false,
  room: true,
  ...more,
});
const machines = [
  { name: "kestrel", state: "ready", share: share(0.4) },
  {
    name: "osprey",
    state: "ready",
    share: share(1.1, { busy: 30, idle: 53, busy_per_core: 5, over: true, room: false }),
  },
];
const balance = { measures: "", at: "2026-12-12T00:11:00Z", imbalance: 0.4, held: [] as unknown[] };

it("says the balance even, or what it holds wrong, in the words mycelium balance says it in", () => {
  const even = outline({}, { machines, balance }).at(-2);
  assert.deepEqual([even?.says, even?.tone], ["even", ""]);
  const held = { ...balance, held: [{ flag: "hot_while_cool", hot: "osprey", cool: "kestrel" }] };
  const uneven = outline({}, { machines, balance: held }).at(-2);
  assert.deepEqual(
    [uneven?.says, uneven?.tone],
    ["osprey is over while kestrel has room, so new work should go to kestrel", "alert"],
  );
});

it("opens the balance in place to each machine's share of the work", () => {
  const held = { ...balance, held: [{ flag: "hot_while_cool", hot: "osprey", cool: "kestrel" }] };
  const row = outline({ path: [BALANCE] }, { machines, balance: held }).at(-2);
  assert.equal(row?.open, true);
  assert.deepEqual(
    row?.kids.map((each) => [each.id, each.kind, each.name, each.code, each.says, each.open]),
    [
      [
        "balance/m:kestrel",
        "share",
        "kestrel",
        true,
        "40% loaded, with room for more; 40 cells busy and 120 idle, 2.5 busy a core; osprey is over while this has room, so new work should come here",
        null,
      ],
      [
        "balance/m:osprey",
        "share",
        "osprey",
        true,
        "110% loaded, over its limits; 30 cells busy and 53 idle, 5 busy a core; it is over while kestrel has room, so new work should go to kestrel",
        null,
      ],
    ],
  );
  assert.equal(row?.facts[0], "loads kestrel 40%, osprey 110%");
  assert.match(row?.facts[1] ?? "", READ_AT);
});

it("ends on what was spent today, closed, the sessions' own sum at list prices", () => {
  const row = outline().at(-1);
  assert.deepEqual(
    [row?.id, row?.name, row?.says, row?.open, row?.kids],
    [SPEND, "Spent today", "$292 at list prices", false, []],
  );
  const unsaid = outline({}, { cells: [{ name: "A", type: "session" }], ties: [] }).at(-1);
  assert.equal(unsaid?.says, "not said", "cells that say nothing of their spend say no sum");
});

it("opens what was spent in place to the ten that spent most, each opening as a cell does", () => {
  const row = outline({ path: [SPEND] }).at(-1);
  assert.equal(row?.kids.length, 10);
  const [first] = row?.kids ?? [];
  assert.deepEqual(
    [
      first?.kind,
      first?.says,
      first?.tone,
      first?.when,
      first?.open,
      first?.id.startsWith("spend/c:"),
    ],
    ["cell", "$1.20, 12 turns", "", "", false, true],
  );
  assert.deepEqual(row?.facts, [
    "233 more cells spent $280 at list prices between them.",
    "Since midnight, at the list price of each call, as the sessions count it; the bill may differ.",
  ]);
  const inside = outline({ path: [SPEND, first?.id ?? ""] }).at(-1);
  assert.equal(inside?.kids[0]?.open, true, "a cell inside it opens in place");
});

it("narrows to the cells named like what is being found, the worst first", () => {
  const lines = outline({ query: " the s" });
  assert.ok(lines.length >= 4 && lines.every((each) => each.kind === "cell"));
  assert.equal(lines[0]?.name, "Mend The Sails");
  assert.ok(lines.every((each) => each.name.toLowerCase().includes("the s")));
  assert.equal(outline({ query: "c00041" })[0]?.name, "Mend The Sails", "or by its address whole");
  const many = outline({ query: "hand" });
  assert.equal(many.length, 41, "forty, and a line counting the rest");
  assert.match(many.at(-1)?.name ?? "", MORE_NAMED);
  assert.equal(found(cell("TERN02", { short: "Mend The Sails" }), "TERN"), false);
});

it("reads the rows as the eye does, each with those it holds after it", () => {
  const lines = outline({ path: [SPEND] });
  assert.deepEqual(
    flat(lines)
      .slice(-11)
      .map((each) => each.id)[0],
    SPEND,
  );
});

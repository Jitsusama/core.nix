// The same cells as an outline: a row for each that needs him or is stuck,
// a row for a machine or builder in trouble or that a link names, the rest
// folded by how they stand, each fold holding a mark for every cell it
// stands for, and, last, two closed rows the map never draws: the realm's
// balance and what was spent today, each opening in place in the words the
// page has always said them in. Of an earlier moment of the day it lists
// who was there then, and nothing the node keeps of now alone.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now } from "../model.ts";
import { cellsOf } from "../cells.ts";
import { BALANCE, flat, found, type Line, outlineOf, type Shown, SPEND } from "../outline.ts";
import { pastOf } from "../past.ts";
import { SPAN_MS, spansOf } from "../talked.ts";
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
  picked: null,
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
const READ_AT = /^read at \d\d:\d\d$/u;
/** What a mark of a cell at work says to a screen reader, on the map and on its fold's line. */
const SAID_AT_WORK = /^.+, at work, talks with \d+ cells?$/u;
/** How many rows a fold lists before one more row counts the rest (outline.ts's LISTED). */
const LISTED_BEFORE = 12;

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
    [row?.id, row?.name, row?.says, row?.open, row?.kids, row?.figure, row?.facts],
    [
      BALANCE,
      "Balance",
      "not read",
      false,
      [],
      null,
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

it("says the balance closed in one short sentence: even, or what is uneven in the fewest words", () => {
  const even = outline({}, { machines, balance }).at(-2);
  assert.deepEqual([even?.says, even?.tone, even?.figure], ["even", "", null]);
  const held = {
    ...balance,
    held: [
      { flag: "hot_while_cool", hot: "osprey", cool: "kestrel" },
      { flag: "stale", machine: "kestrel" },
    ],
  };
  const uneven = outline({}, { machines, balance: held }).at(-2);
  assert.deepEqual(
    [uneven?.says, uneven?.tone, uneven?.figure],
    ["1 machine over its share, 1 stale", "alert", null],
    "never the flags joined, and no figure until it is opened",
  );
});

it("opens the balance in place to a figure of each machine's load, and to no row", () => {
  const held = { ...balance, held: [{ flag: "hot_while_cool", hot: "osprey", cool: "kestrel" }] };
  const row = outline({ path: [BALANCE] }, { machines, balance: held }).at(-2);
  assert.deepEqual([row?.open, row?.says, row?.kids], [true, "1 machine over its share", []]);
  assert.deepEqual(
    row?.figure?.loads.map((each) => [each.name, each.percent, each.busy, each.over, each.held]),
    [
      ["osprey", 110, 30, true, ["over while kestrel has room"]],
      ["kestrel", 40, 40, false, []],
    ],
  );
  assert.equal(row?.facts.length, 1, "when it was read is said once, the last of it");
  assert.match(row?.facts[0] ?? "", READ_AT);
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

// He read a fleet's outline where 118 of 122 cells were a number behind a chevron. A fold
// holds a mark for each cell it stands for, which its line draws as the map draws them.
it("holds a mark for each cell a fold stands for, in its order, said as on the map", () => {
  const all = outline({ unfolded: new Set(["f:moving", "more:f:moving"]) });
  const at = ids(all).indexOf("f:moving");
  const marks = all[at]?.marks;
  assert.ok(marks, "the fold holds no marks");
  const listed = all
    .slice(at + 1, ids(all).indexOf("f:quiet"))
    .filter((each) => each.kind === "cell");
  assert.deepEqual(
    marks.map((each) => each.cell),
    listed.map((each) => each.cell),
    "a mark a cell, the busiest first, the rest of a long list among them",
  );
  assert.equal(marks.length, Number.parseInt(all[at]?.says ?? "", 10), "as many as it counts");
  const [first] = marks;
  assert.deepEqual([first?.name, first?.drawn, first?.tone], [listed[0]?.name, "moving", ""]);
  assert.match(first?.says ?? "", SAID_AT_WORK, "named as its mark is");
  const others = outline().filter((each) => each.kind !== "fold");
  assert.ok(
    others.every((each) => each.marks.length === 0),
    "no other row stands for cells",
  );
});

// A machine's whole name in the mono was the heaviest thing in a list. A cell that asks
// nothing says the machine it is on, which its row cuts to its end, and what it says is
// kept for a screen reader: its mark and the fold it is listed in draw how it stands.
it("says of a cell that asks nothing its machine, and of one that asks, what it asks alone", () => {
  const lines = outline({ unfolded: new Set(["f:moving"]) });
  const [asks] = lines;
  assert.deepEqual([asks?.tone, asks?.quiet, asks?.machine], ["asks", false, ""]);
  const quiet = lines[ids(lines).indexOf("f:moving") + 1];
  const on = cellsOf(drawn.now).find((each) => each.address === quiet?.cell)?.machine;
  assert.ok(on, "the realm says which machine each cell is on");
  assert.deepEqual([quiet?.tone, quiet?.quiet, quiet?.machine], ["", true, on]);
  assert.notEqual(quiet?.says, "", "what it says is kept, for a screen reader");
  const kestrel = outline({ named: "m:kestrel", path: ["m:kestrel"] }).find(
    (each) => each.id === "m:kestrel",
  );
  assert.ok(
    kestrel?.kids.every((each) => each.machine === ""),
    "a machine's own cells say no machine again",
  );
  const spent = outline({ path: [SPEND] }).at(-1)?.kids ?? [];
  assert.ok(
    spent.length > 0 && spent.every((each) => !each.quiet && each.machine === ""),
    "what a cell spent is drawn, and takes the place its machine would",
  );
});

// A press on a mark opens its cell where the mark stands: under its fold's line, alone
// while the fold is shut, since a fold opened for one cell would list eleven others.
it("lists the cell a mark was pressed for alone under its fold while that is shut", () => {
  const marks = outline().find((each) => each.id === "f:moving")?.marks;
  assert.ok(marks, "the fold holds no marks, so none can be pressed");
  const far = marks[LISTED_BEFORE + 3]?.cell ?? "";
  const shut = outline({ picked: `c:${far}` });
  const at = ids(shut).indexOf("f:moving");
  assert.deepEqual(
    [shut[at + 1]?.id, shut[at + 1]?.small, shut[at + 2]?.id],
    [`c:${far}`, true, "f:quiet"],
    "its row follows the fold's line at its level, and nothing else of the fold",
  );
  assert.equal(shut[at]?.open, false, "the fold stays shut");
  const open = new Set(["f:moving"]);
  assert.deepEqual(
    ids(outline({ picked: `c:${far}`, unfolded: open })),
    ids(outline({ unfolded: open })),
    "opened, the fold lists it where it stands and nowhere twice",
  );
});

it("says which fold lists a cell, and whether past the rows it lists", async () => {
  // Read as the case runs, so a module that says nowhere fails here and not as this file loads.
  const { foldOf } = await import("../outline.ts");
  assert.equal(typeof foldOf, "function", "the outline says nowhere where a cell is listed");
  const marks = outline().find((each) => each.id === "f:moving")?.marks ?? [];
  const far = marks[LISTED_BEFORE + 3]?.cell ?? "";
  assert.deepEqual(foldOf(web, far), { fold: "f:moving", rest: true }, "past the rows it lists");
  assert.deepEqual(foldOf(web, marks[0]?.cell ?? ""), { fold: "f:moving", rest: false });
  assert.equal(foldOf(web, drawn.asks[0] ?? ""), undefined, "a cell that needs him is in no fold");
});

// An earlier moment of the day (past.ts) is listed as the map draws it: the cells that
// were there, at work where they talked in its ten minutes. Who needs him, a machine in
// trouble, the balance and what was spent the node keeps of now alone.
it("lists an earlier moment by who was there then, and nothing that is of now alone", () => {
  const then = Date.parse(drawn.now.at) - 6 * SPAN_MS;
  const [asks = "", stuck = ""] = [drawn.asks[0], drawn.stuck[0]];
  const spans = spansOf([
    {
      at: new Date(Math.floor(then / SPAN_MS) * SPAN_MS).toISOString(),
      pairs: [
        [asks, stuck, 2, 0, 3],
        ["ENDED9", asks, 1, 1, 2],
      ],
      waits: [],
    },
  ]);
  const troubled = { ...drawn.now, machines: [{ name: "osprey", state: "off" }] };
  const past = pastOf(troubled, { spans, landed: () => null }, then);
  const read = webOf(past);
  assert.ok(read);
  const lines = outlineOf(past, read, shown({ unfolded: new Set(["f:moving"]) }));
  const top = lines.filter((each) => !each.small);
  assert.deepEqual(
    ids(top),
    ["f:moving", "f:quiet", "f:receptor"],
    "it lists more than who was there then, as they stood: something of now",
  );
  const [moving, quiet] = top;
  assert.deepEqual(
    [moving?.says, new Set(moving?.marks.map((mark) => mark.cell))],
    ["2 cells", new Set(["ENDED9", asks])],
    "at work are those that said something in its ten minutes, one ended since among them",
  );
  assert.ok(
    quiet?.marks.some((mark) => mark.cell === stuck),
    "a cell stuck now that only heard then is listed with those that waited",
  );
  const ended = lines.find((each) => each.id === "c:ENDED9");
  assert.deepEqual(
    [ended?.name, ended?.tone, ended?.small],
    ["ENDED9", "", true],
    "a cell ended since is listed by its address, the one word left of it",
  );
});

// A cell out of reach: its machine no longer answers, so nothing is known
// of it until that machine does. The node says it stands `unreachable`,
// with since when and whether it had parked. The page drew such a cell as
// one that waits, which is false: it read as a cell at rest. Here it is
// read as out of reach, drawn by a mark of its own whether it talked or
// not, said in those words and never as waiting or parked, listed in a
// group of its own, and counted once.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { cellsOf } from "../cells.ts";
import type { Frame } from "../layout.ts";
import { openedOf } from "../opened.ts";
import { type Line, outlineOf } from "../outline.ts";
import { hung, outline } from "../rows.ts";
import { cursorAsked, type Scene } from "../scene.ts";
import { described } from "../words.ts";
import { WHOLE } from "../view.ts";
import { type Web, webOf } from "../web.ts";
import { dayClock } from "../when.ts";
import { AT, reading } from "./reading.ts";

/** When the machine of the cells out of reach stopped answering. */
const SINCE = "2026-12-11T21:40:00.000Z";

/** A session's cell as the node prints it, on kestrel, standing as `standing` says. */
const session = (name: string, standing: string, more: Record<string, unknown> = {}) => ({
  name,
  title: name,
  type: "session",
  machine: "kestrel",
  standing,
  ...more,
});

/** A tie between two cells, heard as the reading is taken. */
const tie = (a: string, b: string) => ({
  ends: [a, b] as const,
  at: AT,
  hour: [1, 1],
  today: [2, 2],
  strength: 4,
});

/**
 * A realm of six cells: two out of reach on osprey, which no longer
 * answers, one that ran and talks with a cell, one that had parked and
 * talks with no one; and one each that needs him, works, waits and is
 * parked.
 */
const now = reading({
  cells: [
    session("RAN001", "unreachable", { machine: "osprey", unreachable_since: SINCE }),
    session("PARK01", "unreachable", { machine: "osprey", unreachable_since: SINCE, parked: true }),
    session("ASKS01", "needs-you", { asks: "Which thread?" }),
    session("WORK01", "moving"),
    session("WAIT01", "quiet"),
    session("REST01", "dormant"),
  ],
  machines: [
    { name: "kestrel", state: "ready" },
    { name: "osprey", state: "unreachable" },
  ],
  ties: [tie("RAN001", "WORK01")],
});

/** The web of that realm. */
function web(): Web {
  const drawn = webOf(now);
  assert.ok(drawn);
  return drawn;
}

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 1416, bottom: 165 },
};

/** The outline of that realm, with `path` opened and `unfolded` unfolded. */
function lines(path: readonly string[] = [], unfolded: readonly string[] = []): Line[] {
  const shown = { path, unfolded: new Set(unfolded), query: "", named: null, picked: null };
  return outlineOf(now, web(), shown);
}

it("reads a cell the node says is unreachable as out of reach, never as waiting or parked", () => {
  const standings = Object.fromEntries(cellsOf(now).map((cell) => [cell.address, cell.standing]));
  assert.deepEqual(
    [standings["RAN001"], standings["PARK01"]],
    ["unreached", "unreached"],
    "whether it ran or had parked, it stands out of reach",
  );
  assert.deepEqual(
    [standings["ASKS01"], standings["WORK01"], standings["WAIT01"], standings["REST01"]],
    ["asks", "moving", "quiet", "dormant"],
    "and every other stands as it did",
  );
});

it("draws it by a mark of its own, whether it talks with a cell or with no one", () => {
  const marks = web().marks;
  assert.deepEqual(
    [marks.get("RAN001")?.degree, marks.get("RAN001")?.drawn],
    [1, "unreached"],
    "one that talks keeps its tie, and is drawn out of reach",
  );
  assert.deepEqual(
    [marks.get("PARK01")?.degree, marks.get("PARK01")?.drawn],
    [0, "unreached"],
    "one that talks with no one is no faint mark: nothing is known of it",
  );
  assert.equal(marks.get("WAIT01")?.drawn, "silent", "a cell that waits is drawn as it was");
});

it("says out of reach of it to a screen reader and under its name, in those words", () => {
  const mark = web().marks.get("RAN001");
  assert.ok(mark);
  assert.equal(described(mark), "RAN001, out of reach, talks with 1 cell");
  const scene: Scene = {
    web: web(),
    places: new Map(),
    frame: DESK,
    view: WHOLE,
    open: null,
    cursor: "RAN001",
    found: null,
    settled: true,
  };
  assert.equal(cursorAsked(scene)?.sub, "talks with 1 cell · out of reach");
});

it("says since when once it is opened, and that it had parked, and asks nothing of him", () => {
  const [ran, parked] = [openedOf(web(), "RAN001"), openedOf(web(), "PARK01")];
  const since = `out of reach since ${dayClock(SINCE, AT)}`;
  assert.deepEqual([ran?.tone, ran?.says, ran?.stands], ["", "out of reach", since]);
  assert.equal(parked?.stands, `${since}; it had parked`, "one that had parked says so after");
  assert.ok(ran);
  const markup = hung(ran);
  assert.ok(!markup.includes('class="ask'), "no line under its name: it asks nothing");
  assert.ok(
    markup.includes(`<p class="fact stands"><span class="part">${since}</span></p>`),
    `how it stands is the quiet line over its facts: ${markup}`,
  );
  for (const wrong of ["waiting", "parked, its place kept"]) {
    assert.ok(!markup.includes(wrong), `an opened cell out of reach says "${wrong}"`);
  }
});

it("says out of reach alone where its record bears no mark of since when", () => {
  const bare = reading({ cells: [session("BARE01", "unreachable")], ties: [] });
  const drawn = webOf(bare);
  assert.ok(drawn);
  assert.equal(openedOf(drawn, "BARE01")?.stands, "out of reach");
  const wrong = reading({
    cells: [session("BARE01", "unreachable", { unreachable_since: "no time" })],
    ties: [],
  });
  const again = webOf(wrong);
  assert.ok(again);
  assert.equal(openedOf(again, "BARE01")?.stands, "out of reach", "a mark that is no time");
});

it("lists it in a group of its own, first of the groups, and never among the parked", () => {
  const folds = lines().filter((each) => each.kind === "fold");
  assert.deepEqual(
    folds.map((each) => [each.id, each.name, each.says, each.marks.map((mark) => mark.cell)]),
    [
      ["f:unreached", "Out of reach", "2 cells", ["RAN001", "PARK01"]],
      ["f:moving", "At work", "1 cell", ["WORK01"]],
      ["f:quiet", "Waiting", "1 cell", ["WAIT01"]],
      ["f:dormant", "Parked", "1 cell", ["REST01"]],
    ],
  );
  assert.deepEqual(
    folds[0]?.marks.map((mark) => [mark.drawn, mark.tone, mark.says]),
    [
      ["unreached", "", "RAN001, out of reach, talks with 1 cell"],
      ["unreached", "", "PARK01, out of reach, talks with no one"],
    ],
    "each mark drawn out of reach, in no one's ink, and said so",
  );
});

it("counts every cell once: those that need him and each group come to the cells there are", () => {
  const all = lines();
  const needing = all.filter((each) => each.kind === "cell").length;
  const grouped = all
    .filter((each) => each.kind === "fold")
    .reduce((sum, each) => sum + Number.parseInt(each.says, 10), 0);
  assert.equal(needing + grouped, cellsOf(now).length, "no cell counted twice or dropped");
  const held = all
    .filter((each) => each.kind === "fold")
    .flatMap((each) => each.marks.map((mark) => mark.cell));
  assert.equal(new Set(held).size, held.length, "no cell in two groups");
});

it("opens its group to a line a cell, each saying its machine and what a screen reader hears", () => {
  const rows = lines([], ["f:unreached"]).filter((each) => each.kind === "cell" && each.small);
  assert.deepEqual(
    rows.map((each) => [each.id, each.drawn, each.says, each.quiet, each.machine, each.tone]),
    [
      ["c:RAN001", "unreached", "out of reach", true, "osprey", ""],
      ["c:PARK01", "unreached", "out of reach", true, "osprey", ""],
    ],
  );
});

it("leaves the alert to its machine's row, which counts it and lists it once opened", () => {
  const machine = lines(["m:osprey"]).find((each) => each.id === "m:osprey");
  assert.deepEqual(
    [machine?.says, machine?.tone, machine?.kids.map((each) => [each.id, each.drawn, each.tone])],
    [
      "2 cells; unreachable",
      "alert",
      [
        ["m:osprey/c:RAN001", "unreached", ""],
        ["m:osprey/c:PARK01", "unreached", ""],
      ],
    ],
    "the machine wears the alert once, and its cells none",
  );
});

it("writes its mark as a ring the sheet cuts by shares of its length, on a row and a group", () => {
  const group = lines([], ["f:unreached"]).filter((each) => each.id.includes("unreached"));
  const markup = outline([...group, ...lines([], ["f:unreached"]).filter((each) => each.small)], {
    opened: (cell: string) => openedOf(web(), cell),
    deepest: undefined,
  });
  assert.ok(
    markup.includes('<circle class="cell unreached" cx="8" cy="8" r="4" pathLength="100"/>'),
    `a row's mark is the ring, its length said as 100: ${markup.slice(0, 900)}`,
  );
  assert.ok(!markup.includes('class="ring '), "and no ring of who must act round it");
  assert.ok(
    markup.includes('<a class="unreached" href="#cell=RAN001" tabindex="-1" data-cell="RAN001"'),
    "a group's mark wears how its cell is drawn",
  );
});

// What the map reads of his look list, as the to-do daemon tells it (its
// `look` kind): each look that still waits, under the cell that pointed him
// at it. A look is a session's file, a stranger's words, so these prove one
// is read only whole, one that no longer waits or has lapsed is left out,
// and one that names no quest is no cell's. Then that a cell opens to its
// looks before what it keeps, and the foot counts them and leads to the
// first cell that holds one.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { footOf, footWords, looksWords } from "../foot.ts";
import { looksOf } from "../looks.ts";
import { openedOf } from "../opened.ts";
import { webOf } from "../web.ts";
import { reading } from "./reading.ts";

const AT = Date.parse("2026-12-12T00:12:00Z");

const TWO_LOOKS_AMONG_ITS_PARTS = / · 2 looks wait · /u;
const ANY_LOOK = /look/u;

/** A look as the to-do daemon serves it, `more` over its file's fields. */
function look(id: string, more: Record<string, unknown> = {}) {
  return {
    key: `look:${id}`,
    kind: "look",
    look: {
      v: 1,
      id,
      kind: "pr",
      title: "The Mainsail's Seam Is Mended",
      target: "https://example.test/pulls/7",
      state: "waiting",
      quest: "QEST-20261212-TERN01",
      happened: "The seam holds under a full reef.",
      why: "It tore twice last week.",
      at: "2026-12-12T00:02:00Z",
      ...more,
    },
  };
}

/** A watch told `records` whole. */
function told(records: readonly object[]): Held {
  const held = new Held();
  held.took({ records });
  return held;
}

const SEAM = {
  id: "a1",
  cell: "TERN01",
  title: "The Mainsail's Seam Is Mended",
  says: "The seam holds under a full reef.",
};

it("reads each look that waits: its cell from its quest, its title, what happened", () => {
  assert.deepEqual(looksOf(told([look("a1")]), AT), [SEAM]);
});

it("says why where a look says nothing happened, and nothing where it says neither", () => {
  const read = looksOf(
    told([look("a1", { happened: "  " }), look("b2", { happened: undefined, why: undefined })]),
    AT,
  );
  assert.deepEqual(
    read.map((each) => each.says),
    ["It tore twice last week.", ""],
  );
});

it("takes a quest named bare, or under either prefix, as the cell's address", () => {
  const read = looksOf(
    told([look("a1", { quest: "TERN02" }), look("b2", { quest: "HYPH-20261212-TERN03" })]),
    AT,
  );
  assert.deepEqual(
    read.map((each) => each.cell),
    ["TERN02", "TERN03"],
  );
});

it("leaves out a look that isn't whole, as the daemon and his launcher do", () => {
  const broken = [
    look("a1", { v: 2 }),
    look("b2", { title: "" }),
    look("c3", { target: undefined }),
    look("d4", { kind: 7 }),
    { key: "look:e5", kind: "look", look: "not a file" },
    { key: "look:f6", kind: "look" },
  ];
  assert.deepEqual(looksOf(told(broken), AT), []);
});

it("leaves out a look that no longer waits, or whose time has passed", () => {
  const past = [
    look("a1", { state: "opened" }),
    look("b2", { state: "cleared" }),
    look("c3", { expiresAt: "2026-12-12T00:11:59Z" }),
    look("d4", { expiresAt: AT }),
  ];
  const still = [look("e5", { expiresAt: AT + 1 }), look("f6", { expiresAt: "soon" })];
  assert.deepEqual(
    looksOf(told([...past, ...still]), AT).map((each) => each.id),
    ["e5", "f6"],
  );
});

it("holds a look that names no quest as no cell's, and says none until told", () => {
  assert.deepEqual(
    looksOf(told([look("a1", { quest: undefined })]), AT).map((each) => each.cell),
    [""],
  );
  assert.deepEqual(looksOf(undefined, AT), []);
});

/** A web of two cells, the first pointing him at `looks`. */
function pointing(looks: readonly ReturnType<typeof looksOf>[number][]) {
  const web = webOf(
    reading({
      cells: [
        { name: "TERN01", type: "session" },
        { name: "TERN02", type: "session" },
      ],
      forages: [
        {
          cell: "TERN01",
          purpose: "",
          documents: [{ kind: "plan", title: "Mend the Seam", ticked: 7, steps: 12 }],
        },
      ],
      looks,
    }),
  );
  assert.ok(web);
  return web;
}

it("opens a cell to the looks it pointed him at, before what it keeps", () => {
  const web = pointing([SEAM, { ...SEAM, id: "b2", title: "The Jib Is Stitched", says: "" }]);
  const rows = openedOf(web, "TERN01")?.rows ?? [];
  assert.deepEqual(
    rows.map((row) => [row.kind, row.what]),
    [
      ["look", "The Mainsail's Seam Is Mended"],
      ["look", "The Jib Is Stitched"],
      ["document", "Mend the Seam"],
    ],
  );
  assert.deepEqual(
    rows.slice(0, 2).map((row) => [row.says, row.href]),
    [
      ["The seam holds under a full reef.", null],
      ["", null],
    ],
  );
  assert.deepEqual(openedOf(web, "TERN02")?.rows, []);
});

/** The foot of a page drawn live over `web`, with nothing else to say. */
function footed(web: ReturnType<typeof pointing>) {
  return footOf({
    now: reading({}),
    web,
    standing: { state: "live", since: AT },
    home: undefined,
    unread: [],
    tieless: false,
    note: "",
  });
}

it("counts in the foot the looks of cells on the map, leading to the first that holds one", () => {
  const web = pointing([
    { ...SEAM, cell: "GONE99" },
    { ...SEAM, id: "b2", cell: "TERN02" },
    { ...SEAM, id: "c3" },
    { ...SEAM, id: "d4", cell: "" },
  ]);
  const foot = footed(web);
  assert.deepEqual([foot.looks, foot.look], [2, "TERN02"]);
  assert.match(footWords(foot), TWO_LOOKS_AMONG_ITS_PARTS);
  assert.deepEqual([looksWords(1), looksWords(3)], ["1 look waits", "3 looks wait"]);
});

it("says nothing of looks in the foot where none waits", () => {
  const web = pointing([]);
  const foot = footed(web);
  assert.deepEqual([foot.looks, foot.look], [0, ""]);
  assert.doesNotMatch(footWords(foot), ANY_LOOK);
});

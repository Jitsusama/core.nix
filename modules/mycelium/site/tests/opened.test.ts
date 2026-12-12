// What a cell opens to: its name, what it says and when; what it is for; a
// row for each plan it keeps; rows for who made it, its strongest tie, how
// many more it talks with, and its repository and tree; a line of facts; and
// its ways out, each with its key. The words are written out whole, so an
// edit to any of them shows here.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Document } from "../forage.ts";
import type { Now } from "../model.ts";
import { cellAddress, codeAddress, openedOf, saysOf } from "../opened.ts";
import { webOf } from "../web.ts";
import { dayClock } from "../when.ts";
import { cell } from "./cell.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

const AT = "2026-12-12T00:12:00.000Z";

/** What a strongest tie and the rest say, whatever the realm's counts come to. */
const NOTES_THIS_HOUR = /^\d+ notes between them this hour$/u;
const IN_THE_LAST_HOUR = /^\d+ in the last hour$/u;

/** Words that would say a plan is over, or how far through it is as a share. */
const OVER_OR_A_SHARE = /done|%|percent|finished|complete/iu;

/** A reading of `more` and nothing else. */
const reading = (more: Partial<Now>): Now => ({
  at: AT,
  cells: [],
  machines: [],
  builders: [],
  balance: null,
  ties: [],
  fed: [],
  made: [],
  forages: [],
  ...more,
});

/** A plan as a forage holds one, `ticked` of `steps` steps ticked. */
const plan = (title: string, ticked: number, steps: number): Document => ({
  kind: "plan",
  title,
  ticked,
  steps,
});

/** What a lone cell that keeps `documents` opens to. */
function keeping(documents: readonly Document[], purpose = "") {
  const small = webOf(
    reading({
      cells: [{ name: "TERN01", type: "session" }],
      forages: [{ cell: "TERN01", purpose, documents }],
    }),
  );
  assert.ok(small);
  const opened = openedOf(small, "TERN01");
  assert.ok(opened);
  return opened;
}

it("opens the drawing's cell to its name, what it asks, and when its last turn ended", () => {
  const opened = openedOf(web, drawn.cursor);
  assert.ok(opened);
  assert.deepEqual(
    [opened.name, opened.says, opened.asks, opened.when],
    ["Mend The Sails", "asks to merge the sail patch", true, "14m"],
  );
});

it("says what the drawing's cell is for, and gives its plan a row before every other", () => {
  const opened = openedOf(web, drawn.cursor);
  assert.equal(
    opened?.purpose,
    "Mends the torn seam of the mainsail and its two patches before the boats go out in spring.",
  );
  assert.deepEqual(opened?.rows[0], {
    kind: "document",
    what: "Mend the Seam",
    says: "plan · 7 of 12 steps",
    strip: { ticked: 7, steps: 12 },
    quoted: true,
    href: null,
  });
});

it("says steps of a plan, never that it is done nor a share of it, though every step is ticked", () => {
  const rows = keeping([
    plan("Stitch the Jib", 19, 19),
    plan("Wax the Thread", 0, 1),
    { kind: "research", title: "Waxed or Plain", ticked: 0, steps: 0 },
    { kind: "", title: "Loose Leaf", ticked: 3, steps: 4 },
    plan("Count Every Stitch", 1200, 3400),
  ]).rows;
  assert.deepEqual(
    rows.map((row) => [row.says, row.strip]),
    [
      ["plan · 19 of 19 steps", { ticked: 19, steps: 19 }],
      ["plan · 0 of 1 step", { ticked: 0, steps: 1 }],
      ["research", undefined],
      ["3 of 4 steps", { ticked: 3, steps: 4 }],
      ["plan · 1,200 of 3,400 steps", { ticked: 1200, steps: 3400 }],
    ],
  );
  const said = rows.map((row) => row.says).join(" ");
  assert.ok(!OVER_OR_A_SHARE.test(said), said);
});

it("gives each document a cell keeps a row, as many as seven, and past that six and a count", () => {
  const plans = (count: number) =>
    Array.from({ length: count }, (_, at) => plan(`Plan ${at + 1}`, at, 9));
  assert.deepEqual(
    keeping(plans(2)).rows.map((row) => [row.kind, row.what]),
    [
      ["document", "Plan 1"],
      ["document", "Plan 2"],
    ],
  );
  assert.equal(keeping(plans(7)).rows.length, 7, "one more than six is named, not counted");
  const many = keeping(plans(9)).rows;
  assert.deepEqual(
    many.map((row) => row.what),
    ["Plan 1", "Plan 2", "Plan 3", "Plan 4", "Plan 5", "Plan 6", "3 more it keeps"],
  );
  assert.deepEqual(many.at(-1), { kind: "more", what: "3 more it keeps", says: "", href: null });
});

it("says no purpose and gives no row where a cell's forage says neither, or it has none", () => {
  const bare = keeping([]);
  assert.deepEqual([bare.purpose, bare.rows], ["", []]);
  const none = webOf(reading({ cells: [{ name: "TERN01", type: "session" }] }));
  assert.ok(none);
  assert.deepEqual([openedOf(none, "TERN01")?.purpose, openedOf(none, "TERN01")?.rows], ["", []]);
  assert.equal(keeping([], "Counts the cleats.").purpose, "Counts the cleats.");
});

it("gives it a row for who made it, its strongest tie, how many more, and where it works", () => {
  const rows = openedOf(web, drawn.cursor)?.rows ?? [];
  assert.deepEqual(
    rows.map((row) => row.kind),
    ["document", "made", "talk", "more", "place"],
  );
  const [, made, talk, more, place] = rows;
  assert.equal(made?.says, "made it 2h ago");
  assert.ok(made?.href?.startsWith("#cell=C"), "who made it opens that cell");
  assert.match(talk?.says ?? "", NOTES_THIS_HOUR);
  assert.equal(more?.what, `${(web.marks.get(drawn.cursor)?.degree ?? 0) - 1} more it talks with`);
  assert.match(more?.says ?? "", IN_THE_LAST_HOUR);
  assert.equal(more?.href, null, "how many more is said, and leads nowhere");
  assert.deepEqual(place, {
    kind: "place",
    what: "harbour, in the tree sails",
    says: "~/src/harbour",
    folder: true,
    href: "mycelium:repository/github:skiff/harbour",
  });
});

it("says its facts in one line, and its ways out as the launcher, its window and Code", () => {
  const opened = openedOf(web, drawn.cursor);
  const last = new Date(Date.parse(AT) - 14 * 60_000).toISOString();
  assert.deepEqual(opened?.facts, [
    `waiting on you since ${dayClock(last, AT)}`,
    "context 12% of 1M",
    "12 turns and $1.20 today at list prices",
  ]);
  assert.deepEqual(opened?.ways, [
    { href: `mycelium:cell/${drawn.cursor}@kestrel`, words: "the launcher", key: "o" },
    { href: `mycelium:cell/${drawn.cursor}@kestrel/go`, words: "its window", key: "g" },
    { href: "../code/#repo=skiff%2Fharbour", words: "Code", key: "c" },
  ]);
});

it("says what a cell says by how it stands", () => {
  assert.deepEqual(
    [
      saysOf(cell("A", { standing: "asks", wants: "Which thread?" })),
      saysOf(cell("A", { standing: "asks" })),
      saysOf(cell("A", { standing: "stuck" })),
      saysOf(cell("A", { standing: "moving", doing: "Stitch the jib" })),
      saysOf(cell("A", { standing: "moving" })),
      saysOf(cell("A", { standing: "quiet" })),
      saysOf(cell("A", { standing: "dormant" })),
      saysOf(cell("A", { receptor: true, standing: "moving" })),
      saysOf(cell("A", { receptor: true, doing: "heard 1 thing today" })),
    ],
    [
      "Which thread?",
      "needs you",
      "stuck, waiting to be resumed",
      "Stitch the jib",
      "in a turn",
      "waiting for its next word",
      "parked, its place kept",
      "reading",
      "heard 1 thing today",
    ],
  );
});

it("says a making as the node knows it, and a tie with no talk today by when it was heard", () => {
  const session = (name: string) => ({ name, type: "session", since: "2026-12-11T21:12:00Z" });
  const quiet = {
    ends: ["ASKED1", "MAKER1"] as const,
    at: "2026-12-11T18:12:00Z",
    hour: [0, 0],
    today: [0, 0],
    strength: 0.2,
  };
  const small = webOf(
    reading({
      cells: [session("ASKED1"), session("SPLIT1"), session("MAKER1")],
      ties: [quiet, { ...quiet, ends: ["MAKER1", "SPLIT1"], hour: [0, 0], today: [3, 1] }],
      made: [
        { cell: "ASKED1", by: "MAKER1", asked: true },
        { cell: "SPLIT1", by: "MAKER1", split: true },
      ],
    }),
  );
  assert.ok(small);
  assert.deepEqual(
    openedOf(small, "ASKED1")?.rows.map((row) => row.says),
    ["asked for it 3h ago", "last heard 6h ago"],
  );
  assert.deepEqual(
    openedOf(small, "SPLIT1")?.rows.map((row) => row.says),
    ["it split from this 3h ago", "4 notes between them today"],
  );
  assert.deepEqual(openedOf(small, "ASKED1")?.ways, [
    { href: "mycelium:cell/ASKED1", words: "the launcher", key: "o" },
    { href: "mycelium:cell/ASKED1/go", words: "its window", key: "g" },
  ]);
});

it("opens a receptor to the cells that took what it heard, with no way to talk to it", () => {
  const calls = [...web.marks.values()].find((mark) => mark.cell?.short === "calls");
  assert.ok(calls);
  const opened = openedOf(web, calls.id);
  assert.deepEqual(
    opened?.rows.map((row) => [row.kind, row.says]),
    [
      ["cell", "took what it heard"],
      ["cell", "took what it heard"],
      ["cell", "took what it heard"],
    ],
  );
  assert.deepEqual([opened?.says, opened?.ways], ["heard 1 thing this hour, 4 today", []]);
  assert.equal(opened?.purpose, "", "a receptor works on no quest");
  const untaken = [...web.marks.values()].find((mark) => mark.cell?.short === "reviews");
  assert.deepEqual(openedOf(web, untaken?.id ?? "")?.facts, [
    "no cell took what it heard in the last ten minutes",
  ]);
});

it("opens a husk to the cells it made, which is all the node holds of it", () => {
  const opened = openedOf(web, "ENDED0");
  assert.deepEqual(
    [opened?.name, opened?.says, opened?.purpose, opened?.ways, opened?.facts],
    ["A cell that has ended", "it made 1 cell still here", "", [], []],
  );
  assert.deepEqual(
    opened?.rows.map((row) => [row.kind, row.says]),
    [["cell", "it made this"]],
  );
  assert.equal(openedOf(web, "nobody"), undefined);
});

it("addresses Code by a repository's owner and name where GitHub keeps it, else its name", () => {
  assert.equal(codeAddress("github:skiff/harbour"), "../code/#repo=skiff%2Fharbour");
  assert.equal(codeAddress("local:~/src/notes"), "../code/#repo=notes");
  assert.equal(codeAddress("harbour"), "../code/#repo=harbour");
  assert.equal(cellAddress("calls@kestrel"), "#cell=calls%40kestrel");
});

it("leads a repository's row to Code where the launcher couldn't take its key", () => {
  const session = { name: "A", type: "session", repo: "harbour", cwd: "/Users/tester/src/harbour" };
  const small = webOf(reading({ cells: [session] }));
  assert.ok(small);
  assert.deepEqual(openedOf(small, "A")?.rows, [
    {
      kind: "place",
      what: "harbour",
      says: "~/src/harbour",
      folder: true,
      href: "../code/#repo=harbour",
    },
  ]);
});

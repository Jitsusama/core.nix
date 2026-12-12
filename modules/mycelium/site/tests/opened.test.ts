// What a cell opens to: its name, what it says and when; rows for who made
// it, its strongest tie, how many more it talks with, and its repository and
// tree; a line of facts; and its ways out, each with its key. The words are
// written out whole, so an edit to any of them shows here.

import assert from "node:assert/strict";
import { test as it } from "node:test";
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
  ...more,
});

it("opens the drawing's cell to its name, what it asks, and when its last turn ended", () => {
  const opened = openedOf(web, drawn.cursor);
  assert.ok(opened);
  assert.deepEqual(
    [opened.name, opened.says, opened.asks, opened.when],
    ["Mend The Sails", "asks to merge the sail patch", true, "14m"],
  );
});

it("gives it a row for who made it, its strongest tie, how many more, and where it works", () => {
  const rows = openedOf(web, drawn.cursor)?.rows ?? [];
  assert.deepEqual(
    rows.map((row) => row.kind),
    ["made", "talk", "more", "place"],
  );
  const [made, talk, more, place] = rows;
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
  const untaken = [...web.marks.values()].find((mark) => mark.cell?.short === "reviews");
  assert.deepEqual(openedOf(web, untaken?.id ?? "")?.facts, [
    "no cell took what it heard in the last ten minutes",
  ]);
});

it("opens a husk to the cells it made, which is all the node holds of it", () => {
  const opened = openedOf(web, "ENDED0");
  assert.deepEqual(
    [opened?.name, opened?.says, opened?.ways, opened?.facts],
    ["A cell that has ended", "it made 1 cell still here", [], []],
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

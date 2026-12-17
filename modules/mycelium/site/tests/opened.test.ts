// What a cell opens to: its name, what it asks and since when; its ways
// out, each with its key; what it is for; a row for each plan it keeps; and
// last what is said aside, a line each for who made it, who it talks with
// and its repository and tree, then a line of facts. The words are written
// out whole, so an edit to any of them shows here.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Document } from "../forage.ts";
import { type Aside, cellAddress, codeAddress, type Opened, openedOf, saysOf } from "../opened.ts";
import { webOf } from "../web.ts";
import { dayClock } from "../when.ts";
import { cell } from "./cell.ts";
import { AT, reading } from "./reading.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

/** What a cell's talk comes to, and how many more it talks with, whatever the realm's counts. */
const NOTES_THIS_HOUR = /^\d+ notes this hour$/u;
const AND_MORE = /^and \d+ more$/u;

/** Words that would say a plan is over, or how far through it is as a share. */
const OVER_OR_A_SHARE = /done|%|percent|finished|complete/iu;

/** Whether what a cell that stands so says asks something of him, or tells of trouble. */
function toneOf(standing: string): Opened["tone"] {
  if (standing === "asks") {
    return "asks";
  }
  return standing === "stuck" ? "alert" : "";
}

/** What `opened` says aside, held to say it so: its ties and its place were rows. */
function asidesOf(opened: Opened | undefined): readonly Aside[] {
  assert.ok(
    Array.isArray(opened?.asides),
    "it says nothing aside: who made it, who it talks with and where it works are rows of it",
  );
  return opened.asides;
}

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

it("opens the drawing's cell to its name, what it asks, since when, and how long ago", () => {
  const opened = openedOf(web, drawn.cursor);
  assert.ok(opened);
  const last = new Date(Date.parse(AT) - 14 * 60_000).toISOString();
  assert.deepEqual(
    [opened.name, opened.says, opened.tone, opened.since, opened.when],
    [
      "Mend The Sails",
      "asks to merge the sail patch",
      "asks",
      `since ${dayClock(last, AT)}`,
      "14m",
    ],
  );
});

/** What a lone session told as `more` opens to. */
function lone(more: Record<string, unknown>) {
  const small = webOf(reading({ cells: [{ name: "A", type: "session", ...more }] }));
  assert.ok(small);
  const opened = openedOf(small, "A");
  assert.ok(opened);
  return opened;
}

// He read "waiting on you since 23:24" among a cell's facts, in the mono, under its ties and
// its folder, while what it asked stood small beside its name. Since when is what it asks'
// own, said once, and a cell that asks nothing says how it stands in a quiet line of its own.
it("says since when once, with what a cell asks, and how one that asks nothing stands over its facts", () => {
  const usage = { last_turn: "2026-12-11T23:24:00Z", turns_today: 3 };
  const asks = lone({ standing: "needs-you", asks: "Which thread?", usage });
  const since = `since ${dayClock(usage.last_turn, AT)}`;
  assert.deepEqual(
    [asks.tone, asks.since, asks.stands, asks.facts],
    ["asks", since, "", ["3 turns today"]],
  );
  const stuck = lone({ standing: "stuck", usage });
  assert.deepEqual(
    [stuck.says, stuck.tone, stuck.since, stuck.stands, stuck.facts],
    ["stuck, waiting to be resumed", "alert", since, "", ["3 turns today"]],
  );
  assert.deepEqual(
    [lone({ standing: "needs-you" }).since, lone({ standing: "needs-you" }).facts],
    ["", []],
    "one that never ended a turn says no since",
  );
  const waits = lone({ standing: "quiet", usage });
  assert.deepEqual(
    [waits.tone, waits.since, waits.stands, waits.facts],
    ["", "", `waiting ${since}`, ["3 turns today"]],
  );
  assert.equal(lone({ standing: "quiet" }).stands, "waiting for its next word");
  assert.equal(
    lone({ standing: "moving", doing: "Stitch the jib", usage }).stands,
    "Stitch the jib",
  );
  assert.equal(lone({ standing: "moving" }).stands, "in a turn");
  assert.equal(lone({ standing: "dormant" }).stands, "parked, its place kept");
});

// A record's word is whatever was told, and the clock's formatter throws on a time that is
// none: one such record would take the opened cell down, and the outline it is drawn in.
it("says no since for a last turn that is no time, and still opens the cell", () => {
  const usage = { last_turn: "not a time", turns_today: 3 };
  const opens = (standing: string) => () => lone({ standing, asks: "Which thread?", usage });
  assert.doesNotThrow(opens("needs-you"), "a cell that asks didn't open");
  assert.doesNotThrow(opens("quiet"), "a cell that waits didn't open");
  const asks = opens("needs-you")();
  assert.deepEqual(
    [asks.says, asks.tone, asks.since, asks.when, asks.facts],
    ["Which thread?", "asks", "", "", ["3 turns today"]],
  );
  assert.equal(opens("quiet")().stands, "waiting for its next word");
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

it("says aside who made it, the two it talks with most and how many more, and where it works", () => {
  const opened = openedOf(web, drawn.cursor);
  assert.deepEqual(
    opened?.rows.map((row) => row.kind),
    ["document"],
    "its rows are what it keeps, and no more",
  );
  assert.deepEqual(
    opened?.asides.map((each) => each.kind),
    ["made", "talk", "place"],
  );
  const [made, talk, place] = opened?.asides ?? [];
  assert.deepEqual([made?.lead, made?.rest, made?.note], ["made by", "2h ago", ""]);
  assert.equal(made?.named.length, 1);
  assert.ok(made?.named[0]?.href.startsWith("#cell=C"), "who made it opens that cell");
  const degree = web.marks.get(drawn.cursor)?.degree ?? 0;
  assert.equal(talk?.lead, "talks with");
  assert.equal(talk?.named.length, 2, "the two it talks with most are named");
  for (const each of talk?.named ?? []) {
    assert.ok(each.href.startsWith("#cell="), `${each.name} opens that cell`);
    assert.ok(each.name.length > 0 && each.title === undefined);
  }
  assert.equal(talk?.rest, `and ${degree - 2} more`);
  assert.match(talk?.rest ?? "", AND_MORE);
  const maker = made?.named[0]?.href;
  assert.ok(
    talk?.named.every((each) => each.href !== maker),
    "who made it is named on the line above, and counted here",
  );
  assert.match(talk?.note ?? "", NOTES_THIS_HOUR);
  assert.deepEqual(place, {
    kind: "place",
    lead: "",
    named: [
      {
        name: "harbour",
        href: "mycelium:repository/github:skiff/harbour",
        title: "~/src/harbour",
        tree: "sails",
      },
    ],
    rest: "",
    note: "",
  });
});

// "harbour, in the tree sprout-1796500007919-0a1b2c3d" and its whole folder in the mono stood
// as large as the cell's own title. A tree sprouted for new work is named by a stamp and a
// tail of hex; the line says it to its stamp, and the folder is what resting on it says.
it("names a tree cut at its stamp, and keeps the folder out of every line", () => {
  const place = (branch: string | null, cwd: string | null = null) =>
    asidesOf(
      lone({
        repo: "harbour",
        cwd,
        trees: branch === null ? [] : [{ repo: "github:skiff/harbour", branch }],
      }),
    ).at(-1)?.named[0];
  assert.equal(place("sprout-1796500007919-0a1b2c3d")?.tree, "sprout-1796500007919");
  assert.equal(place("joel/sprout-1796500007919-0a1b2c3d")?.tree, "sprout-1796500007919");
  assert.equal(place("tide-1796500007919")?.tree, "tide-1796500007919", "a stamp alone");
  assert.equal(
    place("tide-1796500007919-0a1b2c3d")?.tree,
    "tide-1796500007919-0a1b2c3d",
    "only a sprout's tail is cut: another tree's name is its own, whatever it ends in",
  );
  assert.equal(
    place("resprout-1796500007919-0a1b2c3d")?.tree,
    "resprout-1796500007919-0a1b2c3d",
    "and a sprout's name starts with the word",
  );
  assert.equal(
    place("a-heron-reads-the-tide-tables-as-a-gull-does-12")?.tree,
    "a-heron-reads-the-tide-tables-as-a-gull-does-12",
    "a tree named in words is whole",
  );
  assert.equal(place("sails-2026-0a1b2c3d")?.tree, "sails-2026-0a1b2c3d", "a year is no stamp");
  assert.equal(place(null)?.name, "harbour");
  const folder = "/home/tester/trees/w-sprout-1796500007919-0a1b2c3d/src/harbour";
  const worked = lone({
    repo: "harbour",
    cwd: folder,
    trees: [{ repo: "github:skiff/harbour", branch: "sprout-1796500007919-0a1b2c3d" }],
    usage: { turns_today: 3 },
  });
  assert.equal(
    worked.asides.at(-1)?.named[0]?.title,
    "~/trees/w-sprout-1796500007919-0a1b2c3d/src/harbour",
  );
  const said = JSON.stringify({
    ...worked,
    asides: worked.asides.map((each) => [
      each.lead,
      each.named.map((one) => one.name),
      each.rest,
      each.note,
    ]),
  });
  assert.ok(!said.includes("/src/harbour"), `the folder is in a line: ${said}`);
  assert.equal(place("sails")?.title, undefined, "a cell that says no folder has none to rest on");
});

it("says its facts in one line, and its ways out as the launcher, its window and Code", () => {
  const opened = openedOf(web, drawn.cursor);
  assert.deepEqual(opened?.facts, [
    "overloaded by 135 messages from 14 cells this hour",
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
  const said = (id: string) =>
    asidesOf(openedOf(small, id)).map((each) => [
      each.lead,
      each.named.map((one) => one.href),
      each.rest,
      each.note,
    ]);
  // Who made it is named on its own line, so the one after counts it and names it no more.
  assert.deepEqual(said("ASKED1"), [
    ["asked for by", ["#cell=MAKER1"], "3h ago", ""],
    ["talks with", [], "its maker alone", "last heard 6h ago"],
  ]);
  assert.deepEqual(said("SPLIT1"), [
    ["split from", ["#cell=MAKER1"], "3h ago", ""],
    ["talks with", [], "its maker alone", "4 notes today"],
  ]);
  assert.deepEqual(
    said("MAKER1")?.at(-1),
    ["talks with", ["#cell=ASKED1", "#cell=SPLIT1"], "", "4 notes today"],
    "what its talk came to is all its ties', and two it talks with are both named",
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
  // Each is a cell's row as the outline has it at rest: its own mark, and what it does.
  const fed = web.wants.filter((each) => each.receptor === calls.id).map((each) => each.cell);
  assert.equal(fed.length, 3);
  assert.deepEqual(
    opened?.rows.map((row) => [row.kind, row.says, row.drawn, row.tone]),
    fed.map((id) => {
      const mark = web.marks.get(id);
      assert.ok(mark?.cell);
      return ["cell", saysOf(mark.cell), mark.drawn, toneOf(mark.cell.standing)];
    }),
  );
  assert.ok(
    opened?.rows.every((row) => row.says !== "took what it heard"),
    "none says what ties it to the receptor: that is said once, under them",
  );
  assert.deepEqual([opened?.says, opened?.ways], ["heard 1 thing this hour, 4 today", []]);
  assert.deepEqual(
    [opened?.tone, opened?.since, opened?.asides, opened?.stands, opened?.facts],
    [
      "",
      "",
      [],
      "heard 1 thing this hour, 4 today",
      ["3 cells took what it heard in the last ten minutes"],
    ],
    "a receptor asks nothing, so what it heard is how it stands",
  );
  assert.equal(opened?.purpose, "", "a receptor works on no quest");
  const untaken = [...web.marks.values()].find((mark) => mark.cell?.short === "reviews");
  const unheard = openedOf(web, untaken?.id ?? "");
  assert.equal(unheard?.stands, unheard?.says);
  assert.deepEqual(unheard?.facts, ["no cell took what it heard in the last ten minutes"]);
});

it("opens a husk to the cells it made, which is all the node holds of it", () => {
  const opened = openedOf(web, "ENDED0");
  assert.deepEqual(
    [opened?.name, opened?.says, opened?.tone, opened?.purpose, opened?.ways, opened?.facts],
    ["A cell that has ended", "it made 1 cell still here", "", "", [], []],
  );
  assert.equal(opened?.stands, "it made 1 cell still here");
  const [made] = web.makings.filter((each) => each.by === "ENDED0").map((each) => each.cell);
  const mark = web.marks.get(made ?? "");
  assert.ok(mark?.cell);
  assert.deepEqual(
    opened?.rows.map((row) => [row.kind, row.says, row.drawn, row.tone]),
    [["cell", saysOf(mark.cell), mark.drawn, toneOf(mark.cell.standing)]],
    "the cell it made is a cell's row: its own mark and what it does, not that it was made",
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
  assert.deepEqual(openedOf(small, "A")?.asides, [
    {
      kind: "place",
      lead: "",
      named: [{ name: "harbour", href: "../code/#repo=harbour", title: "~/src/harbour" }],
      rest: "",
      note: "",
    },
  ]);
});

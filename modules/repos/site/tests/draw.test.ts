// What Code draws of the record as markup: the outline's rows and what each opens to, every
// word the daemon or the mycelium says put in as words, never as markup, since a
// repository's, a branch's or a cell's name is whatever someone typed.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { outline, type Shown } from "../draw.ts";
import { cellsOf, type Feed, type Grove, groveOf } from "../model.ts";
import { AT_REST, idOf } from "../outline.ts";

process.env.TZ = "UTC";
const NOW = Date.parse("2026-11-16T15:00:00Z");
const at = (ago: number): string => new Date(NOW - ago).toISOString();

// Markup a name could carry, with a quote to close an attribute it's put in.
const HOSTILE = '<img src=x onerror="alert(1)">';

/** A watch per kind, each told its kind's records whole. */
function told(these: readonly { readonly key: string; readonly kind: string }[]): Feed {
  const kept = (kind: string): Held => {
    const held = new Held();
    held.took({ records: these.filter((record) => record.kind === kind) });
    return held;
  };
  return {
    reading: kept("reading"),
    repository: kept("repository"),
    checkout: kept("checkout"),
    tree: kept("tree"),
    change: kept("change"),
    using: kept("using"),
  };
}

const repository = `github:owl/${HOSTILE}`;
const checkout = `/home/ada/src/${HOSTILE}`;
const tree = `/home/ada/trees/${HOSTILE}`;
const change = `change:${repository}#7`;
const records = [
  { key: "reading", kind: "reading", machine: HOSTILE, roots: ["/home/ada/src"], sources: [] },
  {
    key: `repository:${repository}`,
    kind: "repository",
    name: HOSTILE,
    owner: "owl",
    trunk: HOSTILE,
    written_at: at(60_000),
  },
  {
    key: `checkout:${checkout}`,
    kind: "checkout",
    repository,
    path: checkout,
    bare: false,
    head: { branch: HOSTILE, commit: "a1" },
  },
  {
    key: `tree:${tree}`,
    kind: "tree",
    repository,
    checkout,
    path: tree,
    snapshot: false,
    present: true,
    head: { branch: HOSTILE, commit: "b2" },
    written_at: at(60_000),
    change,
  },
  {
    key: change,
    kind: "change",
    repository,
    title: HOSTILE,
    branch: HOSTILE,
    draft: false,
    checks: { state: "failing", passed: 0, failed: [HOSTILE, HOSTILE], pending: [] },
    review: "waiting",
    github: { number: 7, url: `https://github.com/owl/${HOSTILE}/pull/7` },
  },
];
const cells = cellsOf({
  cells: [{ name: HOSTILE, title: HOSTILE, standing: "moving", cwd: `${tree}/src` }],
});

/** The grove drawn from the hostile records, or `these`, which must hold its one repository. */
function grove(these: Parameters<typeof told>[0] = records): Grove {
  const whole = groveOf(told(these), cells, NOW);
  assert.ok(whole?.repositories[0] !== undefined, "the records drew no repository");
  return whole;
}

/** Whether `markup` holds `HOSTILE` as words, never as markup. */
function asWords(markup: string): boolean {
  return (
    !markup.includes("<img") && markup.includes("&lt;img src=x onerror=&quot;alert(1)&quot;&gt;")
  );
}

const REPOSITORY = idOf("repository", repository);
const TREE = idOf("tree", tree);
const CHANGE = idOf("change", repository, change);
const CONTEXT = { now: NOW, home: "/home/ada", homes: (): string | undefined => "cells/#c=1" };

/** The outline of `whole` with `shown` opened, found or unfolded, and nothing else. */
function drawn(whole: Grove = grove(), shown: Partial<Shown> = {}): string {
  return outline(whole, { path: [], unfolded: new Set(), query: "", ...shown }, CONTEXT);
}

/** How many times `markup` holds `part`. */
const count = (markup: string, part: string): number => markup.split(part).length - 1;

it("draws a repository at rest as one row, shut, its name as words and nothing inside it", () => {
  const markup = drawn();
  assert.ok(asWords(markup), `a row put a name in as markup: ${markup}`);
  assert.equal(count(markup, 'role="treeitem"'), 1, `it drew more than the row: ${markup}`);
  assert.ok(markup.includes('aria-expanded="false"'), `the row wasn't shut: ${markup}`);
  assert.ok(!markup.includes('role="group"'), `a shut row held something: ${markup}`);
});

it("never draws the cursor, which the page marks on the rows once drawn", () => {
  const markup = drawn(grove(), { path: [REPOSITORY, TREE] });
  assert.ok(!markup.includes('aria-selected="true"'), `a drawing chose a row: ${markup}`);
  assert.ok(!markup.includes("here"), `a drawing marked the cursor: ${markup}`);
});

it("says after a name what asks first, apart, each number held to its word", () => {
  const markup = drawn();
  const asks = '<span class="asks">a check fails, a change waits on a\u00a0review</span>';
  assert.ok(
    markup.includes('<span class="asks">a check fails, a change waits on a review</span>') ||
      markup.includes(asks),
    `the row didn't say what asks: ${markup}`,
  );
  const two = cellsOf({
    cells: ["E2ZIAQ", "Q3NEWS"].map((name) => ({
      name,
      title: "at work",
      standing: "needs-you",
      cwd: `${tree}/src`,
    })),
  });
  const waiting = groveOf(told(records), two, NOW);
  assert.ok(waiting !== undefined, "the records drew no repository");
  assert.ok(
    drawn(waiting).includes("2\u00a0cells wait on you"),
    `a count could wrap from its word: ${drawn(waiting)}`,
  );
});

it("opens a repository in place to its change, its tree and its facts, each name as words", () => {
  const markup = drawn(grove(), { path: [REPOSITORY] });
  assert.ok(asWords(markup), `an open repository put a name in as markup: ${markup}`);
  assert.ok(markup.includes('class="node repo open deepest"'), `it wasn't open: ${markup}`);
  assert.ok(markup.includes('class="node change failing"'), `it drew no change: ${markup}`);
  assert.ok(markup.includes('class="node tree today"'), `it drew no tree: ${markup}`);
  assert.ok(markup.includes('<p class="fact">'), `it said no facts: ${markup}`);
  // Its one checkout, which no cell works in, is said among its facts rather than as a row.
  assert.ok(!markup.includes('class="node checkout"'), `a lone checkout was a row: ${markup}`);
});

it("holds a count to its own word only, never a part ending in a digit to the next", () => {
  const head = { branch: "v2", commit: "a1", upstream: { count: { behind: 3, ahead: 0 } } };
  const told2 = records.map((each) => (each.kind === "checkout" ? { ...each, head } : each));
  const markup = drawn(grove(told2), { path: [REPOSITORY] });
  assert.ok(
    markup.includes('on <span class="code" translate="no">v2</span>, 3 behind · '),
    `a branch was held to the separator, or its count wasn't said: ${markup}`,
  );
});

it("puts a change's title, address and failed checks in as words", () => {
  const markup = drawn(grove(), { path: [REPOSITORY, CHANGE] });
  assert.ok(
    markup.includes("&lt;img src=x onerror=&quot;alert(1)&quot;&gt;</span>, <span"),
    `an open change didn't put its failed checks in as words: ${markup}`,
  );
  assert.ok(
    markup.includes('href="https://github.com/owl/&lt;img src=x onerror=&quot;'),
    `a change's address was put in as markup: ${markup}`,
  );
  assert.ok(asWords(markup), `a change was put in as markup: ${markup}`);
});

it("says the ways out on the row open deepest only, each a link wearing its own key", () => {
  const key = "github:owl/notes";
  const whole = grove(keyedAs(key));
  const repo = idOf("repository", key);
  const alone = drawn(whole, { path: [repo] });
  const launcher = `<a href="mycelium:repository/${key}" data-way="o">the launcher <kbd>o</kbd></a>`;
  const remote = '<a href="https://github.com/owl/notes" data-way="r">GitHub <kbd>r</kbd></a>';
  assert.ok(
    alone.includes(`<p class="ways"><i>open in</i> ${launcher} ${remote}</p>`),
    `an open repository didn't say its ways out: ${alone}`,
  );
  const deeper = drawn(whole, {
    path: [repo, idOf("change", key, change.replace(repository, key))],
  });
  assert.equal(count(deeper, 'class="ways"'), 1, `two rows said their ways out: ${deeper}`);
  assert.ok(!deeper.includes("mycelium:repository/"), `the repository kept its ways: ${deeper}`);
  assert.ok(deeper.includes('data-way="r">GitHub <kbd>r</kbd>'), `the change said none: ${deeper}`);
});

/** The hostile records with their repository keyed `key` instead. */
function keyedAs(key: string): Parameters<typeof told>[0] {
  return records.map((each) => {
    const entries = Object.entries(each).map(([name, value]) => [
      name,
      typeof value === "string" ? value.replace(repository, key) : value,
    ]);
    return Object.fromEntries(entries) as (typeof records)[number];
  });
}

it("leads to the launcher by a key mycelium-link takes whole, and by no other", () => {
  for (const key of ["github:owl/notes", "local:~/src/notes", "gitlab:group/sub/notes"]) {
    const markup = drawn(grove(keyedAs(key)), { path: [idOf("repository", key)] });
    assert.ok(
      markup.includes(`<a href="mycelium:repository/${key}" data-way="o">`),
      `${key} led nowhere: ${markup}`,
    );
  }
  // The hostile key, one with a space, and one past 200 letters lead nowhere rather than
  // to a link the launcher would refuse.
  for (const key of [repository, "local:~/src/my notes", `github:owl/${"n".repeat(190)}`]) {
    const markup = drawn(grove(keyedAs(key)), { path: [idOf("repository", key)] });
    assert.ok(!markup.includes("mycelium:repository/"), `${key} led on: ${markup}`);
  }
});

it("names each cell's row apart, so a drawing finds the cell's own again", () => {
  const two = cellsOf({
    cells: ["E2ZIAQ", "Q3NEWS"].map((name) => ({
      name,
      title: "at work",
      standing: "moving",
      cwd: `${tree}/src`,
    })),
  });
  const whole = groveOf(told(records), two, NOW);
  assert.ok(whole !== undefined, "the records drew no repository");
  const markup = drawn(whole, { path: [REPOSITORY, TREE] });
  for (const name of ["E2ZIAQ", "Q3NEWS"]) {
    assert.ok(markup.includes(`data-key="cell:${name}"`), `${name}'s row wasn't named: ${markup}`);
  }
  assert.equal(count(markup, 'aria-level="3"'), 2, `the tree didn't hold its cells: ${markup}`);
});

/**
 * The outline with cell `cell` open in a tree of the hostile repository, at work across a
 * repository named `name` in the network `network`, as the mesh spells its name.
 */
function leading(cell: string, name: string, network: string): string {
  const notes = "github:owl/notes";
  const both = [
    ...records,
    { key: `repository:${notes}`, kind: "repository", name, owner: "owl" },
    {
      key: "checkout:/home/ada/src/notes",
      kind: "checkout",
      repository: notes,
      path: "/home/ada/src/notes",
      bare: false,
      head: { branch: "main", commit: "c3" },
    },
  ];
  const working = { name: cell, title: "Join the notes", standing: "moving", networks: [network] };
  const whole = groveOf(told(both), cellsOf({ cells: [{ ...working, cwd: `${tree}/src` }] }), NOW);
  assert.ok(whole !== undefined, "the records drew no repository");
  return drawn(whole, { path: [REPOSITORY, TREE, idOf("cell", TREE, cell)] });
}

it("leads an open cell on to each other repository it works across, where Code shows it", () => {
  const markup = leading("W9TIES", "notes", "repo.notes");
  const lead = 'also at work in <a href="#repo=owl%2Fnotes">notes</a>';
  assert.ok(markup.includes(lead), `W9TIES didn't lead on to notes: ${markup}`);
  // The machine these records name is no name a link may carry, so the cell's link says none.
  for (const way of [
    '<a href="mycelium:cell/W9TIES" data-way="o">the launcher <kbd>o</kbd></a>',
    '<a href="mycelium:cell/W9TIES/go" data-way="w">its window <kbd>w</kbd></a>',
    '<a href="../cells/#c=1" data-way="m">the map <kbd>m</kbd></a>',
  ]) {
    assert.ok(markup.includes(way), `an open cell had no way ${way}: ${markup}`);
  }
});

it("puts a cell's name and the repositories it leads on to as words", () => {
  // The opened repository is named HOSTILE already, so the other is named apart from it, as a
  // name two repositories share joins neither.
  const markup = leading(HOSTILE, "<i>notes</i>", "repo.i-notes-i");
  const lead = markup.slice(markup.indexOf("also at work in"));
  assert.ok(markup.includes("also at work in"), `the cell led nowhere: ${markup}`);
  assert.ok(asWords(markup), `a cell's name was put in as markup: ${markup}`);
  assert.ok(
    lead.includes("&lt;i&gt;notes&lt;/i&gt;") && !lead.includes("<i>notes"),
    `the lead put the repository's name in as markup: ${lead}`,
  );
});

it("puts what was searched for as words when nothing is named like it", () => {
  const markup = drawn(grove(), { query: HOSTILE.replace("img", "nothing") });
  assert.ok(
    !markup.includes("<nothing") && markup.includes("&lt;nothing src=x"),
    `the outline put what was searched for in as markup: ${markup}`,
  );
});

// What works in the hostile repository: two processes in its checkout, one in its tree.
const using = {
  key: `using:${repository}`,
  kind: "using",
  repository,
  processes: 3,
  memory: 1_300_000_000,
  cpu: 0.4,
  folders: [
    { path: checkout, processes: 2, memory: 300_000_000, cpu: 0.1 },
    { path: tree, processes: 1, memory: 1_000_000_000, cpu: 0.3 },
  ],
};

it("says among an open repository's facts what works in it, and in a tree's what works there", () => {
  const whole = grove([...records, using]);
  const open = drawn(whole, { path: [REPOSITORY] });
  assert.ok(
    open.includes("40% of a core, 1.3\u00a0GB of memory"),
    `the repository didn't say what works in it: ${open}`,
  );
  const inside = drawn(whole, { path: [REPOSITORY, TREE] });
  assert.ok(
    inside.includes("1\u00a0process: 30% of a core, 1.0\u00a0GB of memory"),
    `the tree didn't say what works in it: ${inside}`,
  );
  assert.ok(
    !drawn(grove(), { path: [REPOSITORY, TREE] }).includes("of memory"),
    "an unmeasured repository said a use",
  );
});

it("says what works unread where the daemon's reading stopped, never as nothing working", () => {
  const unread = { ...using, processes: null, memory: null, cpu: null, folders: [] };
  const markup = drawn(grove([...records, unread]), { path: [REPOSITORY] });
  assert.ok(markup.includes("processes unread"), `it didn't say it's unread: ${markup}`);
});

const TREE_ROW = /class="node tree /gu;
const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

/** A tree of the hostile repository named `name`, written `ago` before now. */
function treeNamed(name: string, ago: number, snapshot = false, named: string | null = null) {
  const path = `/home/ada/trees/${name}`;
  return {
    key: `tree:${path}`,
    kind: "tree",
    repository,
    checkout,
    path,
    snapshot,
    present: true,
    head: { branch: name, commit: "b2" },
    written_at: at(ago),
    change: named,
  };
}

// Fourteen trees written today, the oldest naming a change, three snapshots among them, and
// three more that rest, past a week unwritten.
const crowded = [
  ...records.filter((each) => each.kind !== "tree"),
  ...Array.from({ length: 13 }, (_, index) => treeNamed(`t${index}`, (index + 1) * MINUTE)),
  treeNamed("named", 50 * MINUTE, false, change),
  ...["s0", "s1", "s2"].map((name) => treeNamed(name, MINUTE / 2, true)),
  ...["r0", "r1", "r2"].map((name, index) => treeNamed(name, 8 * DAY + index * MINUTE)),
];
const TODAY = idOf("fold", repository, "today");
const RESTING = idOf("fold", repository, "resting");

/** Whether `markup` lists the tree named `name`. */
const lists = (markup: string, name: string): boolean =>
  markup.includes(`data-path="/home/ada/trees/${name}"`);

it("lists twelve of a season's trees, the rest behind a fold, and the resting behind theirs", () => {
  const markup = drawn(grove(crowded), { path: [REPOSITORY] });
  assert.equal(markup.match(TREE_ROW)?.length, 12, `today didn't list twelve: ${markup}`);
  assert.ok(lists(markup, "named"), "the tree a change names wasn't listed");
  assert.ok(lists(markup, "t0") && !lists(markup, "t12"), "the newest weren't listed first");
  assert.ok(!(lists(markup, "s0") || lists(markup, "r0")), "a snapshot or a resting tree was");
  assert.ok(markup.includes("5\u00a0more written today"), `today didn't count its rest: ${markup}`);
  assert.ok(markup.includes("3\u00a0trees resting"), `the resting weren't counted: ${markup}`);
  assert.equal(count(markup, 'class="node fold quiet"'), 2, `it drew other folds: ${markup}`);
});

it("opens a fold to the rows it stands for, after it and at its own level", () => {
  const today = drawn(grove(crowded), { path: [REPOSITORY], unfolded: new Set([TODAY]) });
  assert.equal(today.match(TREE_ROW)?.length, 17, `today's fold left trees out: ${today}`);
  assert.ok(today.includes('class="node fold quiet open"'), `the fold wasn't open: ${today}`);
  assert.ok(
    today.indexOf("5\u00a0more written today") < today.indexOf('data-path="/home/ada/trees/t12"'),
    "the rows a fold stands for came before it",
  );
  const resting = drawn(grove(crowded), { path: [REPOSITORY], unfolded: new Set([RESTING]) });
  assert.equal(resting.match(TREE_ROW)?.length, 15, `the resting didn't open: ${resting}`);
  assert.ok(
    !resting.slice(resting.indexOf('data-path="/home/ada/trees/r0"')).includes('aria-level="3"'),
    "a resting tree opened a level in",
  );
});

it("keeps a tree that is open listed, whatever its season folds", () => {
  const kept = idOf("tree", "/home/ada/trees/r1");
  const markup = drawn(grove(crowded), { path: [REPOSITORY, kept] });
  assert.ok(lists(markup, "r1"), `the open tree wasn't listed: ${markup}`);
  assert.ok(markup.includes("2\u00a0trees resting"), `its fold still counted it: ${markup}`);
  const snapshot = idOf("tree", "/home/ada/trees/s1");
  const both = drawn(grove(crowded), { path: [REPOSITORY, snapshot] });
  assert.equal(both.match(TREE_ROW)?.length, 13, `the open snapshot wasn't added: ${both}`);
  assert.ok(both.includes("4\u00a0more written today"), `today still counted it: ${both}`);
});

/** A repository named `name` with one checkout, nothing written in it this week. */
function quiet(name: string): Parameters<typeof told>[0] {
  const key = `github:owl/${name}`;
  return [
    { key: `repository:${key}`, kind: "repository", name, owner: "owl", written_at: at(30 * DAY) },
    {
      key: `checkout:/home/ada/src/${name}`,
      kind: "checkout",
      repository: key,
      path: `/home/ada/src/${name}`,
      bare: false,
      head: { branch: "main", commit: "c3" },
    },
  ];
}

it("folds the repositories at rest into one row, and opens it to rows at the same level", () => {
  const whole = grove([...records, ...quiet("notes"), ...quiet("nest")]);
  const shut = drawn(whole);
  assert.equal(count(shut, 'role="treeitem"'), 2, `it drew more than two rows: ${shut}`);
  assert.ok(
    shut.includes("2\u00a0repositories, the last written ") && shut.includes(">30 days</span> ago"),
    `the fold didn't say how many rest and since when: ${shut}`,
  );
  assert.ok(!shut.includes('data-key="github:owl/notes"'), `one at rest was a row: ${shut}`);
  const opened = drawn(whole, { unfolded: new Set([AT_REST]) });
  assert.equal(count(opened, 'aria-level="1"'), 4, `the fold didn't open to rows: ${opened}`);
  assert.ok(opened.includes('class="node repo resting"'), `those at rest weren't: ${opened}`);
});

it("lists every repository named like what's found, those at rest among them, and no fold", () => {
  const whole = grove([...records, ...quiet("notes"), ...quiet("nest")]);
  const markup = drawn(whole, { query: "NO" });
  assert.ok(markup.includes('data-key="github:owl/notes"'), `notes wasn't found: ${markup}`);
  assert.equal(count(markup, 'role="treeitem"'), 1, `it drew more than what's found: ${markup}`);
});

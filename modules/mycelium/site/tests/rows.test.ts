// How an opened cell and the outline's rows are put into markup: every word
// the node says made safe, a row a link only where it leads somewhere, and
// the outline a tree a screen reader can walk.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Opened } from "../opened.ts";
import type { Line } from "../outline.ts";
import { escaped, hung, outline } from "../rows.ts";

const opened: Opened = {
  id: "TERN02",
  name: "Mend <The> Sails",
  says: 'asks "which thread?" & waits',
  asks: true,
  when: "12m",
  rows: [
    { kind: "made", what: "Rig The Skiff", says: "made it 2h ago", href: "#cell=SKIFF1" },
    { kind: "more", what: "45 more it talks with", says: "9 in the last hour", href: null },
    {
      kind: "place",
      what: "harbour",
      says: "~/src/harbour",
      folder: true,
      href: "../code/#repo=harbour",
    },
  ],
  facts: ["waiting on you since 23:58", "", "$1.20 today"],
  ways: [{ href: "mycelium:cell/TERN02", words: "the launcher", key: "o" }],
};

it("makes safe every word the node says", () => {
  assert.equal(escaped(`<a href="x">&</a>`), "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;");
  const markup = hung(opened);
  assert.ok(markup.includes('<span class="name">Mend &lt;The&gt; Sails</span>'));
  assert.ok(
    markup.includes('<span class="says asks">asks &quot;which thread?&quot; &amp; waits</span>'),
  );
  assert.ok(!markup.includes("<The>"));
});

it("hangs a cell's name, what it says and when, then its rows, its facts and its ways out", () => {
  const markup = hung(opened);
  const order = [
    'class="name"',
    'class="when">12m',
    'href="#cell=SKIFF1"',
    "45 more it talks with",
    'class="fact"',
    'class="ways"',
  ];
  const at = order.map((each) => markup.indexOf(each));
  assert.ok(
    at.every((each) => each >= 0),
    `a part is missing: ${at}`,
  );
  assert.deepEqual(
    at,
    [...at].sort((one, other) => one - other),
    "in that order",
  );
  assert.ok(
    markup.includes('<a class="kid" href="#cell=SKIFF1">'),
    "a row that leads somewhere is a link",
  );
  assert.ok(markup.includes('<p class="kid">'), "one that only says is no link");
  assert.ok(markup.includes('<span class="says code" translate="no">~/src/harbour</span>'));
  assert.ok(markup.includes('<p class="fact">waiting on you since 23:58 · $1.20 today</p>'));
  assert.ok(
    markup.includes('<a href="mycelium:cell/TERN02" data-way="o">the launcher <kbd>o</kbd></a>'),
    "a way out wears its key inside it",
  );
});

it("leaves out a line of facts and of ways that holds nothing", () => {
  const bare = hung({ ...opened, when: "", facts: [], ways: [] });
  assert.ok(
    !(
      bare.includes('class="fact"') ||
      bare.includes('class="ways"') ||
      bare.includes('class="when"')
    ),
  );
});

/** A row of the outline with nothing said of it but what `more` says. */
const line = (id: string, more: Partial<Line> = {}): Line => ({
  id,
  kind: "cell",
  name: id,
  code: false,
  says: "",
  tone: "",
  when: "",
  drawn: "idle",
  open: false,
  small: false,
  cell: id,
  kids: [],
  facts: [],
  ...more,
});

const drawing = { opened: () => opened, deepest: undefined };

it("writes the outline as a tree: each row an item at its level, open or shut", () => {
  const markup = outline(
    [
      line("A", { tone: "asks", says: "needs you", when: "3m" }),
      line("f:moving", { kind: "fold", open: true, cell: null }),
    ],
    drawing,
  );
  assert.ok(
    markup.startsWith(
      '<div class="node cell" role="treeitem" data-id="A" aria-level="1" aria-expanded="false" aria-selected="false">',
    ),
    markup.slice(0, 160),
  );
  assert.ok(markup.includes('<button type="button" class="line" tabindex="-1">'));
  assert.ok(
    markup.includes('<span class="says asks">needs you</span><span class="when">3m</span>'),
  );
  assert.ok(markup.includes('class="node fold open" role="treeitem" data-id="f:moving"'));
  assert.ok(!markup.includes('role="group"'), "an opened fold holds nothing: its rows follow it");
});

it("opens a cell's row in place to what the cell opens to, and marks the one open deepest", () => {
  const markup = outline([line("A", { open: true })], { ...drawing, deepest: "A" });
  assert.ok(markup.includes('class="node cell open deepest"'));
  assert.ok(markup.includes('<div class="in" role="group"><a class="kid" href="#cell=SKIFF1">'));
  assert.ok(markup.includes('class="ways"'));
});

it("opens a machine's row to its cells a level in, and a fold with nothing to open says so", () => {
  const machine = line("m:kestrel", {
    kind: "machine",
    code: true,
    name: "kestrel",
    open: true,
    cell: null,
    kids: [line("m:kestrel/c:A", { open: true })],
    facts: ["ready"],
  });
  const markup = outline(
    [machine, line("more:found", { kind: "fold", open: null, cell: null })],
    drawing,
  );
  assert.ok(markup.includes('<span class="name code" translate="no">kestrel</span>'));
  assert.ok(markup.includes('data-id="m:kestrel/c:A" aria-level="2" aria-expanded="true"'));
  assert.ok(markup.includes('<button type="button" class="kid" tabindex="-1">'));
  assert.ok(
    markup.includes('<div class="deep" role="group">'),
    "a row inside opens a level deeper",
  );
  assert.ok(markup.includes('<p class="fact">ready</p>'));
  assert.ok(
    markup.includes('data-id="more:found" aria-level="1" aria-selected="false"'),
    "a fold that stands for no rows says neither open nor shut",
  );
});

it("draws what holds nothing to open as words alone, no row of the tree for the keys to step on", () => {
  const share = line("balance/m:kestrel", {
    kind: "share",
    code: true,
    name: "kestrel",
    says: "40% loaded",
    tone: "alert",
    open: null,
    cell: null,
  });
  const balance = line("balance", { kind: "balance", open: true, cell: null, kids: [share] });
  const markup = outline([balance], drawing);
  assert.ok(
    markup.includes('<div class="in" role="group"><p class="kid share"><span class="g">'),
    markup,
  );
  assert.ok(
    markup.includes(
      '<span class="name code" translate="no">kestrel</span><span class="says alert">40% loaded</span></p>',
    ),
    "it says what it did as a row",
  );
  assert.equal(markup.split('role="treeitem"').length - 1, 1, "only the row holding it is one");
  assert.ok(!markup.includes("balance/m:kestrel"), "so it goes by no id a press could open");
});

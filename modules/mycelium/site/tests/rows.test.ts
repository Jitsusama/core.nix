// How an opened cell and the outline's rows are put into markup: every word
// the node says made safe, what a cell is for and a plan's name marked as
// its quest's own words, a plan's steps a strip of bars, a row a link only
// where it leads somewhere, and the outline a tree a screen reader can walk.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Opened } from "../opened.ts";
import type { Line } from "../outline.ts";
import { escaped, hung, outline } from "../rows.ts";

/** A strip of bars as rows.ts draws one: how wide, then its ticked bars and its others. */
const BARS =
  /<svg class="bars" viewBox="0 0 (?<wide>\d+) 12"[^>]*>(?:<path class="ticked" d="(?<ticked>[^"]*)"\/>)?(?:<path d="(?<open>[^"]*)"\/>)?<\/svg>/u;

const opened: Opened = {
  id: "TERN02",
  name: "Mend <The> Sails",
  says: 'asks "which thread?" & waits',
  asks: true,
  when: "12m",
  purpose: 'Mends <the> seam & its "patches".',
  rows: [
    {
      kind: "document",
      what: "Mend the <Seam>",
      says: "plan · 7 of 12 steps",
      strip: { ticked: 7, steps: 12 },
      quoted: true,
      href: null,
    },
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

/** How many bars a strip in `markup` draws ticked and not, and how wide it is drawn. */
function strip(markup: string): { ticked: number; open: number; wide: number } {
  const drawn = BARS.exec(markup)?.groups;
  const count = (path: string | undefined): number => (path ?? "").split("M").length - 1;
  return {
    ticked: count(drawn?.["ticked"]),
    open: count(drawn?.["open"]),
    wide: Number(drawn?.["wide"]),
  };
}

/** The markup of a lone plan's row, `ticked` of `steps` steps ticked. */
const planned = (ticked: number, steps: number): string =>
  hung({
    ...opened,
    rows: [{ kind: "document", what: "A Plan", says: "", strip: { ticked, steps }, href: null }],
  });

// A quotation, since it is: a paragraph of the page's own standing free there would read as
// the page explaining itself, which an interface never does at rest.
it("writes what a cell is for under its name, quoted as its quest's words, and nothing for none", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes(
      '</h2><div class="in"><blockquote class="for" data-said-by="its quest">' +
        "Mends &lt;the&gt; seam &amp; its &quot;patches&quot;.</blockquote>",
    ),
    markup.slice(0, 400),
  );
  const bare = hung({ ...opened, purpose: "" });
  assert.ok(!bare.includes('class="for"'), "a cell with no purpose written was given a line");
  assert.ok(bare.includes('</h2><div class="in"><p class="kid">'), "or a gap where one would be");
});

it("draws a plan's row as words that lead nowhere: its name, a bar a step, then its count", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes('<span class="what" data-said-by="its quest">Mend the &lt;Seam&gt;</span>'),
    "a plan's name is its quest's words, marked so and made safe",
  );
  assert.ok(
    markup.includes('<span class="says steps"><svg class="bars" viewBox="0 0 82 12" width="82"'),
    markup,
  );
  assert.ok(
    markup.includes('</svg><span class="count">plan · 7 of 12 steps</span></span></p>'),
    "its count follows its bars",
  );
  assert.deepEqual(strip(markup), { ticked: 7, open: 5, wide: 82 });
  assert.ok(!markup.includes('<a class="kid" href="null"'), "a plan's row was made a link");
  assert.deepEqual(strip(planned(19, 19)), { ticked: 19, open: 0, wide: 131 });
  assert.deepEqual(strip(planned(0, 1)), { ticked: 0, open: 1, wide: 5 });
});

it("draws no strip for a document with no steps, and at most twenty bars for one with many", () => {
  const none = hung({
    ...opened,
    rows: [{ kind: "document", what: "Waxed or Plain", says: "research", href: null }],
  });
  assert.ok(
    none.includes('<span class="says steps"><span class="count">research</span></span>'),
    none,
  );
  assert.ok(!none.includes('<svg class="bars"'), "a document with no steps drew bars");
  assert.deepEqual(strip(planned(30, 60)), { ticked: 10, open: 10, wide: 138 });
  assert.deepEqual(strip(planned(1, 3400)), { ticked: 1, open: 19, wide: 138 }, "one ticked shows");
  assert.deepEqual(
    strip(planned(3399, 3400)),
    { ticked: 19, open: 1, wide: 138 },
    "one left shows",
  );
  assert.deepEqual(strip(planned(3400, 3400)), { ticked: 20, open: 0, wide: 138 });
  assert.deepEqual(strip(planned(0, 3400)), { ticked: 0, open: 20, wide: 138 });
});

it("hangs a cell's name, what it says and when, then its rows, its facts and its ways out", () => {
  const markup = hung(opened);
  const order = [
    'class="name"',
    'class="when">12m',
    'class="for"',
    "Mend the &lt;Seam&gt;",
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
  assert.ok(
    markup.includes('<span class="says code" translate="no"><bdi>~/src/harbour</bdi></span>'),
    "a folder is set apart from the line's direction, so the sheet can cut it at its start",
  );
  // An opened cell's facts ended a line on a dot, "context 12% of 1M ·", with the last
  // fact under it: a fact held its dot after it.
  assert.ok(
    markup.includes(
      '<p class="fact"><span class="part">waiting on you since 23:58</span>' +
        '<span class="sep" aria-hidden="true"> </span>' +
        '<span class="part"><span class="sep-said" aria-hidden="true">· </span>$1.20 today</span></p>',
    ),
    "each fact is a part of its own, and the dot a space between two, gone where a line breaks",
  );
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
  assert.ok(
    markup.includes(
      '<div class="in" role="group"><blockquote class="for" data-said-by="its quest">',
    ),
    "an opened row says what its cell is for first, as the map does",
  );
  assert.ok(markup.includes('<a class="kid" href="#cell=SKIFF1">'));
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
  assert.ok(
    markup.includes('<p class="fact"><span class="part">ready</span></p>'),
    "a lone fact has no dot",
  );
  assert.ok(
    markup.includes('data-id="more:found" aria-level="1" aria-selected="false"'),
    "a fold that stands for no rows says neither open nor shut",
  );
});

// A fold is a heading for the cells it stands for; the row counting the rest of a long list is
// one more row of that list, so the sheet tells the two apart.
it("marks the row that counts the rest of a list apart from a fold that heads one", () => {
  const markup = outline(
    [
      line("f:quiet", { kind: "fold", open: true, cell: null, name: "Waiting" }),
      line("more:f:quiet", { kind: "fold", open: false, cell: null, small: true }),
    ],
    drawing,
  );
  assert.ok(markup.includes('<div class="node fold open" role="treeitem" data-id="f:quiet"'));
  assert.ok(
    markup.includes('<div class="node fold small more" role="treeitem" data-id="more:f:quiet"'),
    markup,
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

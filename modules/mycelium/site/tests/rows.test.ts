// How an opened cell and the outline's rows are put into markup: every word
// the node says made safe; an opened cell's parts in the order the eye
// should meet them, what it asks and its ways out before all it holds and
// what is said aside last, a name's words parts of their own and a folder
// the line under its place; what a cell is for and a plan's name marked as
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

/** The dot between two parts of a run, its space or its letters, hidden from a screen reader. */
const DOT_HIDDEN = /class="sep(?:-said)?[^"]*" aria-hidden/u;

/** The folder the cell of these cases works in: a quote in it, which an attribute must not end on. */
const FOLDER = '~/src/the "harbour"';
const FOLDER_SAFE = "~/src/the &quot;harbour&quot;";

const opened: Opened = {
  id: "TERN02",
  name: "Mend <The> Sails",
  says: 'asks "which thread?" & waits',
  tone: "asks",
  stands: "",
  since: "since 23:58",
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
  ],
  asides: [
    {
      kind: "made",
      lead: "made by",
      named: [{ name: "Rig The Skiff", href: "#cell=SKIFF1" }],
      rest: "2h ago",
      note: "",
    },
    {
      kind: "talk",
      lead: "talks with",
      named: [
        { name: "Chart <The> Harbour", href: "#cell=HERON1" },
        { name: "Tar The Hull", href: "#cell=GULL01" },
      ],
      rest: "and 44 more",
      note: "9 notes this hour",
    },
    {
      kind: "place",
      lead: "",
      named: [{ name: "harbour", tree: "sails", href: "../code/#repo=harbour", title: FOLDER }],
      rest: "",
      note: "",
    },
  ],
  facts: ["context 12% of 1M", "", "$1.20 today"],
  ways: [{ href: "mycelium:cell/TERN02", words: "the launcher", key: "o" }],
};

/** Where each of `parts` first stands in `markup`, to say what order they come in. */
const placesOf = (markup: string, parts: readonly string[]): number[] =>
  parts.map((each) => markup.indexOf(each));

/** Whether `places` are all found, each after the one before it. */
const inOrder = (places: readonly number[]): boolean =>
  places.every((each, at) => each >= 0 && (at === 0 || each > (places[at - 1] ?? -1)));

it("makes safe every word the node says", () => {
  assert.equal(escaped(`<a href="x">&</a>`), "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;");
  const markup = hung(opened);
  assert.ok(markup.includes('<span class="name">Mend &lt;The&gt; Sails</span>'));
  assert.ok(
    markup.includes('<p class="ask asks">asks &quot;which thread?&quot; &amp; waits <span'),
    "what it asks is made safe",
  );
  assert.ok(
    markup.includes('<span class="w">Chart</span><span class="w"> &lt;The&gt;</span>'),
    "and a name said aside",
  );
  assert.ok(!markup.includes("<The>"));
  // A quote would end the attribute it is written in, and what followed it be read as markup.
  assert.ok(
    markup.includes(`<a href="../code/#repo=harbour" title="${FOLDER_SAFE}">`),
    "a folder with a quote in it is made safe where resting on its place says it",
  );
  assert.ok(
    markup.includes(`<bdi>${FOLDER_SAFE}</bdi>`) && !markup.includes(FOLDER),
    "and in the line under its place",
  );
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
it("writes what a cell is for after its ways out, quoted as its quest's words, and nothing for none", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes(
      '</a></p><blockquote class="for" data-said-by="its quest">' +
        `<span class="wrap">${worded("Mends", "&lt;the&gt;", "seam", "&amp;", "its", "&quot;patches&quot;.")}` +
        "</span></blockquote>",
    ),
    markup.slice(0, 600),
  );
  const bare = hung({ ...opened, purpose: "" });
  assert.ok(!bare.includes('class="for"'), "a cell with no purpose written was given a line");
  assert.ok(
    bare.includes('</a></p><p class="kid document">'),
    "or a gap where one would be: its plan's row follows its ways out",
  );
});

// What he read in his own window: the cell's title in a third of the row, what it asked of him
// the smallest words there, and its ties, its folder and its turns louder than both. The order
// is the markup's, so a screen reader and Tab meet the parts as the eye does.
it("says what a cell asks under its name, whole, with since when, before all else it holds", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes(
      '<h2 class="line"><span class="name">Mend &lt;The&gt; Sails</span>' +
        '<span class="when">12m</span></h2><div class="in">' +
        '<p class="ask asks">asks &quot;which thread?&quot; &amp; waits ' +
        '<span class="since">since 23:58</span></p><p class="ways">',
    ),
    `its name's line holds its name and its age, and what it asks is the line under it: ${markup.slice(0, 400)}`,
  );
  assert.ok(!markup.includes('class="says asks"'), "what it asks is said once, under its name");
  const stuck = hung({ ...opened, tone: "alert", says: "stuck, waiting to be resumed" });
  assert.ok(
    stuck.includes('<p class="ask alert">stuck, waiting to be resumed <span class="since">'),
    "one that is stuck says so there, in the alert's ink",
  );
  const undated = hung({ ...opened, since: "" });
  assert.ok(
    undated.includes("&amp; waits</p>") && !undated.includes('class="since"'),
    "one that never ended a turn says no since",
  );
});

it("gives a cell that asks nothing no line under its name and no room for one", () => {
  const quiet = hung({ ...opened, tone: "", since: "", stands: "waiting since 23:58" });
  assert.ok(!quiet.includes('class="ask'), "a cell that asks nothing was given a line for it");
  assert.ok(
    quiet.includes('</h2><div class="in"><p class="ways">'),
    "its ways out follow its name's line",
  );
  assert.ok(
    quiet.includes(
      '</span></p><p class="fact stands"><span class="part">waiting since 23:58</span></p>' +
        '<p class="fact"><span class="part">context 12% of 1M</span>',
    ),
    `how it stands is a quiet line of its own, after what is said aside and over its facts: ${quiet}`,
  );
  assert.ok(!quiet.includes("asks &quot;which"), "what its row says is said by how it stands");
  assert.ok(!hung(opened).includes('class="fact stands"'), "one that asks has no such line");
});

it("draws a plan's row as words that lead nowhere: its name, a bar a step, then its count", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes(
      `<span class="what" data-said-by="its quest">${worded("Mend", "the", "&lt;Seam&gt;")}</span>`,
    ),
    "a plan's name is its quest's words, marked so and made safe, each a part the sheet can hide",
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

it("hangs a cell's name and age, what it asks, its ways out, what it holds, and last what is said aside", () => {
  const markup = hung(opened);
  const places = placesOf(markup, [
    'class="name"',
    'class="when">12m',
    'class="ask asks"',
    'class="ways"',
    'class="for"',
    'class="kid document"',
    'class="aside made"',
    'class="aside talk"',
    'class="aside place"',
    'class="fact"',
  ]);
  assert.ok(inOrder(places), `a part is missing, or out of that order: ${places}`);
  assert.ok(
    markup.includes('<a href="mycelium:cell/TERN02" data-way="o">the launcher <kbd>o</kbd></a>'),
    "a way out wears its key inside it",
  );
  const pressed = placesOf(markup, ['data-way="o"', 'href="#cell=SKIFF1"', 'href="#cell=HERON1"']);
  assert.ok(inOrder(pressed), `Tab reaches its ways out before what is said aside: ${pressed}`);
});

/** A name as rows.ts writes one: each word a part of its own, the space before it inside it. */
const worded = (...words: string[]): string =>
  words.map((word, at) => `<span class="w">${at === 0 ? "" : " "}${word}</span>`).join("");

it("says who made a cell, who it talks with and where it works a line each, each name a link", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes(
      '<span class="said"><span class="named"><i>made by</i> <a href="#cell=SKIFF1">' +
        `<span class="cut">${worded("Rig", "The", "Skiff")}</span></a></span> ` +
        '<span class="rest"><i>2h ago</i></span></span></p>',
    ),
    "who made it leads to that cell, how it was made before its name and how long ago after",
  );
  assert.ok(
    markup.includes(
      '<span class="said"><span class="named"><i>talks with</i> <a href="#cell=HERON1">' +
        `<span class="cut">${worded("Chart", "&lt;The&gt;", "Harbour")}</span></a> ` +
        '<span class="sep-said">· </span>' +
        `<a href="#cell=GULL01"><span class="cut">${worded("Tar", "The", "Hull")}</span></a>` +
        '</span> <span class="rest"><i>and 44 more</i><span class="sep"> </span>' +
        '<span class="part"><span class="sep-said">· </span><i>9 notes this hour</i></span>' +
        "</span></span></p>",
    ),
    "each it talks with leads to that cell, the page's dot between two; apart, the rest and its notes",
  );
  assert.ok(
    markup.includes(
      '<span class="said code" translate="no"><span class="named">' +
        `<a href="../code/#repo=harbour" title="${FOLDER_SAFE}">` +
        '<span class="cut"><span class="part"><bdi>harbour</bdi></span><span class="sep"> </span>' +
        '<span class="part"><span class="sep-said">· </span><bdi>sails</bdi></span></span></a>' +
        "</span></span>",
    ),
    "where it works is its repository and its tree, as identifiers, and leads to the repository",
  );
  assert.equal(
    markup.split('class="kid').length - 1,
    1,
    "none of the three is a row: only its plan",
  );
});

// An opened cell's facts ended a line on a dot, "context 12% of 1M ·", with the last fact
// under it: a fact held its dot after it.
it("parts a thing's facts by a dot that is a space between two, gone where a line breaks", () => {
  const markup = hung(opened);
  assert.ok(
    markup.includes(
      '<p class="fact"><span class="part">context 12% of 1M</span>' +
        '<span class="sep"> </span>' +
        '<span class="part"><span class="sep-said">· </span>$1.20 today</span></p>',
    ),
    "each fact is a part of its own, and the dot a space between two, gone where a line breaks",
  );
  // Hidden, the two facts were read out as one word: "context 12% of 1M$1.20 today".
  assert.ok(
    !DOT_HIDDEN.test(markup),
    "neither the space nor the dot it says is hidden from a screen reader",
  );
  assert.ok(
    hung({ ...opened, facts: ["", "$1.20 today"] }).includes(
      '<p class="fact"><span class="part">$1.20 today</span></p>',
    ),
    "a lone fact has no dot",
  );
  assert.ok(markup.endsWith("$1.20 today</span></p></div>"), "and the facts are the last of it");
});

it("leaves out a line of facts, of ways or said aside that holds nothing", () => {
  const bare = hung({ ...opened, when: "", facts: [], ways: [], asides: [] });
  assert.ok(
    !(
      bare.includes('class="fact"') ||
      bare.includes('class="ways"') ||
      bare.includes('class="aside') ||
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
    markup.includes(
      `<span class="says asks"><span class="wrap">${worded("needs", "you")}</span></span>` +
        '<span class="when">3m</span>',
    ),
  );
  assert.ok(markup.includes('class="node fold open" role="treeitem" data-id="f:moving"'));
  assert.ok(!markup.includes('role="group"'), "an opened fold holds nothing: its rows follow it");
});

it("opens a cell's row in place to what the cell opens to, and marks the one open deepest", () => {
  const shut = outline([line("A", { says: "needs you", tone: "asks", when: "3m" })], drawing);
  assert.ok(
    shut.includes(
      `<span class="name">${worded("A")}</span><span class="says asks">` +
        `<span class="wrap">${worded("needs", "you")}</span></span>`,
    ),
    "a row at rest says what it asks beside its name, each in words the sheet can hide",
  );
  const markup = outline([line("A", { open: true, says: "needs you", tone: "asks", when: "3m" })], {
    ...drawing,
    deepest: "A",
  });
  assert.ok(markup.includes('class="node cell open whole deepest"'), markup.slice(0, 200));
  assert.ok(
    markup.includes(
      '<span class="name">A</span><span class="when">3m</span></button>' +
        '<div class="in" role="group"><p class="ask asks">',
    ),
    "opened, its own line is its name and its age, and what it asks is the line under it",
  );
  assert.ok(!markup.includes("needs you"), "what its row said is said by what it opens to");
  const places = placesOf(markup, ['class="ways"', 'class="for"', 'class="aside made"']);
  assert.ok(inOrder(places), `its ways out come before what it holds, as on the map: ${places}`);
  assert.ok(markup.includes('<a href="#cell=SKIFF1">'));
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
  assert.ok(
    markup.includes(
      '<span class="name code" translate="no">kestrel</span><span class="says"></span></button>',
    ),
    "a machine's row keeps what it says beside its name once open: it is no cell",
  );
  assert.ok(markup.includes('class="node machine open" role="treeitem" data-id="m:kestrel"'));
  assert.ok(
    markup.includes(
      'class="node cell open whole" role="treeitem" data-id="m:kestrel/c:A" aria-level="2" aria-expanded="true"',
    ),
    "a cell opened inside it leads with its name as any does",
  );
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

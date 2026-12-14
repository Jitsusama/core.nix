// The outline's rows as they are written to read as the map does: a cell
// that needs him one entry, its mark ringed, its name and what it asks
// each kept to two lines and its age last; a cell that asks nothing a line
// that says its machine, whole in the markup and cut by the sheet, with
// what it says kept for a screen reader; a group's count a figure and its
// cells a mark each after its line, drawn by how each stands and named as
// the map names its mark; and no chevron on any of them.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../rows.ts";
import { line } from "./line.ts";

const drawing = { opened: () => undefined, deepest: undefined };

/** A machine named as a lent one is, in 37 characters. */
const LENT = "skiff-harbour-lender-tern9-1796650461";

/** The first thing of the class `named` in `markup`, from its opening to the end of the row. */
const from = (markup: string, named: string): string => {
  const at = markup.indexOf(`class="${named}"`);
  assert.ok(at >= 0, `nothing of the class ${named} in ${markup.slice(0, 300)}`);
  return markup.slice(at);
};

// A cell's title was cut at 45 letters beside half an empty row, and what it asked wrapped
// beside it. One entry, read down: the mark, the name, what it asks, the age.
it("writes a cell that needs him as one entry: ringed mark, name, what it asks, age", () => {
  const says = "Which thread, the waxed or the plain?";
  const markup = outline(
    [line("A", { name: "Mend The Sails", says, tone: "asks", drawn: "idle", when: "5m" })],
    drawing,
  );
  const parts = ['class="ring asks"', 'class="name"', 'class="says asks"', 'class="when"'];
  const places = parts.map((each) => markup.indexOf(each));
  assert.ok(
    places.every((each, at) => each >= 0 && each > (places[at - 1] ?? -1)),
    `its parts stand in the order the eye meets them: ${places}`,
  );
  for (const named of ["name", "says asks"]) {
    assert.ok(
      from(markup, named).startsWith(`class="${named}"><span class="wrap"><span class="w">`),
      `its ${named} is words kept to two lines, cut only after them: ${from(markup, named)}`,
    );
  }
  assert.ok(!markup.includes('class="on '), "one that needs him says no machine");
});

// A machine's whole name in the mono was the heaviest thing in a list of cells.
it("says a quiet cell's machine last, whole in the markup and where it is rested on", () => {
  const quiet = { quiet: true, says: "in a turn", when: "2m" } as const;
  const markup = outline([line("A", { ...quiet, machine: LENT })], drawing);
  assert.ok(
    markup.includes(
      '<span class="says sr">in a turn</span>' +
        `<span class="on code" translate="no" title="${LENT}"><bdi>${LENT}</bdi></span>` +
        '<span class="when">2m</span>',
    ),
    `what it says is kept for a screen reader, then its machine, then its age: ${markup}`,
  );
  const odd = outline([line("A", { ...quiet, machine: 'a"<b>' })], drawing);
  assert.ok(
    odd.includes('title="a&quot;&lt;b&gt;"><bdi>a&quot;&lt;b&gt;</bdi>'),
    "a machine's name is a stranger's word, made safe where it is said and where it is rested on",
  );
  const none = outline([line("A", quiet)], drawing);
  assert.ok(!none.includes('class="on '), "a cell that names no machine has no room for one");
  const open = outline([line("A", { ...quiet, machine: LENT, open: true })], drawing);
  assert.ok(!open.includes('class="on '), "nor has an opened one, whose name leads its row");
});

it("says a machine's own name whole, set apart from the line that cuts it", () => {
  const row = { kind: "machine", code: true, name: LENT, cell: null, tone: "alert" } as const;
  const markup = outline([line(`m:${LENT}`, { ...row, says: "1 cell; unreachable" })], drawing);
  assert.ok(
    markup.includes(
      `<span class="name code" translate="no" title="${LENT}"><bdi>${LENT}</bdi></span>` +
        '<span class="says alert">1 cell; unreachable</span>',
    ),
    `its name, then why it wants tending, as a screen reader hears them: ${markup}`,
  );
});

// 118 of 122 cells were a number behind a chevron. A group's line draws a mark for each.
it("draws a group's cells as marks after its line, a link a cell, with no chevron", () => {
  const marks = [
    { cell: "A", name: "Mend <The> Sails", says: "Mend <The> Sails, at work", drawn: "moving" },
    { cell: "B b", name: "Tar The Hull", says: "Tar The Hull, waiting", drawn: "idle" },
    { cell: "calls@skiff", name: "Calls", says: "Calls, a receptor", drawn: "receptor" },
  ].map((each) => ({ ...each, tone: "" }) as const);
  const fold = { kind: "fold", cell: null, name: "At work", says: "3 cells", when: "1m" } as const;
  const markup = outline([line("f:moving", { ...fold, marks })], drawing);
  assert.ok(
    markup.includes(
      '<span class="g"></span><span class="name">At work</span>' +
        '<span class="says"><span class="n">3</span><span class="sr"> cells</span></span>' +
        '<span class="when">1m</span></button><span class="cells">',
    ),
    `no mark leads it, its count is a figure, and its marks follow its line: ${markup}`,
  );
  assert.ok(
    markup.includes(
      '<a class="moving" href="#cell=A" tabindex="-1" data-cell="A"' +
        ' aria-label="Mend &lt;The&gt; Sails, at work"></a>' +
        '<a class="idle" href="#cell=B%20b" tabindex="-1" data-cell="B b"' +
        ' aria-label="Tar The Hull, waiting"></a>' +
        '<a class="receptor" href="#cell=calls%40skiff" tabindex="-1" data-cell="calls@skiff"' +
        ' aria-label="Calls, a receptor"></a><span class="rest" hidden></span></span>',
    ),
    `a mark a cell, in their order, drawn by how each stands and no Tab stop: ${markup}`,
  );
  const ringed = outline(
    [line("f:quiet", { ...fold, marks: [{ ...marks[1], tone: "asks" }] })],
    drawing,
  );
  assert.ok(ringed.includes('<a class="idle asks" href='), "one that needs him wears its ring");
});

it("draws no marks for a row that stands for no cells, and parts no sentence", () => {
  const rest = { kind: "fold", cell: null, name: "And 4 more cells", small: true } as const;
  const markup = outline(
    [
      line("A", { quiet: true }),
      line("more:f:moving", rest),
      line("balance", { kind: "balance", cell: null, name: "Balance", says: "even" }),
    ],
    drawing,
  );
  assert.ok(!markup.includes('class="cells"'), markup);
  assert.ok(markup.includes('<span class="says">even</span>'), "a sentence is said as written");
  assert.ok(
    markup.includes('<span class="g"></span><span class="name">And 4 more cells</span>'),
    "the row that counts the rest wears no chevron either",
  );
});

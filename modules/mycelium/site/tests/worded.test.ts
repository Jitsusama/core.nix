// The words the page may cut, as rows.ts writes them: each a part of its
// own the sheet can hide whole, so a cut falls at a word's end. Held here:
// that a text a peer wrote is given no more parts than a line could ever
// show; that a stop ending a word goes with the word after it on one line,
// so no cut ends on a comma before its stops; that a cell's row inside a
// receptor, a husk or a machine, where it asks, is held to two lines as
// every row that asks is; and that why a machine wants tending, the page's
// own words, is never cut.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Opened, Row } from "../opened.ts";
import type { Line } from "../outline.ts";
import { hung, outline } from "../rows.ts";

/** The parts of `markup` that are words, each as the text it holds. */
const wordsOf = (markup: string): string[] =>
  [...markup.matchAll(/<span class="w">([^<]*)<\/span>/gu)].map((found) => found[1] ?? "");

/** The run of words the first thing of the class `named` in `markup` holds, as markup. */
const within = (markup: string, named: string): string => {
  const held = new RegExp(
    `class="${named}"[^>]*>(?:<span class="wrap">)?((?:<span class="w">[^<]*</span>)+)`,
    "u",
  ).exec(markup);
  assert.ok(held, `nothing of the class ${named} holds words in ${markup.slice(0, 300)}`);
  return held[1] ?? "";
};

const bare: Opened = {
  id: "calls@kestrel",
  name: "calls",
  says: "listening",
  tone: "",
  stands: "listening",
  since: "",
  when: "",
  purpose: "",
  rows: [],
  asides: [],
  facts: [],
  ways: [],
};

const cell = (more: Partial<Row>): Row => ({
  kind: "cell",
  what: "Mend The Sails",
  says: "in a turn",
  href: "#cell=TERN02",
  drawn: "moving",
  tone: "",
  ...more,
});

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

const drawing = { opened: () => undefined, deepest: undefined };

// `worded` made an element for each word of a text a peer or a model wrote, on fields the
// page never caps: a purpose of ten thousand words was ten thousand elements.
it("gives a text a part for each of its first words and one for all the rest, losing none", () => {
  const long = Array.from({ length: 400 }, (_, at) => `word${at}`).join(" ");
  for (const markup of [
    hung({ ...bare, purpose: long }),
    hung({ ...bare, rows: [cell({ says: long, tone: "asks" })] }),
    hung({ ...bare, rows: [cell({ what: long })] }),
    outline([line("A", { name: long, says: long })], drawing),
  ]) {
    const words = wordsOf(markup).filter((word) => word.includes("word"));
    const texts = markup.split(long.slice(0, 40)).length - 1;
    assert.ok(words.length <= 49 * 2, `${words.length} parts are made of one text of 400 words`);
    assert.ok(words.length >= 40, `only ${words.length} parts are made, so few are held`);
    assert.equal(texts, 0, "its first words are parts, not one run");
    assert.ok(
      words.join("").replaceAll(/\s+/gu, " ").includes("word398 word399"),
      "and its last words are still said",
    );
  }
  const short = hung({ ...bare, purpose: "Mend the sails, then tar the hull" });
  assert.deepEqual(
    wordsOf(within(short, "for")),
    ["Mend", " the", " sails,", " then", " tar", " the", " hull"],
    "a text of few words is a part a word, as it was",
  );
});

// "Live Sites As Real Code: Built By Nix, Fed By Sockets,...": a row's name cut after a word
// that ended in a comma kept the comma before its stops.
it("sets a stop that ends a word in the next word's part on one line, so no cut ends on it", () => {
  const name = "Built By Nix, Fed By Sockets: Linted; And Tested,";
  const row = outline([line("A", { name, says: "waiting, for its next word" })], drawing);
  assert.deepEqual(
    wordsOf(within(row, "name")),
    ["Built", " By", " Nix", ", Fed", " By", " Sockets", ": Linted", "; And", " Tested,"],
    "a row's name: each stop leads the part after it, and the last word keeps its own",
  );
  assert.equal(wordsOf(within(row, "name")).join(""), name, "and reads as it was written");
  assert.deepEqual(wordsOf(within(row, "says")), ["waiting", ", for", " its", " next", " word"]);
  const plan = hung({
    ...bare,
    rows: [{ kind: "document", what: "One Platform, Fed Live", says: "plan", href: null }],
  });
  assert.deepEqual(wordsOf(within(plan, "what")), ["One", " Platform", ", Fed", " Live"]);
  // Words kept to two lines may start their second at any part, and a line never starts
  // on a comma: there a stop stays with the word it ends.
  const asks = outline([line("A", { tone: "asks", says: "say go, or no" })], drawing);
  assert.deepEqual(wordsOf(within(asks, "says asks")), ["say", " go,", " or", " no"]);
});

// A cell's row inside an opened receptor or husk said what it asked in words with no part
// kept to two lines, so in the list it ran to as many lines as it took.
it("holds what a cell's row inside a thing open asks, or that it is stuck, to two lines, as every row that asks is", () => {
  for (const tone of ["asks", "alert"] as const) {
    const markup = hung({ ...bare, rows: [cell({ says: "which thread, of these?", tone })] });
    assert.ok(
      markup.includes(
        `<span class="says ${tone}"><span class="wrap"><span class="w">which</span>` +
          '<span class="w"> thread,</span>',
      ),
      `a row that ${tone === "asks" ? "asks" : "is stuck"} says it in words kept to two lines: ${markup}`,
    );
  }
  const quiet = hung({ ...bare, rows: [cell({})] });
  assert.ok(
    quiet.includes('<span class="says"><span class="w">in</span><span class="w"> a</span>'),
    "a quiet row's phrase is one line, cut at a word's end",
  );
});

// Why a machine wants tending is the page's own words, which are never cut: on a phone a
// machine with three faults said two lines of them and an ellipsis.
it("says why a machine or a builder wants tending whole, in no part a line could hide", () => {
  const why = "3 cells; unreachable; cpu short; disk nearly full; battery at 12%";
  const markup = outline(
    [
      line("m:kestrel", { kind: "machine", code: true, cell: null, says: why, tone: "alert" }),
      line("A", { says: "which thread?", tone: "asks" }),
    ],
    drawing,
  );
  assert.ok(
    markup.includes(`<span class="says alert">${why}</span>`),
    `a machine's trouble is words as written, which wrap whole: ${markup.slice(0, 400)}`,
  );
  assert.ok(
    markup.includes('<span class="says asks"><span class="wrap"><span class="w">which</span>'),
    "what a cell asks is its own words, held to two lines",
  );
});

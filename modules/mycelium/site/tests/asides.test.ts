// What an opened cell says aside, as it is decided and as it is written:
// who made it counted among those it talks with, or said as its maker
// where it is the one left, and what its talk came to; a name cut at a
// word's end, whole where it is rested on, and written as words the sheet
// can hide one at a time, the page's dot between two; a place as its
// repository and its tree; and the folder it works in, the line under it.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now } from "../model.ts";
import { type Aside, openedOf } from "../opened.ts";
import { hung } from "../rows.ts";
import { webOf } from "../web.ts";
import { reading } from "./reading.ts";

/** Every tag of a run of markup, to read the words it leaves. */
const TAGS = /<[^>]*>/gu;

/** A folder with a quote in it, which an attribute must not end on, and as it is made safe. */
const FOLDER = '~/src/the "harbour"';
const FOLDER_SAFE = "~/src/the &quot;harbour&quot;";

/** A line of two a cell talks with, and one of where it works. */
const TALK: Aside = {
  kind: "talk",
  lead: "talks with",
  named: [
    { name: "Chart <The> Harbour", href: "#cell=HERON1" },
    { name: "Tar The Hull", href: "#cell=GULL01" },
  ],
  rest: "and 44 more",
  note: "9 notes this hour",
};
const PLACE: Aside = {
  kind: "place",
  lead: "",
  named: [{ name: "harbour", tree: "sails", href: "../code/#repo=harbour", title: FOLDER }],
  rest: "",
  note: "",
};

/** A name as rows.ts writes one: each word a part of its own, the space before it inside it. */
const worded = (...words: string[]): string =>
  words.map((word, at) => `<span class="w">${at === 0 ? "" : " "}${word}</span>`).join("");

/** The markup of a cell opened to nothing but the lines `asides` it says aside. */
const said = (...asides: Aside[]): string =>
  hung({
    id: "TERN02",
    name: "Mend The Sails",
    says: "",
    tone: "",
    stands: "",
    since: "",
    when: "",
    purpose: "",
    rows: [],
    asides,
    facts: [],
    ways: [],
    acts: [],
  });

/** A tie between two cells heard at `at`, each end's notes this hour and today. */
const tie = (ends: readonly [string, string], more: Record<string, unknown> = {}) => ({
  ends,
  at: "2026-12-11T18:12:00Z",
  hour: [0, 0],
  today: [0, 0],
  strength: 0.2,
  ...more,
});

/** What the cell TERN01 says of its talk, in a realm of `others` it talks with as `ties` say. */
function talking(others: readonly string[], ties: readonly unknown[], maker = "") {
  const small = webOf(
    reading({
      cells: ["TERN01", ...others].map((name) => ({ name, type: "session" })),
      ties: ties as Now["ties"],
      made: maker === "" ? [] : [{ cell: "TERN01", by: maker }],
    }),
  );
  assert.ok(small);
  const talk = openedOf(small, "TERN01")?.asides.find((each) => each.kind === "talk");
  return [talk?.named.map((one) => one.href), talk?.rest, talk?.note];
}

// Who made a cell is named on the line above, so here it is counted, or said as its maker.
it("counts who made a cell among those it talks with, and says so where it is the one left", () => {
  const strong = (to: string, strength: number) => tie(["TERN01", to], { strength });
  assert.deepEqual(
    talking(["GULL01", "MAKER1"], [strong("GULL01", 0.3), strong("MAKER1", 0.9)], "MAKER1"),
    [["#cell=GULL01"], "and its maker", "last heard 6h ago"],
    "the one other it talks with is named, though its maker is the stronger tie",
  );
  assert.deepEqual(
    talking(
      ["GULL01", "HERON1", "WREN01", "MAKER1"],
      [strong("GULL01", 0.3), strong("HERON1", 0.5), strong("WREN01", 0.1), strong("MAKER1", 0.9)],
      "MAKER1",
    ),
    [["#cell=HERON1", "#cell=GULL01"], "and 2 more", "last heard 6h ago"],
    "past the two named, its maker is one of those counted",
  );
  assert.deepEqual(
    talking(["GULL01", "HERON1", "WREN01"], [strong("GULL01", 0.3), strong("HERON1", 0.5)]),
    [["#cell=HERON1", "#cell=GULL01"], "", "last heard 6h ago"],
    "one with no maker and two ties counts no more",
  );
});

it("says what a cell's talk came to this hour, else today, else when it last heard", () => {
  const noted = (more: Record<string, unknown>) =>
    talking(["GULL01", "HERON1"], [tie(["TERN01", "GULL01"], more), tie(["HERON1", "TERN01"])])[2];
  assert.equal(noted({ hour: [2, 3], today: [20, 30] }), "5 notes this hour", "both ends' notes");
  assert.equal(noted({ hour: [0, 1], today: [0, 1] }), "1 note this hour", "one is no plural");
  assert.equal(noted({ today: [1, 0] }), "1 note today", "none this hour: today's");
  assert.equal(noted({}), "last heard 6h ago", "none today: when it last heard");
  assert.equal(
    noted({ at: "2026-12-11T23:42:00Z" }),
    "last heard 30m ago",
    "by the latest of its ties",
  );
});

// Two names of a fleet's length were each cut where the line ran out, "Run The Trains Fr…":
// inside a word. A name's words are parts of their own, so the sheet hides a word whole.
it("writes a name said aside as words the sheet can hide one at a time, and reads as written", () => {
  const markup = said(TALK);
  const [, name = ""] = markup.split('<a href="#cell=HERON1">');
  const link = name.slice(0, name.indexOf("</a>"));
  assert.equal(
    link,
    `<span class="cut">${worded("Chart", "&lt;The&gt;", "Harbour")}</span>`,
    "each word is a part of its own, the space before it inside it, and no comma with the last",
  );
  assert.equal(
    link.replace(TAGS, ""),
    "Chart &lt;The&gt; Harbour",
    "and the name reads, and is copied, as it was written",
  );
  assert.ok(
    markup.includes('</a> <span class="sep-said">· </span><a href="#cell=GULL01">'),
    `two names are parted by the page's dot, said as a letter, so they read as a list: ${markup}`,
  );
  const [line = ""] = markup.split('<p class="aside talk">').slice(1);
  assert.equal(
    line.slice(0, line.indexOf("</p>")).replace(TAGS, ""),
    "talks with Chart &lt;The&gt; Harbour · Tar The Hull and 44 more · 9 notes this hour",
  );
});

// A name's box was as wide as its words uncut, so the room after a name the sheet cut was a
// word's or five, "Rig The Finch's…      Chart The Tern's Nets:…        and 30 more".
it("says a cell aside in twenty characters cut at a word's end, whole where it is rested on", () => {
  const long = "Chart The Harbour Before The Tide Turns";
  const small = webOf(
    reading({
      cells: [
        { name: "TERN01", type: "session" },
        { name: "HERON1", type: "session", title: long },
        { name: "GULL01", type: "session", title: "Tar The Hull" },
      ],
      ties: [
        tie(["TERN01", "HERON1"], { strength: 0.9 }),
        tie(["TERN01", "GULL01"]),
      ] as Now["ties"],
    }),
  );
  assert.ok(small);
  const whole = small.marks.get("HERON1")?.cell?.short ?? "";
  assert.ok(whole.length > 20, `the cell goes by ${whole}, which is no longer than a line holds`);
  const talk = openedOf(small, "TERN01")?.asides.find((each) => each.kind === "talk");
  assert.deepEqual(talk?.named, [
    { name: "Chart The Harbour...", href: "#cell=HERON1", title: whole },
    { name: "Tar The Hull", href: "#cell=GULL01" },
  ]);
});

// "A cell that has ended" is 21 characters and a cell is said aside in 20: a maker that had
// ended read "a cell that has...". The page's own words are never cut.
it("says a maker that has ended aside in the page's own words, whole", () => {
  const small = webOf(
    reading({
      cells: [{ name: "TERN01", type: "session" }],
      made: [{ cell: "TERN01", by: "ENDED0", how: "made" }],
      ties: [] as Now["ties"],
    }),
  );
  assert.ok(small);
  const made = openedOf(small, "TERN01")?.asides.find((each) => each.kind === "made");
  assert.deepEqual(
    made?.named,
    [{ name: "a cell that has ended", href: "#cell=ENDED0" }],
    "whole, with nothing left for resting on it to say",
  );
  assert.ok(hung(openedOf(small, "TERN01") as never).includes(" ended</span>"), "and written so");
});

// On a phone a place wrapped as written, and broke at a hyphen inside its tree's name.
it("writes a place as its repository and its tree, two parts the dot stands between", () => {
  const markup = said(PLACE);
  const [, place = ""] = markup.split('<span class="cut">');
  const parts = place.slice(0, place.indexOf("</a>"));
  assert.equal(
    parts,
    '<span class="part"><bdi>harbour</bdi></span><span class="sep"> </span>' +
      '<span class="part"><span class="sep-said">· </span><bdi>sails</bdi></span></span>',
    "each is whole, set apart from its line's direction, the one place it may break between them",
  );
  assert.equal(parts.replace(TAGS, ""), "harbour · sails", "and it reads as it did");
  const bare = said({ ...PLACE, named: [{ name: "harbour", href: "../code/#repo=harbour" }] });
  assert.ok(!bare.includes('class="sep"'), "a place in no tree has no dot after it");
});

// A phone and the keys rest on nothing, so a folder said only by resting on its place was
// said to neither. It is the line under its place, cut at its start by the sheet.
it("says the folder a cell works in under its place, set apart from its line's direction", () => {
  const markup = said(TALK, PLACE);
  assert.ok(
    markup.includes(
      `</a></span></span><span class="folder code" translate="no"><bdi>${FOLDER_SAFE}</bdi>` +
        "</span></p></div>",
    ),
    `the folder is the last of its place's line, its own letters in their order: ${markup}`,
  );
  assert.equal(
    markup.split(FOLDER_SAFE).length - 1,
    2,
    "it is said twice and no more: by resting on its place, and in the line under it",
  );
  const [talk = ""] = markup.split('<p class="aside ').slice(1);
  assert.ok(!talk.includes('class="folder'), "a line that names a cell has no folder under it");
  const unsaid = { name: "harbour", href: "../code/#repo=harbour" };
  const bare = said({ ...PLACE, named: [unsaid] });
  assert.ok(!bare.includes('class="folder'), "a cell that says no folder has no line for one");
});

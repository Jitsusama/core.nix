// A receptor's words: under its name on the map, and to a screen reader,
// how many cells listen to it, and those it fed in the last ten minutes
// said as talk is; and, once it is opened, who listens said aside in one
// quiet line under the cells it fed. A receptor talks with no one, so
// nothing says it does of cells that only listen.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Frame } from "../layout.ts";
import { openedOf } from "../opened.ts";
import { hung } from "../rows.ts";
import { cursorAsked, type Scene } from "../scene.ts";
import { described } from "../words.ts";
import { WHOLE } from "../view.ts";
import type { Web } from "../web.ts";
import { AT, realm, receptor, session } from "./heard.ts";

const DESK: Frame = {
  width: 1440,
  height: 900,
  phone: false,
  words: { left: 24, right: 1416, bottom: 165 },
};

/** One feeding of `cell` by the receptor of `source`. */
const fed = (source: string, cell: string) => ({ receptor: `${source}@kestrel`, cell, at: AT });

/** What stands under the name of the mark `id` of `web` with the keys on it, at a desk. */
function under(web: Web | undefined, id: string): string | undefined {
  assert.ok(web);
  const scene: Scene = {
    web,
    places: new Map(),
    frame: DESK,
    view: WHOLE,
    open: null,
    cursor: id,
    found: null,
    settled: true,
  };
  return cursorAsked(scene)?.sub;
}

/** What a screen reader hears of the mark `id` of `web`. */
function heard(web: Web | undefined, id: string): string {
  const mark = web?.marks.get(id);
  assert.ok(mark);
  return described(mark);
}

it("says under a receptor's name how many cells listen, never that it talks with them", () => {
  const web = realm();
  assert.deepEqual(
    [under(web, "mail@kestrel"), under(web, "calls@kestrel")],
    ["2 cells listen · nothing heard", "1 cell listens · nothing heard"],
    "cells that only listen are said to listen",
  );
  assert.equal(under(web, "BOTH01"), "talks with 0 cells · waiting", "a cell's line is as it was");
});

it("says those a receptor fed as talk, after who listens, and then no more", () => {
  const web = realm(
    [fed("mail", "MAIL01"), fed("calls", "NONE01"), fed("reviews", "NONE01")],
    [receptor("reviews"), receptor("calendar")],
  );
  assert.deepEqual(
    ["mail", "calls", "reviews", "calendar"].map((source) => under(web, `${source}@kestrel`)),
    [
      "2 cells listen · talks with 1 cell",
      "1 cell listens · talks with 1 cell",
      "talks with 1 cell · nothing heard",
      "no cell listens · nothing heard",
    ],
    "who listens, then whom it fed as main said a feeding, two parts at the most",
  );
});

it("says a receptor to a screen reader by who listens to it", () => {
  const web = realm([fed("mail", "MAIL01")], [receptor("calendar")]);
  assert.deepEqual(
    ["mail", "calls", "calendar"].map((source) => heard(web, `${source}@kestrel`)),
    [
      "mail, a receptor, 2 cells listen, talks with 1 cell",
      "calls, a receptor, 1 cell listens",
      "calendar, a receptor, no cell listens",
    ],
  );
  assert.equal(heard(web, "NONE01"), "NONE01, waiting, talks with no one");
});

it("opens a receptor to the cells it fed, and says aside who listens, two by name", () => {
  const more = ["MAIL02", "MAIL03"].map((name) => session(name, ["outside.mail"]));
  const web = realm([fed("mail", "MAIL03")], [...more, receptor("calendar")]);
  assert.ok(web);
  const opened = openedOf(web, "mail@kestrel");
  assert.deepEqual(
    opened?.rows.map((row) => row.what),
    ["MAIL03"],
    "its rows are the cells it fed, as they were",
  );
  assert.deepEqual(
    opened?.asides,
    [
      {
        kind: "heard",
        lead: "heard by",
        named: [
          { name: "BOTH01", href: "#cell=BOTH01" },
          { name: "MAIL01", href: "#cell=MAIL01" },
        ],
        rest: "and 2 more",
        note: "",
      },
    ],
    "who listens is one line said aside: two named, each leading to its cell, the rest counted",
  );
  assert.deepEqual(opened?.facts, ["1 cell took what it heard in the last ten minutes"]);
  assert.deepEqual(openedOf(web, "calendar@kestrel")?.asides, [], "a receptor none listens to");
  assert.ok(opened);
  const markup = hung(opened);
  assert.ok(
    markup.includes('<p class="aside heard">') && markup.includes("<i>heard by</i>"),
    `the line is drawn as one said aside, quiet: ${markup}`,
  );
  assert.ok(
    markup.indexOf('class="kid cell"') < markup.indexOf('class="aside heard"'),
    "under the cells it fed",
  );
});

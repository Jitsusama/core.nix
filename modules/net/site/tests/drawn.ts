// What the tests of the outline's markup share: the house drawn as a case
// has opened it, and the ways each case reads the markup, a row by its
// name, what it says on its own line, what it holds once open, its plain
// rows and its facts.

import assert from "node:assert/strict";
import { outline, type Shown } from "../draw.ts";
import { myceliumOf } from "../mycelium.ts";
import { idOf } from "../outline.ts";
import { IDS, records, reading, type Told } from "./house.ts";

const SHUT: Shown = { path: [], query: "" };
const UPSTAIRS = idOf("storey", IDS.upstairs);

/** The machine kestrel as mycelium sees it, with two cells, one waiting on Joel. */
const MYCELIUM = myceliumOf(
  [
    { key: "cell:SKIFF1", name: "SKIFF1", type: "session", machine: "kestrel", standing: "moving" },
    {
      key: "cell:TERN01",
      name: "TERN01",
      type: "session",
      machine: "kestrel",
      standing: "needs-you",
    },
  ],
  [{ key: "machine:kestrel", name: "kestrel" }],
);

// What each case reads the markup by.
const ROW_ID = /data-id="(?<id>[^"]*)"/u;
const ROW_LINE = /<(?<tag>a|button) [^>]*class="(?:line|kid)"[^>]*>(?<cells>.*?)<\/\k<tag>>/u;
const ROW_CLASSES = /^(?<classes>[a-z -]*)"/u;
const LIT_STOREY = /class="node floor[^"]* lit[ "]/u;

/** The outline of `these` as `shown`, drawn while net's feeds are live unless a case says not. */
function drawn(shown: Partial<Shown> = {}, these: readonly Told[] = records, live = true): string {
  return outline({ ...reading(these, MYCELIUM), live }, { ...SHUT, ...shown });
}

/** Each row `markup` draws, by its id: its markup up to the next row's. */
function rows(markup: string): Map<string, string> {
  const found = new Map<string, string>();
  for (const part of markup.split('<div class="node ').slice(1)) {
    const id = ROW_ID.exec(part)?.groups?.["id"] ?? "";
    found.set(id.replaceAll("&quot;", '"'), part);
  }
  return found;
}

/** The row named `id` in `markup`, which the case expects drawn. */
function row(markup: string, id: string): string {
  const found = rows(markup).get(id);
  assert.ok(found, `the outline drew no row ${id}`);
  return found;
}

/** The words `markup` draws, its marks and tags left out, a space where a tag stood. */
function words(markup: string): string {
  return markup
    .replaceAll(/<svg[\s\S]*?<\/svg>/gu, "")
    .replaceAll(/<[^>]*>/gu, " ")
    .replaceAll(/\s+/gu, " ")
    .trim();
}

/** What the row `part` says on its own line, the link or button pressed to open it. */
function said(part: string): string {
  const line = ROW_LINE.exec(part);
  assert.ok(line, `the row has no line of its own: ${part.slice(0, 80)}`);
  return words(line.groups?.["cells"] ?? "");
}

/** What the row `part` holds once open: the markup of its own block, to that block's end. */
function held(part: string): string {
  const from = part.indexOf('role="group">');
  assert.notEqual(from, -1, `the row holds nothing: ${part.slice(0, 80)}`);
  let depth = 1;
  for (const each of part.slice(from).matchAll(/<div\b|<\/div>/gu)) {
    depth += each[0] === "</div>" ? -1 : 1;
    if (depth === 0) {
      return part.slice(from, from + each.index);
    }
  }
  return part.slice(from);
}

/** The rows of `markup` that open nothing, each by its words: what is worth a look, a figure. */
function plainRows(markup: string): string[] {
  return [...markup.matchAll(/<p class="kid[^"]*"[^>]*>(?<cells>.*?)<\/p>/gu)].map((each) =>
    words(each.groups?.["cells"] ?? ""),
  );
}

/** A fact's pairs as the markup lists them. */
function pairs(markup: string): string[][] {
  return [...markup.matchAll(/<dt>(?<label>[^<]*)<\/dt><dd>(?<value>.*?)<\/dd>/gu)].map((each) => [
    each.groups?.["label"] ?? "",
    words(each.groups?.["value"] ?? ""),
  ]);
}

export { drawn, held, LIT_STOREY, pairs, plainRows, ROW_CLASSES, row, rows, said, UPSTAIRS, words };

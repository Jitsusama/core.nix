// What the page's foot says of where the grove was read and what couldn't be, and what the
// tab's title counts.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { footOf, tabOf } from "../head.ts";
import { type Feed, groveOf } from "../model.ts";

const NOW = Date.parse("2026-11-16T15:00:00Z");

/** A feed told only the daemon's reading, with `unread` from GitHub. */
function readingWith(unread: readonly string[]): Feed {
  const reading = {
    key: "reading",
    kind: "reading",
    machine: "kestrel",
    roots: ["/home/ada/src"],
    sources: [{ name: "github", what: "changes", unread }],
  };
  const kept = (records: readonly object[]): Held => {
    const held = new Held();
    held.took({ records });
    return held;
  };
  return {
    reading: kept([reading]),
    repository: kept([]),
    checkout: kept([]),
    tree: kept([]),
    change: kept([]),
    using: kept([]),
  };
}

it("says where the grove was read, and nothing more when everything was", () => {
  const grove = groveOf(readingWith([]), [], NOW);
  assert.equal(footOf(grove, undefined, []), "Read on kestrel.", "the foot said more");
});

it("says what couldn't be read in one sentence, the feeds unheard after the sources", () => {
  const grove = groveOf(readingWith(["github:owl/a: gone", "github:owl/b: gone"]), [], NOW);
  assert.equal(
    footOf(grove, undefined, ["the map"]),
    "Read on kestrel. Couldn't read owl/a and owl/b on github, gone; the map.",
    "the foot didn't join the reasons into one sentence",
  );
});

it("names the tab for the page, and counts what's worth a look when anything is", () => {
  const grove = groveOf(readingWith([]), [], NOW);
  assert.ok(grove !== undefined, "the reading drew no grove");
  assert.equal(tabOf(grove), "Code", "a quiet grove's tab said more than the page's name");
  const [repository] = grove.repositories;
  const worth = [1, 2].map((weight) => ({ weight, repository, says: "waits" }));
  // The count is all the tab reads, so what's worth a look needn't name a repository here.
  const busy = { ...grove, worth } as unknown as typeof grove;
  assert.equal(tabOf(busy), "Code: 2 things worth a look", "the tab didn't count them");
});

// Where Code's address lands, what landing there opens, and what the address
// says of what's open, over a grove of one repository with a tree today and
// one resting, and a second repository at rest.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { addressed, forgotten, landing, opening } from "../address.ts";
import type { Grove, Repository, Tree } from "../model.ts";
import { AT_REST, idOf } from "../outline.ts";

function tree(path: string, season: Tree["season"], url?: string): Tree {
  return {
    path,
    snapshot: false,
    branch: path.split("/").at(-1),
    commit: undefined,
    writtenAt: undefined,
    season,
    change:
      url === undefined
        ? undefined
        : {
            key: "change:github:owl/core#41",
            number: 41,
            title: "Grow",
            draft: false,
            url,
            checks: "passing",
            failed: [],
            review: "none",
          },
    cells: [],
  };
}

const core: Repository = {
  key: "github:owl/core",
  name: "core",
  owner: "owl",
  trunk: "main",
  writtenAt: undefined,
  checkouts: [],
  trees: [
    tree("/home/ada/trees/fresh", "today", "https://github.com/owl/core/pull/41"),
    tree("/home/ada/trees/old", "resting"),
  ],
  cutIn: "/home/ada/trees",
  changes: [],
  seasons: { today: 1, week: 0, resting: 1, gone: 0 },
  cells: [],
  joined: [],
  address: "#repo=owl%2Fcore",
};

// A repository nothing was written in this week, which the outline folds among those at rest.
const notes: Repository = {
  ...core,
  key: "github:owl/notes",
  name: "notes",
  trees: [tree("/home/ada/trees/shelved", "resting")],
  seasons: { today: 0, week: 0, resting: 1, gone: 0 },
  address: "#repo=owl%2Fnotes",
};

const grove: Grove = {
  machine: "kestrel",
  roots: [],
  unread: [],
  repositories: [core, notes],
  worth: [],
};
const NOW = Date.parse("2026-11-16T15:00:00Z");
const CORE = idOf("repository", core.key);
const NOTES = idOf("repository", notes.key);
const FRESH = idOf("tree", "/home/ada/trees/fresh");

it("lands a repository and a tree, by the address the page says or one typed bare", () => {
  assert.deepEqual(landing("#repo=owl%2Fcore", grove), {
    kind: "repository",
    key: "github:owl/core",
  });
  assert.deepEqual(landing("#repo=owl/core", grove), {
    kind: "repository",
    key: "github:owl/core",
  });
  assert.deepEqual(landing("#tree=%2Fhome%2Fada%2Ftrees%2Fold", grove), {
    kind: "tree",
    key: "github:owl/core",
    path: "/home/ada/trees/old",
  });
});

it("lands nowhere on an address naming nothing in the grove", () => {
  assert.equal(landing("#repo=owl%2Fnest", grove), undefined, "a repository not held landed");
  assert.equal(landing("#tree=%2Fnowhere", grove), undefined, "a tree not held landed");
  assert.equal(landing("#cell=E2ZIAQ", grove), undefined, "a cell landed on Code");
  assert.equal(landing("", grove), undefined, "a bare address landed");
  assert.equal(landing("#every", grove), undefined, "a place the page no longer has landed");
  assert.equal(landing("#tree=%E0%A4%A", grove), undefined, "a broken escape landed");
});

it("lands a tree whose folder holds an equals sign", () => {
  const odd = { ...core, trees: [tree("/home/ada/trees/a=b", "today")] };
  assert.equal(
    landing("#tree=%2Fhome%2Fada%2Ftrees%2Fa%3Db", { ...grove, repositories: [odd] })?.kind,
    "tree",
  );
  assert.equal(
    landing("#tree=/home/ada/trees/a=b", { ...grove, repositories: [odd] })?.kind,
    "tree",
  );
});

it("opens the repository landed on, and the tree inside it, each row holding the next", () => {
  const repository = opening({ kind: "repository", key: core.key }, grove, NOW);
  assert.deepEqual(repository.path, [CORE], "a repository didn't open alone");
  assert.deepEqual([...repository.unfolded], [], "an active repository opened a fold");
  const inside = opening(
    { kind: "tree", key: core.key, path: "/home/ada/trees/fresh" },
    grove,
    NOW,
  );
  assert.deepEqual(inside.path, [CORE, FRESH], "a tree didn't open inside its repository");
});

it("opens the fold of those at rest when what's landed on is among them, so it's seen", () => {
  const opened = opening({ kind: "repository", key: notes.key }, grove, NOW);
  assert.deepEqual(opened.path, [NOTES], "a repository at rest didn't open");
  assert.deepEqual([...opened.unfolded], [AT_REST], "its fold stayed shut over it");
});

it("says the innermost tree open, else the repository, and nothing at rest", () => {
  assert.equal(addressed([], grove), "", "a page at rest said an address");
  assert.equal(addressed([CORE], grove), "#repo=owl%2Fcore");
  const said = addressed([CORE, FRESH], grove);
  assert.equal(said, "#tree=%2Fhome%2Fada%2Ftrees%2Ffresh");
  assert.equal(landing(said, grove)?.kind, "tree", "the address said didn't land back");
  // A cell opened in a tree has no address of its own on Code, so the tree's stands.
  const cell = idOf("cell", FRESH, "E2ZIAQ");
  assert.equal(addressed([CORE, FRESH, cell], grove), said, "a cell moved the address");
  const change = idOf("change", core.key, "change:github:owl/core#41");
  assert.equal(addressed([CORE, change], grove), "#repo=owl%2Fcore", "a change moved the address");
});

const AT_REST_OPEN = new Set([AT_REST]);
const NOTHING: ReadonlySet<string> = new Set();

it("forgets nothing a reload opens again as it's open now", () => {
  const rest = { query: "", path: [], unfolded: NOTHING };
  assert.ok(!forgotten("", grove, rest, NOW), "a page at rest was forgotten");
  const open = { query: "", path: [CORE], unfolded: NOTHING };
  assert.ok(!forgotten("#repo=owl%2Fcore", grove, open, NOW), "an open repository was forgotten");
  const inside = { query: "", path: [CORE, FRESH], unfolded: NOTHING };
  const address = addressed(inside.path, grove);
  assert.ok(!forgotten(address, grove, inside, NOW), "an open tree was forgotten");
  const resting = { query: "", path: [NOTES], unfolded: AT_REST_OPEN };
  assert.ok(
    !forgotten("#repo=owl%2Fnotes", grove, resting, NOW),
    "a repository at rest, opened by its address, was forgotten",
  );
});

it("forgets what a reload won't open: a name found, a fold, a row below a tree", () => {
  const here = "#repo=owl%2Fcore";
  const open = { query: "", path: [CORE], unfolded: NOTHING };
  assert.ok(forgotten(here, grove, { ...open, query: "core" }, NOW), "a name found was kept");
  assert.ok(forgotten(here, grove, { ...open, unfolded: AT_REST_OPEN }, NOW), "a fold was kept");
  const season = new Set([idOf("fold", core.key, "resting")]);
  assert.ok(forgotten(here, grove, { ...open, unfolded: season }, NOW), "a season was kept");
  const cell = [CORE, FRESH, idOf("cell", FRESH, "E2ZIAQ")];
  const around = addressed(cell, grove);
  assert.ok(
    forgotten(around, grove, { query: "", path: cell, unfolded: NOTHING }, NOW),
    "a cell opened in a tree was kept, which its tree's address won't open",
  );
  assert.ok(forgotten("", grove, open, NOW), "a repository open under a bare address was kept");
  assert.ok(forgotten(here, undefined, open, NOW), "an address nothing read yet was kept");
});

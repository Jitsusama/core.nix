// What the outline says of each repository before it's opened: which are active and which at
// rest, the one phrase after a name, and how each row is named.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Cell, Change, Grove, Repository, Tree } from "../model.ts";
import {
  AT_REST,
  asksOf,
  foundIn,
  idOf,
  isActive,
  listedOf,
  partsOf,
  phraseOf,
} from "../outline.ts";

const NOW = Date.parse("2026-11-16T15:00:00Z");
const DAY = 24 * 60 * 60 * 1000;

function tree(name: string, season: Tree["season"]): Tree {
  return {
    path: `/home/ada/trees/${name}`,
    snapshot: false,
    branch: name,
    commit: undefined,
    writtenAt: undefined,
    season,
    change: undefined,
    cells: [],
    using: undefined,
  };
}

function change(checks: Change["checks"], review: Change["review"]): Change {
  return {
    key: `change:github:owl/core#${checks}-${review}`,
    title: "Grow",
    branch: "grow",
    draft: false,
    number: 41,
    url: "https://github.com/owl/core/pull/41",
    checks,
    failed: [],
    review,
  };
}

function cell(name: string, standing: string): Cell {
  return { name, title: "at work", standing, cwd: "/home/ada/src/core", networks: [] };
}

/** A repository at rest: three resting trees, nothing asked, nothing at work. */
const still: Repository = {
  key: "github:owl/core",
  name: "core",
  owner: "owl",
  trunk: "main",
  writtenAt: NOW - 30 * DAY,
  checkouts: [],
  trees: [tree("a", "resting"), tree("b", "resting"), tree("c", "resting")],
  cutIn: undefined,
  changes: [],
  seasons: { today: 0, week: 0, resting: 3, gone: 0 },
  cells: [],
  joined: [],
  using: undefined,
  address: "#repo=owl%2Fcore",
};

it("names a row by its kind and what tells it apart, and reads the name back", () => {
  const id = idOf("tree", '/home/ada/trees/a "b"');
  assert.deepEqual(partsOf(id), ["tree", '/home/ada/trees/a "b"'], "a name didn't read back");
  assert.notEqual(idOf("cell", "a", "b"), idOf("cell", "a,b"), "two rows shared a name");
  assert.deepEqual(partsOf("not a name"), [], "a name no row was given read as one");
  assert.deepEqual(partsOf('{"kind":"tree"}'), [], "an object read as a row's name");
  assert.deepEqual(partsOf(AT_REST), ["fold", "rest"], "the fold of those at rest is named apart");
});

it("calls a repository active for what was written, what asks, what runs or who works", () => {
  assert.ok(!isActive(still, NOW), "a repository with nothing moving was active");
  const written = { ...still, seasons: { ...still.seasons, week: 1 } };
  assert.ok(isActive(written, NOW), "a tree written this week left it at rest");
  const asked = { ...still, changes: [change("passing", "waiting")] };
  assert.ok(isActive(asked, NOW), "a change waiting on a review left it at rest");
  const running = { ...still, changes: [change("pending", "none")] };
  assert.ok(isActive(running, NOW), "checks running left it at rest");
  const worked = { ...still, cells: [cell("E2ZIAQ", "moving")] };
  assert.ok(isActive(worked, NOW), "a cell at work left it at rest");
  const merged = { ...still, changes: [change("passing", "none")] };
  assert.ok(!isActive(merged, NOW), "a change that asks nothing made it active");
});

it("reads a repository no tree was cut from by when it was itself written", () => {
  const bare = { ...still, trees: [], seasons: { today: 0, week: 0, resting: 0, gone: 0 } };
  assert.ok(!isActive(bare, NOW), "one written a month ago was active");
  assert.ok(isActive({ ...bare, writtenAt: NOW - DAY }, NOW), "one written yesterday was at rest");
  assert.ok(!isActive({ ...bare, writtenAt: undefined }, NOW), "one never written was active");
});

it("says what asks first, the most pressing first, and how many of each", () => {
  const busy: Repository = {
    ...still,
    cells: [cell("E2ZIAQ", "needs-you"), cell("Q3NEWS", "stuck"), cell("W9TIES", "moving")],
    changes: [
      change("failing", "none"),
      change("passing", "changes_asked"),
      change("passing", "waiting"),
      change("pending", "waiting"),
    ],
  };
  assert.deepEqual(asksOf(busy), [
    "2 cells wait on you",
    "a check fails",
    "a change was sent back",
    "2 changes wait on a review",
  ]);
  const phrase = phraseOf(busy, true);
  assert.equal(phrase.asks, asksOf(busy).join(", "), "the phrase didn't open on what asks");
  assert.equal(phrase.rest, "", "what happened was said besides what asks");
});

it("says what happened when nothing asks, and only how big one at rest is", () => {
  const today = { ...still, seasons: { today: 2, week: 1, resting: 0, gone: 0 } };
  assert.deepEqual(phraseOf(today, true), { asks: "", rest: "2 trees written today" });
  const week = { ...still, seasons: { today: 0, week: 1, resting: 2, gone: 0 } };
  assert.deepEqual(phraseOf(week, true), { asks: "", rest: "1 tree this week" });
  const worked = { ...still, cells: [cell("E2ZIAQ", "moving")] };
  assert.deepEqual(phraseOf(worked, true), { asks: "", rest: "1 cell at work" });
  const running = { ...still, changes: [change("pending", "none")] };
  assert.deepEqual(phraseOf(running, true), { asks: "", rest: "a change's checks run" });
  assert.deepEqual(phraseOf(still, false), { asks: "", rest: "3 trees" });
  // One at rest says nothing of what asks, since nothing does, or it wouldn't rest.
  const bare = { ...still, trees: [], checkouts: [] };
  assert.deepEqual(phraseOf(bare, false), { asks: "", rest: "0 checkouts" });
});

it("lists the active in their places, then those at rest, with when the last was written", () => {
  const active = { ...still, key: "github:owl/nest", name: "nest", cells: [cell("E", "moving")] };
  const older = { ...still, key: "github:owl/old", name: "old", writtenAt: NOW - 90 * DAY };
  const unwritten = { ...still, key: "github:owl/new", name: "new", writtenAt: undefined };
  const grove: Grove = {
    machine: "kestrel",
    roots: [],
    unread: [],
    repositories: [still, active, older, unwritten],
    worth: [],
  };
  const listed = listedOf(grove, NOW);
  assert.deepEqual(listed.active, [active], "the active weren't listed apart");
  assert.deepEqual(listed.resting, [still, older, unwritten], "those at rest left their places");
  assert.equal(listed.restedAt, NOW - 30 * DAY, "the newest at rest wasn't the last written");
  assert.equal(listedOf({ ...grove, repositories: [unwritten] }, NOW).restedAt, undefined);
});

it("finds repositories by any part of owner and name, in any case, in their places", () => {
  const nest = { ...still, key: "github:heron/nest", name: "nest", owner: "heron" };
  const grove: Grove = {
    machine: "kestrel",
    roots: [],
    unread: [],
    repositories: [still, nest],
    worth: [],
  };
  assert.deepEqual(foundIn(grove, " OWL/c "), [still], "an owner and a name didn't find it");
  assert.deepEqual(foundIn(grove, "e"), [still, nest], "a letter both hold left one out");
  assert.deepEqual(foundIn(grove, "wren"), [], "a name neither holds found one");
});

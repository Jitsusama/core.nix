// Which of a season's trees a repository opened lists before it counts the rest.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { listedOf, TREES_LISTED } from "../listed.ts";
import type { Tree } from "../model.ts";

/** A tree named `name`, written at `writtenAt`, a snapshot or not, a cell in it or not. */
function tree(name: string, writtenAt: number, snapshot = false, worked = false): Tree {
  return {
    path: `/home/ada/trees/${name}`,
    snapshot,
    branch: name,
    commit: undefined,
    writtenAt,
    season: "today",
    change: undefined,
    cells: worked
      ? [{ name: "wren", title: name, standing: "moving", cwd: "/", networks: [] }]
      : [],
    using: undefined,
  };
}

const names = (trees: readonly Tree[]): string[] => trees.map((each) => each.branch ?? "");

// Fourteen trees, the newest first, then three snapshots newer than any.
const plain = Array.from({ length: 14 }, (_, at) => tree(`t${at}`, 1000 - at));
const snapshots = ["s0", "s1", "s2"].map((name) => tree(name, 2000, true));

it("lists the newest twelve in their places, and no snapshot nothing works in", () => {
  const listed = listedOf([...plain, ...snapshots], undefined);
  assert.equal(listed.length, TREES_LISTED, `it listed ${names(listed).join(" ")}`);
  assert.deepEqual(names(listed), names(plain.slice(0, 12)), "the newest weren't listed first");
});

it("lists a tree a cell works in ahead of the newest, a snapshot among them", () => {
  const worked = [tree("old", 1, false, true), tree("pinned", 2, true, true)];
  const listed = names(listedOf([...plain, ...snapshots, ...worked], undefined));
  assert.equal(listed.length, TREES_LISTED, `it listed ${listed.join(" ")}`);
  assert.ok(listed.includes("old") && listed.includes("pinned"), `it left out ${listed}`);
});

it("lists a tree kept open besides, even one the season leaves out", () => {
  const keep = new Set(["/home/ada/trees/s1", "/home/ada/trees/t13"]);
  const listed = names(listedOf([...plain, ...snapshots], keep));
  assert.equal(listed.length, TREES_LISTED + 2, `it listed ${listed.join(" ")}`);
  assert.ok(listed.includes("s1") && listed.includes("t13"), "a tree kept open wasn't listed");
});

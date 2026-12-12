// What the network page makes of the mycelium node's cells and machines,
// told as the node's feed tells them: each record its key and kind.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { homeOf, myceliumOf } from "../mycelium.ts";

const machine = { key: "machine:skiff", kind: "machine", name: "skiff" };

const cell = (name: string, standing: string, on = "skiff", type = "session") => ({
  key: `cell:${name}`,
  kind: "cell",
  name,
  type,
  machine: on,
  standing,
});

it("a machine's cells are counted by how each stands, its own cells alone", () => {
  const cells = [
    cell("OSPREY", "needs-you"),
    cell("HERON", "moving"),
    cell("TERN", "moving"),
    cell("LOON", "quiet", "dory"),
  ];
  const [skiff] = myceliumOf(cells, [machine]).machines;
  assert.deepEqual(
    [...(skiff?.cells ?? [])],
    [
      ["needs-you", 1],
      ["moving", 2],
    ],
  );
});

it("the machine's own cell isn't one of the cells running on it", () => {
  const [skiff] = myceliumOf([cell("skiff", "quiet", "skiff", "machine")], [machine]).machines;
  assert.equal(skiff?.cells.size, 0);
});

it("a machine the node gave no name is left out", () => {
  assert.deepEqual(myceliumOf([], [{ key: "machine:dory", kind: "machine" }]).machines, []);
});

it("a machine's home is its place on the mycelium map", () => {
  assert.equal(homeOf("skiff"), "mycelium/#machine=skiff");
});

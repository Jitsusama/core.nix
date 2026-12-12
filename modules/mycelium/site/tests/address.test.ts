// Where the map's address points: a cell is home at #cell=<address>, a whole
// cell link lands as its address, and the addresses other pages link for a
// machine and a builder, which the map never draws, land on that one's row
// in the outline.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { addressed, landing, told } from "../address.ts";

it("lands a cell by its address, its whole link, and a receptor by its name", () => {
  assert.deepEqual(landing("#cell=TERN02"), { kind: "cell", id: "TERN02" });
  assert.deepEqual(landing("#cell=mycelium:cell/TERN02@kestrel"), { kind: "cell", id: "TERN02" });
  assert.deepEqual(landing("#cell=TERN02%40kestrel"), { kind: "cell", id: "TERN02" });
  assert.deepEqual(landing("#cell=calls%40kestrel"), { kind: "cell", id: "calls@kestrel" });
});

it("lands a machine, a builder, the balance and what was spent on their rows of the outline", () => {
  assert.deepEqual(landing("#machine=kestrel"), { kind: "row", id: "m:kestrel" });
  assert.deepEqual(landing("#machine=harbour%20basin"), { kind: "row", id: "m:harbour basin" });
  assert.deepEqual(landing("#builder=tern"), { kind: "row", id: "b:tern" });
  assert.deepEqual(landing("#balance"), { kind: "row", id: "balance" });
  assert.deepEqual(landing("#spend"), { kind: "row", id: "spend" });
});

it("lands nowhere for an address that names nothing the page is home to", () => {
  for (const hash of [
    "",
    "#",
    "#cell=",
    "#net=repo.harbour",
    "#cell=%E0%A4%A",
    "#cell",
    "#talk=A~B",
  ]) {
    assert.equal(landing(hash), undefined, `${JSON.stringify(hash)} should land nowhere`);
  }
});

it("holds a landing until the node has told of what it names", () => {
  const builder = { name: "tern", state: "running", systems: [], jobs: 16, lent: true, said: null };
  const before = { marks: new Set<string>(), now: { machines: [], builders: [] } };
  const after = {
    marks: new Set(["TERN02"]),
    now: { machines: [{ name: "kestrel" }], builders: [builder] },
  };
  for (const hash of ["#cell=TERN02", "#machine=kestrel", "#builder=tern"]) {
    const at = landing(hash);
    assert.ok(at !== undefined);
    assert.equal(told(at, before), false, `${hash} is not told of yet`);
    assert.equal(told(at, after), true, `${hash} is told of`);
  }
  for (const hash of ["#balance", "#spend"]) {
    const at = landing(hash);
    assert.ok(at !== undefined);
    assert.equal(told(at, before), true, `${hash} has a row whatever the node says`);
  }
});

it("says the open cell in the address, and nothing with none open", () => {
  assert.equal(addressed("TERN02"), "#cell=TERN02");
  assert.equal(addressed("calls@kestrel"), "#cell=calls%40kestrel");
  assert.equal(addressed(null), "");
  assert.deepEqual(landing(addressed("calls@kestrel")), { kind: "cell", id: "calls@kestrel" });
});

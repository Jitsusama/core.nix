// A cell's record says who its node found asking for it (`asked_by`),
// read off that node's own book, beside who its start said asked
// (`made_by`, asked.test.ts). These prove what the map keeps of the
// node's reading: a cell or the person, said apart from the start's
// word; none where the record names the cell itself or no shape the
// node says; read off the copy started latest; and hanging no cell.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { nowOf } from "../model.ts";

const AT = Date.parse("2026-11-19T01:00:00Z");

/** A cell's record as the node serves it, on `machine`, its fields as given. */
function record(name: string, machine: string, more: Record<string, unknown> = {}) {
  return { key: `cell:${name}`, kind: "cell", heard: AT, name, type: "session", machine, ...more };
}

/** The four watches the map waits on, the cells told `cells`. */
function told(cells: readonly object[]) {
  const heard = { network: new Held(), cell: new Held(), machine: new Held(), message: new Held() };
  heard.cell.took({ records: cells });
  return heard;
}

// Joel, 5 December 2026: the map shows which cell asked for which. Who
// a start said asked for it (`made_by`) is the asker's own word. From
// mycelium's 802nd main a cell's record also says who its node found
// asking, read off that node's own book (`asked_by`), which the map
// never read: it is said beside the start's word, never in its place,
// and hangs no cell.
it("a cell's record names who its node found asking, apart from who its start said", () => {
  const cells = [
    record("TERN01", "kestrel", { asked_by: { cell: "OSPREY" }, made_by: { cell: "SKIFF1" } }),
    record("GULL01", "kestrel", { asked_by: "person" }),
    record("KITE01", "kestrel", { asked_by: { cell: "FARAWAY" } }),
    record("HERON1", "kestrel"),
    record("osprey", "osprey"),
    record("SKIFF1", "skiff"),
  ];
  const now = nowOf(told(cells), AT);
  assert.deepEqual(now.found, [
    { cell: "TERN01", by: "osprey" },
    { cell: "GULL01", person: true },
    { cell: "KITE01", by: "FARAWAY" },
  ]);
  assert.deepEqual(
    now.made,
    [{ cell: "TERN01", by: "SKIFF1", asked: true }],
    "who a node found asking hangs no cell",
  );
});

it("a node found nobody asking where it names the cell itself or says no shape it says", () => {
  const cells = [
    record("GULL01", "kestrel", { asked_by: { cell: "gull01" } }),
    record("HERON1", "kestrel", { asked_by: "SKIFF1" }),
    record("HERON2", "kestrel", { asked_by: { cell: 7 } }),
    record("HERON3", "kestrel", { asked_by: null }),
    record("HERON4", "kestrel", { asked_by: { cell: "" } }),
    record("SKIFF1", "skiff"),
  ];
  assert.deepEqual(nowOf(told(cells), AT).found, []);
});

it("of two copies of a cell, who its node found asking is read off the copy started latest", () => {
  const stale = record("HERON1", "osprey", {
    key: "cell:HERON1@osprey",
    since: "2026-11-19T00:00:00Z",
    asked_by: { cell: "OSPREY" },
  });
  const moved = record("HERON1", "kestrel", { since: "2026-11-19T00:30:00Z" });
  const asker = record("OSPREY", "osprey");
  assert.deepEqual(nowOf(told([stale, moved, asker]), AT).found, []);
  assert.deepEqual(nowOf(told([moved, stale, asker]), AT).found, []);
});

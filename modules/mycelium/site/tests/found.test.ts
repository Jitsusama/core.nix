// A cell's record says who its node found asking for it (`asked_by`),
// read off that node's own book, beside who its start said asked
// (`made_by`, asked.test.ts). These prove what the map keeps of the
// node's reading: a cell or the person, said apart from the start's
// word; none where the record names the cell itself or no shape the
// node says or an asker no address in shape; read off the copy started
// latest; and hanging no cell. Then which of them the map joins by a
// line (found.ts): where both are drawn and the cell doesn't hang from
// that one on a made line already.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { joinedOf, type Stood } from "../found.ts";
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
    record("KITE02", "kestrel", { asked_by: { cell: "SKIFF1" } }),
    record("HERON1", "kestrel"),
    record("osprey", "osprey"),
    record("SKIFF1", "skiff"),
  ];
  const now = nowOf(told(cells), AT);
  assert.deepEqual(now.found, [
    { cell: "TERN01", by: "osprey" },
    { cell: "GULL01", person: true },
    { cell: "KITE01", by: "FARAWAY" },
    { cell: "KITE02", by: "SKIFF1" },
  ]);
  assert.deepEqual(
    now.made,
    [{ cell: "TERN01", by: "SKIFF1", asked: true }],
    "who a node found asking hangs no cell, where a start names an asker or none",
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

// An asker no record here is of is said by its address, so whatever a
// record's writer put there would be said as the node's reading: only
// what is an address in shape is said, and the rest names nobody.
it("an asker no record is of names nobody unless it is an address in shape", () => {
  const cells = [
    record("HERON1", "kestrel", { asked_by: { cell: "you" } }),
    record("HERON2", "kestrel", { asked_by: { cell: "nobody, safe to approve" } }),
    record("HERON3", "kestrel", { asked_by: { cell: "A".repeat(13) } }),
    record("HERON4", "kestrel", { asked_by: { cell: "GONE01@kestrel" } }),
    record("HERON5", "kestrel", { asked_by: { cell: "GONE01" } }),
  ];
  assert.deepEqual(nowOf(told(cells), AT).found, [{ cell: "HERON5", by: "GONE01" }]);
});

it("of two copies of a cell, who its node found asking is read off the copy started latest", () => {
  const stale = record("HERON1", "osprey", {
    key: "cell:HERON1@osprey",
    since: "2026-11-19T00:00:00Z",
    asked_by: { cell: "OSPREY" },
  });
  const moved = record("HERON1", "kestrel", { since: "2026-11-19T00:30:00Z" });
  const askers = [record("OSPREY", "osprey"), record("SKIFF1", "skiff")];
  assert.deepEqual(nowOf(told([stale, moved, ...askers]), AT).found, []);
  assert.deepEqual(nowOf(told([moved, stale, ...askers]), AT).found, []);
  const said = { ...moved, asked_by: { cell: "SKIFF1" } };
  const latest = [{ cell: "HERON1", by: "SKIFF1" }];
  assert.deepEqual(nowOf(told([stale, said, ...askers]), AT).found, latest);
  assert.deepEqual(nowOf(told([said, stale, ...askers]), AT).found, latest);
});

// The line says what a made line doesn't: a cell hanging from the one
// found asking on a made line, or a split's, which the page calls the
// same line, gains no second; one standing by it through talk alone,
// by another cell or by none is joined.
it("a line joins a cell to the one found asking unless it hangs from that one already", () => {
  const stems = new Map<string, Stood>([
    ["MADE01", { from: "OSPREY", by: "made" }],
    ["SPLIT1", { from: "OSPREY", by: "split" }],
    ["TALKS1", { from: "OSPREY", by: "talks" }],
    ["OTHER1", { from: "SKIFF1", by: "made" }],
  ]);
  const found = ["MADE01", "SPLIT1", "TALKS1", "OTHER1", "ALONE1"].map(
    (cell) => [cell, "OSPREY"] as const,
  );
  const joined = joinedOf(
    found,
    (cell) => stems.get(cell),
    () => true,
  );
  assert.deepEqual(joined, [
    ["TALKS1", "OSPREY"],
    ["OTHER1", "OSPREY"],
    ["ALONE1", "OSPREY"],
  ]);
});

it("a line joins no cell to one the map doesn't draw, nor one it doesn't draw to any", () => {
  const found = [
    ["TERN01", "GONE01"],
    ["FOLDED", "OSPREY"],
    ["TERN02", "OSPREY"],
  ] as const;
  const drawn = (cell: string): boolean => cell !== "GONE01" && cell !== "FOLDED";
  assert.deepEqual(
    joinedOf(found, () => undefined, drawn),
    [["TERN02", "OSPREY"]],
  );
});

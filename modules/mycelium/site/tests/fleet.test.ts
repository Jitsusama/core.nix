// The made-up fleet is the size and shape it says, and reads as the page
// reads a node: the names long, the asks a sentence or two, fifty machines
// and one of them in trouble. The live test's layout cases stand on it, so
// a change that shrinks it to short names fails here first.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { cellsOf } from "../cells.ts";
import { troublesOf } from "../foot.ts";
import { type Now, nowOf } from "../model.ts";
import { outlineOf } from "../outline.ts";
import { webOf } from "../web.ts";
import { FLEET, fleetAddress, fleetTold, HOME, TROUBLED } from "./fleet.ts";
import { AT } from "./realm.ts";

/** The fleet as the page reads it, each kind told whole to its own watch. */
function read(): Now {
  const told = fleetTold();
  const held = (kind: string): Held => {
    const watch = new Held();
    watch.took({ records: told[kind] ?? [] });
    return watch;
  };
  return nowOf(
    {
      cell: held("cell"),
      machine: held("machine"),
      builder: held("builder"),
      tie: held("tie"),
      fed: held("fed"),
      forage: held("forage"),
    },
    AT,
  );
}

const now = read();

it("holds a fleet's cells, nearly all named in a long line, and nine that ask in a sentence", () => {
  const cells = cellsOf(now);
  assert.equal(cells.length, FLEET.cells);
  const long = cells.filter((cell) => cell.short.length >= 40 && cell.short.length <= 75);
  assert.equal(long.length, 120, "120 names of 40 to 75 characters");
  assert.equal(new Set(cells.map((cell) => cell.short)).size, FLEET.cells, "no two named alike");
  assert.ok(
    cells.every((cell) => cell.named === "window"),
    "each named whole by its window, as a real fleet's are, and none cut to a few words",
  );
  const asking = cells.filter((cell) => cell.standing === "asks");
  assert.equal(asking.length, FLEET.needs);
  const asks = asking.map((cell) => cell.wants?.length ?? 0).sort((one, other) => one - other);
  assert.ok((asks[0] ?? 0) >= 60 && (asks.at(-1) ?? 0) <= 160, `what they ask: ${asks}`);
  assert.ok((asks.at(-1) ?? 0) >= 150, "one asks in all the words a node passes");
  const folders = cells.map((cell) => cell.cwd?.length ?? 0);
  assert.ok(Math.max(...folders) > 130, "one works deep in a tree, a path longer than any row");
  assert.ok(
    cells.every((cell) => (cell.branch?.length ?? 0) > 40),
    "and each tree is named in a line of its own",
  );
});

it("holds fifty machines, the lent ones named in 37 characters, one in trouble with a cell on it", () => {
  assert.equal(now.machines.length, FLEET.machines);
  const names = now.machines.map((machine) => String(machine["name"]));
  assert.equal(names.filter((name) => name.length === 37).length, FLEET.machines - 1);
  assert.ok(names.includes(HOME));
  assert.deepEqual(troublesOf(now), [{ key: `m:${TROUBLED}`, name: TROUBLED, why: "unreachable" }]);
});

it("keeps plans whose titles run past a row, and a purpose as long as a node says one", () => {
  const titles = now.forages.flatMap((each) => each.documents.map((kept) => kept.title.length));
  assert.ok(Math.max(...titles) > 90, `the longest title is ${Math.max(...titles)}`);
  assert.ok(now.forages.some((each) => each.documents.length === 3));
  assert.ok(now.forages.some((each) => each.purpose.length > 260));
});

it("reads as an outline: who needs him, the machine in trouble in a phrase, then the folds", () => {
  const web = webOf(now);
  assert.ok(web);
  const lines = outlineOf(now, web, { path: [], unfolded: new Set(), query: "", named: null });
  const needing = lines.slice(0, FLEET.needs);
  assert.ok(needing.every((each) => each.kind === "cell" && each.tone === "asks"));
  assert.equal(needing[0]?.id, `c:${fleetAddress(0)}`, "the busiest of them first");
  assert.deepEqual(
    lines.slice(FLEET.needs).map((each) => [each.id, each.says]),
    [
      [`m:${TROUBLED}`, "1 cell; unreachable"],
      ["f:moving", "27 cells"],
      ["f:quiet", "72 cells"],
      ["f:dormant", "23 cells"],
      ["balance", "not read"],
      ["spend", "$1,009 at list prices"],
    ],
  );
  assert.ok(web.pairs.length > 350, `a real day's talk: ${web.pairs.length} pairs`);
  const busiest = Math.max(...[...web.marks.values()].map((mark) => mark.degree));
  assert.ok(busiest >= 40, `one cell an end of ${busiest} pairs`);
});

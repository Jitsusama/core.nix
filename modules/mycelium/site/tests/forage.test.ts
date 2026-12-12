// What the map reads of a cell's forage, as the node tells one (its `forage`
// kind): the purpose its quest states and the documents it keeps for it,
// plans first, each with how many of its steps are ticked. A forage is a
// stranger's words, so these prove a purpose that shows nothing reads as
// none, one past the node's own length is cut, and a count that is no
// count reads as no steps.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { foragesOf } from "../forage.ts";
import { nowOf } from "../model.ts";

const AT = Date.parse("2026-12-12T00:12:00Z");

const plan = {
  id: "PLAN-20261212-SEAM",
  kind: "plan",
  title: "Mend the Seam",
  stage: "build",
  ticked: 7,
  open: 5,
};
const report = {
  id: "REPT-20261212-PATCH",
  kind: "report",
  title: "Where the Patch Held",
  stage: "concluded",
  ticked: 1,
  open: 0,
};

/** A forage as the node serves it, for `cell`, with `more` over its fields. */
function forage(cell: string, more: Record<string, unknown> = {}) {
  return {
    key: `forage:${cell}`,
    kind: "forage",
    heard: AT,
    cell,
    purpose: "Mends the torn seam of the mainsail.",
    documents: [plan],
    lineage: { started_by: null, parent: null },
    ...more,
  };
}

/** A watch told `records` whole. */
function told(records: readonly object[]): Held {
  const held = new Held();
  held.took({ records });
  return held;
}

it("reads a cell's purpose and each plan it keeps, with its steps ticked and in all", () => {
  assert.deepEqual(foragesOf(told([forage("TERN01")])), [
    {
      cell: "TERN01",
      purpose: "Mends the torn seam of the mainsail.",
      documents: [{ kind: "plan", title: "Mend the Seam", ticked: 7, steps: 12 }],
      lineage: { started_by: null, parent: null },
    },
  ]);
});

it("lists plans first, then research, briefs and reports, each kind as the node told them", () => {
  const second = { ...plan, id: "PLAN-20261212-JIB", title: "Stitch the Jib", ticked: 19, open: 0 };
  const research = { id: "RSCH-20261212-WAX", kind: "research", title: "Waxed or Plain" };
  const log = { id: "LOGS-20261212-DAY", kind: "log", title: "The Day's Log" };
  const [read] = foragesOf(
    told([forage("TERN01", { documents: [log, report, research, plan, second] })]),
  );
  assert.deepEqual(
    read?.documents.map((each) => [each.kind, each.title, each.ticked, each.steps]),
    [
      ["plan", "Mend the Seam", 7, 12],
      ["plan", "Stitch the Jib", 19, 19],
      ["research", "Waxed or Plain", 0, 0],
      ["report", "Where the Patch Held", 1, 1],
      ["log", "The Day's Log", 0, 0],
    ],
  );
});

it("names a document with no title by its id, and passes over one with no id", () => {
  const [read] = foragesOf(
    told([
      forage("TERN01", {
        documents: [{ id: "PLAN-20261212-BARE", kind: "plan" }, { kind: "plan", title: "Lost" }, 7],
      }),
    ]),
  );
  assert.deepEqual(read?.documents, [
    { kind: "plan", title: "PLAN-20261212-BARE", ticked: 0, steps: 0 },
  ]);
});

it("reads a count that is no count as none, and a part of a step as no step", () => {
  const odd = (ticked: unknown, open: unknown) => ({ ...plan, ticked, open });
  const [read] = foragesOf(
    told([
      forage("TERN01", {
        documents: [odd(-3, 4), odd("7", null), odd(2.9, 1.2), odd(Number.NaN, 3)],
      }),
    ]),
  );
  assert.deepEqual(
    read?.documents.map((each) => [each.ticked, each.steps]),
    [
      [0, 4],
      [0, 0],
      [2, 3],
      [0, 3],
    ],
  );
});

it("reads a purpose that shows nothing as none written", () => {
  const purposes = [null, "", "   \n\t ", "\u200b\u2060\u00ad", "\u2800", 7, "\u06dd"];
  const read = foragesOf(
    told(purposes.map((purpose, at) => forage(`TERN0${at}`, { purpose, documents: [] }))),
  );
  assert.deepEqual(
    read.map((each) => each.purpose),
    ["", "", "", "", "", "", "\u06dd"],
    "only a mark that draws a glyph is a purpose written",
  );
});

it("keeps a purpose's own lines and capitals, since the page cuts it, and trims its ends", () => {
  const quoted = '  Joel said: "MEND THE SEAM.\nThen the jib.\nThen rest."  ';
  const [read] = foragesOf(told([forage("TERN01", { purpose: quoted })]));
  assert.equal(read?.purpose, quoted.trim());
});

it("cuts a purpose past the node's own 280 characters, three full stops after what it keeps", () => {
  const long = `${"Mend the seam and ".repeat(40)}rest.`;
  const [read] = foragesOf(told([forage("TERN01", { purpose: long })]));
  assert.equal([...(read?.purpose ?? "")].length <= 280, true, "it was left past the length");
  assert.equal(read?.purpose, `${long.slice(0, 277).trimEnd()}...`);
  const sails = "\u26f5".repeat(300);
  const [drawn] = foragesOf(told([forage("TERN01", { purpose: sails })]));
  assert.equal(drawn?.purpose, `${"\u26f5".repeat(277)}...`, "a character was cut in two");
  const whole = "a".repeat(280);
  assert.equal(foragesOf(told([forage("A", { purpose: whole })]))[0]?.purpose, whole);
});

it("passes over a forage naming no cell, and reads a lineage that is none as empty", () => {
  const read = foragesOf(
    told([
      { key: "forage:?", kind: "forage", purpose: "Nobody's." },
      forage("TERN01", { lineage: "SKIFF1", documents: "none" }),
    ]),
  );
  assert.deepEqual(read, [
    { cell: "TERN01", purpose: "Mends the torn seam of the mainsail.", documents: [], lineage: {} },
  ]);
});

it("a reading holds each forage that says something, without its lineage, and none unserved", () => {
  const cells = new Held();
  cells.took({ records: [] });
  const heard = { cell: cells, machine: new Held() };
  assert.deepEqual(nowOf(heard, AT).forages, [], "a node that serves no forage gave some");
  const forages = told([
    forage("TERN01"),
    forage("TERN02", { purpose: null, documents: [] }),
    forage("TERN03", { purpose: "Counts the cleats\u2026", documents: [] }),
  ]);
  assert.deepEqual(nowOf({ ...heard, forage: forages }, AT).forages, [
    {
      cell: "TERN01",
      purpose: "Mends the torn seam of the mainsail.",
      documents: [{ kind: "plan", title: "Mend the Seam", ticked: 7, steps: 12 }],
    },
    { cell: "TERN03", purpose: "Counts the cleats...", documents: [] },
  ]);
});

// Whether the map reaches every cell the node holds, as the page says it
// when opened with `?reach`: a cell with no mark, a session named only by
// where it runs, a cell with no line to its maker, and one drawn talking
// with no one though it talks. Laid out by talk, the answer says so.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now } from "../model.ts";
import { asked, reachOf } from "../reach.ts";
import { type Web, webOf } from "../web.ts";
import { realm } from "./realm.ts";

const AT = "2026-12-12T00:12:00.000Z";

/** A reading of `more` and nothing else. */
const reading = (more: Partial<Now>): Now => ({
  at: AT,
  cells: [],
  machines: [],
  builders: [],
  balance: null,
  ties: [],
  fed: [],
  made: [],
  forages: [],
  ...more,
});

const session = (name: string, more: object = {}) => ({
  name,
  type: "session",
  title: `Work of ${name}`,
  ...more,
});

/** What the page drew of `now`: its web, every mark placed but those `left` out. */
function drawing(now: Now, left: readonly string[] = []): { web: Web; placed: Set<string> } {
  const web = webOf(now);
  assert.ok(web);
  return { web, placed: new Set([...web.marks.keys()].filter((id) => !left.includes(id))) };
}

it("reaches every cell of the drawing's realm, and says it was laid out by talk", () => {
  const { now } = realm();
  const reach = reachOf(now, drawing(now));
  assert.deepEqual(
    [reach.by, reach.cells, reach.count, reach.failures, reach.at],
    ["talk", 247, 0, [], now.at],
  );
  assert.equal(reach.talk, now.ties?.length);
});

it("misses a cell with no mark on the map, and tells the cell itself", () => {
  const now = reading({ cells: [session("TERN01"), session("TERN02")] });
  assert.deepEqual(reachOf(now, drawing(now, ["TERN02"])).failures, [
    { cell: "TERN02", orchestration: null, owner: "TERN02", why: "unreachable" },
  ]);
});

it("misses a cell with no name, said by the machine that listed it, and tells nobody", () => {
  const now = reading({ cells: [{ type: "session", machine: "kestrel" }, { type: "session" }] });
  const reach = reachOf(now, drawing(now));
  assert.deepEqual(reach.failures, [
    { cell: "a cell with no name on kestrel", orchestration: null, why: "unreachable" },
    { cell: "a cell with no name", orchestration: null, why: "unreachable" },
  ]);
  assert.equal(reach.cells, 2);
});

it("misses a session named only by where it runs, and tells the cell that made it", () => {
  const bare = { name: "BARE01", type: "session", machine: "kestrel", cwd: "/world" };
  const lone = { name: "BARE02", type: "session", machine: "kestrel" };
  const receptor = { name: "calls@kestrel", type: "receptor", machine: "kestrel" };
  const now = reading({
    cells: [bare, lone, receptor, session("MAKER1")],
    made: [{ cell: "BARE01", by: "MAKER1" }],
  });
  assert.deepEqual(reachOf(now, drawing(now)).failures, [
    { cell: "BARE01", orchestration: null, owner: "MAKER1", why: "unnamed" },
    { cell: "BARE02", orchestration: null, why: "unnamed" },
  ]);
});

it("misses a cell drawn with no line to the cell the node says made it", () => {
  const now = reading({
    cells: [session("MADE01"), session("MADE02"), session("MAKER1")],
    made: [
      { cell: "MADE01", by: "MAKER1" },
      { cell: "MADE02", by: "ENDED1" },
    ],
  });
  assert.deepEqual(reachOf(now, drawing(now)).failures, [], "a husk is a maker drawn");
  const unlined = { ...drawing(now), web: { ...drawing(now).web, makings: [] } };
  assert.deepEqual(
    reachOf(now, unlined).failures.map((each) => [each.cell, each.why, each.owner]),
    [
      ["MADE01", "apart from its maker", undefined],
      ["MADE02", "apart from its maker", undefined],
    ],
  );
  assert.deepEqual(
    reachOf(now, drawing(now, ["ENDED1"])).failures.map((each) => [each.cell, each.why]),
    [["MADE02", "apart from its maker"]],
    "a maker with no place is no maker drawn",
  );
});

it("misses a cell drawn talking with no one though the node ties it to a cell drawn", () => {
  const tie = {
    ends: ["TERN01", "TERN02"] as const,
    at: AT,
    hour: [1, 1],
    today: [1, 1],
    strength: 1,
  };
  const now = reading({
    cells: [session("TERN01"), session("TERN02"), session("TERN03")],
    ties: [tie],
  });
  assert.deepEqual(reachOf(now, drawing(now)).failures, []);
  const { web, placed } = drawing(now);
  const silent = new Map([...web.marks].map(([id, mark]) => [id, { ...mark, degree: 0 }]));
  assert.deepEqual(reachOf(now, { web: { ...web, marks: silent }, placed }).failures, [
    { cell: "TERN01", orchestration: null, why: "alone though it talks" },
    { cell: "TERN02", orchestration: null, why: "alone though it talks" },
  ]);
  const faded = reading({ ...now, ties: [{ ...tie, strength: 0 }] });
  const quiet = drawing(faded);
  assert.deepEqual(reachOf(faded, quiet).failures, [], "a tie faded to nothing is no talk");
});

it("judges a cell two machines list once, and says no ties where the node says none", () => {
  const now = reading({
    cells: [session("MOVE01", { machine: "osprey" }), session("MOVE01", { machine: "kestrel" })],
  });
  const reach = reachOf(now, drawing(now));
  assert.deepEqual([reach.cells, reach.count, reach.talk], [1, 0, 0]);
  const unheard = { ...now, ties: null };
  assert.equal(reachOf(unheard, drawing(now)).talk, null);
});

it("is asked for by ?reach in the address, whatever else it holds", () => {
  assert.deepEqual(["?reach", "?x=1&reach", "?reach=1", "", "?reaching"].map(asked), [
    true,
    true,
    true,
    false,
    false,
  ]);
});

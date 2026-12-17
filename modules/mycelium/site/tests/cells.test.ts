// Each cell as the page holds it, read off its record: how it stands, what
// it is called, where it runs and works, and what it has used. A record is
// untyped JSON from another program, so a field of another kind reads as
// none.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { cellsOf } from "../cells.ts";

/** The cells of `cells` on machines of no basin. */
const read = (cells: readonly object[], machines: readonly object[] = []) =>
  cellsOf({ cells: cells as never, machines: machines as never });

it("reads a session: its name, how it stands, what it asks, where it works and what it used", () => {
  const [cell] = read([
    {
      name: "TERN02",
      type: "session",
      machine: "kestrel",
      title: "Mend the Sails",
      window: "π - Mend The Sails - harbour",
      standing: "needs-you",
      doing: "Ask which thread to use",
      asks: "Which thread: the waxed or the plain?",
      since: "2026-11-16T09:20:00Z",
      repo: "harbour",
      trees: [{ repo: "github:skiff/harbour", branch: "joel/sails" }],
      cwd: "/home/tester/src/harbour",
      usage: {
        cost_today: 0.75,
        context: { limit: 1_000_000, used: 40_000 },
        turns_today: 6,
        last_turn: "2026-11-16T11:50:00Z",
      },
    },
  ]);
  assert.deepEqual(cell, {
    address: "TERN02",
    short: "Mend The Sails",
    named: "window",
    receptor: false,
    standing: "asks",
    wants: "Which thread: the waxed or the plain?",
    doing: "Ask which thread to use",
    machine: "kestrel",
    host: "kestrel",
    since: "2026-11-16T09:20:00Z",
    repository: "github:skiff/harbour",
    branch: "sails",
    cwd: "/home/tester/src/harbour",
    usage: {
      cost_today: 0.75,
      turns_today: 6,
      last_turn: "2026-11-16T11:50:00Z",
      context: { used: 40_000, limit: 1_000_000 },
    },
  });
});

it("reads each standing the node says, and any other as waiting", () => {
  const standings = ["needs-you", "stuck", "moving", "quiet", "dormant", "constructor", 7];
  const cells = read(
    standings.map((standing, at) => ({ name: `C${at}`, type: "session", standing })),
  );
  assert.deepEqual(
    cells.map((cell) => cell.standing),
    ["asks", "stuck", "moving", "quiet", "dormant", "quiet", "quiet"],
  );
});

it("reads a receptor as at work while it reads, and says what it heard", () => {
  const receptor = (state: string, counts: object) => ({
    name: `calls@${state}`,
    type: "receptor",
    title: "Calls",
    state,
    counts,
  });
  const cells = read([
    receptor("reading", { hour: 2, today: 9 }),
    receptor("quiet", { hour: 0, today: 1 }),
    receptor("idle", {}),
  ]);
  assert.deepEqual(
    cells.map((cell) => [cell.receptor, cell.standing, cell.doing, cell.usage]),
    [
      [true, "moving", "heard 2 things this hour, 9 today", null],
      [true, "quiet", "heard 1 thing today", null],
      [true, "quiet", "nothing heard today", null],
    ],
  );
  assert.equal(cells[0]?.short, "Calls");
});

it("names a cell whose only title is pi's window by the best it says of itself", () => {
  const [lane, bare] = read([
    {
      name: "LANE01",
      type: "session",
      machine: "kestrel",
      title: "π - world",
      quest: "Chart the shoals",
    },
    {
      name: "BARE01",
      type: "session",
      machine: "kestrel",
      title: "unnamed session",
      cwd: "/world",
    },
  ]);
  assert.deepEqual([lane?.short, lane?.named], ["Chart the shoals", "quest"]);
  assert.deepEqual([bare?.short, bare?.named], ["world on kestrel", "place"]);
});

it("names a cell by its hypha as by its quest, the node's new word for it and its old", () => {
  const lane = { type: "session", machine: "kestrel", title: "π - world" };
  const [old, renamed, both, blank] = read([
    { ...lane, name: "OLD001", quest: "Chart the shoals" },
    { ...lane, name: "NEW001", hypha: "Chart the shoals" },
    { ...lane, name: "BOTH01", hypha: "Chart the shoals", quest: "Sound the bar" },
    { ...lane, name: "BLANK1", hypha: " ", quest: "Chart the shoals" },
  ]);
  const drawn = [old?.short, old?.named];
  assert.deepEqual(drawn, ["Chart the shoals", "quest"]);
  assert.deepEqual([renamed?.short, renamed?.named], drawn, "a hypha wasn't read as a quest is");
  assert.deepEqual([both?.short, both?.named], drawn, "the old word was read over the new");
  assert.deepEqual([blank?.short, blank?.named], drawn, "a blank hypha hid the quest it had");
});

it("says a cell on a basin's machine runs on the basin's stand, and keeps the machine itself", () => {
  const machines = [{ name: "harbour basin", members: [{ name: "lent-1" }, { name: "lent-2" }] }];
  const [cell] = read([{ name: "LENT01", type: "session", machine: "lent-2" }], machines);
  assert.deepEqual([cell?.machine, cell?.host], ["harbour basin", "lent-2"]);
});

it("holds a cell two machines list once, and drops a record with no name", () => {
  const cells = read([
    { name: "MOVE01", type: "session", machine: "osprey", since: "2026-11-16T09:00:00Z" },
    { type: "session", machine: "osprey" },
    { name: "MOVE01", type: "session", machine: "kestrel", since: "2026-11-16T10:00:00Z" },
  ]);
  assert.deepEqual(
    cells.map((cell) => [cell.address, cell.machine]),
    [["MOVE01", "kestrel"]],
  );
});

it("reads a field of another kind as none", () => {
  const [cell] = read([
    { name: "ODD001", type: "session", asks: { choice: 1 }, usage: "lots", repo: 7, cwd: null },
  ]);
  assert.deepEqual(
    [cell?.wants, cell?.usage, cell?.repository, cell?.branch, cell?.cwd, cell?.since],
    [null, null, null, null, null, null],
  );
});

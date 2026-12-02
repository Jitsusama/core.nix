// The node weaves networks of ties from who works with whom (its `woven`
// kind): these prove the map keeps each as its name, title, cells and
// bridges, one network to a name, joins its cells by their strongest ties,
// each cell's eight unless that leaves one with none, and reads a node too
// old to weave them as one that says nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { nowOf } from "../model.ts";

const AT = Date.parse("2026-11-19T08:00:00Z");

/** A network of ties as the node serves the `woven` kind, keyed by its bare name. */
function woven(name: string, cells: readonly string[], bridges: readonly string[] = []) {
  return { key: `woven:${name}`, kind: "woven", heard: AT, name, cells, bridges };
}

/** A tie between two cells, as strong as `strength`, heard at AT. */
function tie(ends: string, strength: number) {
  return { key: `tie:${ends}`, kind: "tie", heard: AT, strength };
}

/** The four watches the map waits on, told the networks, then the ties and the woven kind's. */
function told(
  networks: readonly object[],
  ties: readonly object[] | undefined,
  weaves: readonly object[] | undefined,
) {
  const heard = { network: new Held(), cell: new Held(), machine: new Held(), message: new Held() };
  heard.network.took({ records: networks });
  const kinds: { tie?: Held; woven?: Held } = {};
  if (ties !== undefined) {
    kinds.tie = new Held();
    kinds.tie.took({ records: ties });
  }
  if (weaves !== undefined) {
    kinds.woven = new Held();
    kinds.woven.took({ records: weaves });
  }
  return { ...heard, ...kinds };
}

it("a network of ties is named for the node's networks of ties, its cells each once", () => {
  const titled = {
    key: "network:ties.osprey",
    kind: "network",
    heard: AT,
    name: "ties.osprey",
    shape: "ties",
    short: "ties.osprey",
    title: "the harbour repository",
    cells: ["OSPREY", "TERN01"],
  };
  const heard = told(
    [titled],
    [tie("OSPREY~TERN01", 2)],
    [woven("osprey", ["OSPREY", "TERN01", "OSPREY"], ["TERN01", "GULL01"])],
  );
  assert.deepEqual(nowOf(heard, AT).woven, [
    {
      name: "ties.osprey",
      title: "the harbour repository",
      cells: ["OSPREY", "TERN01"],
      bridges: ["TERN01"],
      ties: [["OSPREY", "TERN01"]],
    },
  ]);
});

it("a woven record with no name, or fewer than two cells, is no network", () => {
  const { name: _name, ...nameless } = woven("kite", ["KITE01", "KITE02"]);
  const heard = told([], [], [nameless, woven("tern", ["TERN01"])]);
  assert.deepEqual(nowOf(heard, AT).woven, []);
});

it("two woven records of one name draw one network, the larger, else the first", () => {
  // The node keys each record apart, so one name may come under two keys.
  const again = (record: ReturnType<typeof woven>, at: number) => ({
    ...record,
    key: `${record.key}-${at}`,
  });
  const heard = told(
    [],
    [],
    [
      woven("osprey", ["OSPREY", "TERN01"]),
      again(woven("osprey", ["OSPREY", "TERN01", "GULL01"]), 2),
      again(woven("osprey", ["OSPREY", "PUFFIN", "HERON1"]), 3),
      woven("skiff", ["SKIFF1", "DORY01"]),
      again(woven("skiff", ["SKIFF1", "KETCH1"]), 2),
    ],
  );
  assert.deepEqual(
    nowOf(heard, AT).woven?.map(({ name, cells }) => [name, cells]),
    [
      ["ties.osprey", ["OSPREY", "TERN01", "GULL01"]],
      ["ties.skiff", ["SKIFF1", "DORY01"]],
    ],
  );
});

it("a cell of a network of ties with room is joined by its eight strongest ties", () => {
  const many = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9"];
  // OSPREY is tied to each of nine, the weakest first, and K1 to K2 the
  // weakest of all, so OSPREY's eight strongest leave K1 out, and the tie
  // between K1 and K2 is drawn since both have room.
  const ties = [...many.map((other, at) => tie(`${other}~OSPREY`, at + 2)), tie("K1~K2", 1)];
  const heard = told([], ties, [woven("osprey", ["OSPREY", ...many])]);
  assert.deepEqual(nowOf(heard, AT).woven?.[0]?.ties, [
    ...many
      .slice(1)
      .reverse()
      .map((other) => [other, "OSPREY"]),
    ["K1", "K2"],
  ]);
});

it("a busy hub's eight strongest are its eight however its network lists its cells", () => {
  const many = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9"];
  // As above, but the network lists the weakest spoke first and the hub
  // last, so reading the ties in the order of its cells would give OSPREY
  // its eight weakest and K1's tie to it, and leave K9 to the second pass.
  const ties = [...many.map((other, at) => tie(`${other}~OSPREY`, at + 2)), tie("K1~K2", 1)];
  const heard = told([], ties, [woven("osprey", [...many, "OSPREY"])]);
  assert.deepEqual(nowOf(heard, AT).woven?.[0]?.ties, [
    ...many
      .slice(1)
      .reverse()
      .map((other) => [other, "OSPREY"]),
    ["K1", "K2"],
  ]);
});

it("ties of one strength and one first end come by their second, and a quiet cell has none", () => {
  // The node sends DORY01's two ties the later name first. YAWL01 is in
  // the network tied only to GULL01 and ZODIAC, which aren't, so it draws
  // no line: a tie counts only between two cells the network holds. One
  // outside end sorts before YAWL01 and one after, so a filter reading
  // either end alone keeps a tie here.
  const ties = [
    tie("DORY01~SKIFF1", 1),
    tie("PUFFIN~SKIFF1", 1),
    tie("DORY01~KETCH1", 1),
    tie("GULL01~YAWL01", 1),
    tie("YAWL01~ZODIAC", 1),
  ];
  const cells = ["SKIFF1", "DORY01", "KETCH1", "PUFFIN", "YAWL01"];
  const heard = told([], ties, [woven("skiff", cells)]);
  assert.deepEqual(nowOf(heard, AT).woven?.[0]?.ties, [
    ["DORY01", "KETCH1"],
    ["DORY01", "SKIFF1"],
    ["PUFFIN", "SKIFF1"],
  ]);
});

it("a spoke a busy hub leaves out keeps its one tie, past the hub's eight", () => {
  const many = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "K10"];
  // OSPREY is tied to each of ten and they to nothing else, so the two
  // weakest would draw no line at all; each keeps its tie to OSPREY.
  const ties = many.map((other, at) => tie(`${other}~OSPREY`, at + 2));
  const heard = told([], ties, [woven("osprey", ["OSPREY", ...many])]);
  const drawn = nowOf(heard, AT).woven?.[0]?.ties ?? [];
  assert.deepEqual(
    many.filter((cell) => !drawn.some((ends) => ends.includes(cell))),
    [],
    `every spoke has a line, but ${JSON.stringify(drawn)} were drawn`,
  );
  assert.equal(drawn.length, many.length, "no spoke is drawn twice");
});

it("a network's ties come the strongest first, a spoke's too, and equals by name", () => {
  const many = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9"];
  // OSPREY's eight strongest leave out K1, whose tie of 10 the second pass
  // keeps, so it must still come before the weaker ties the first took;
  // the two of 1 come by their ends' names, whatever order the node gave.
  const ties = [
    ...many.map((other, at) => tie(`${other}~OSPREY`, at + 10)),
    tie("PUFFIN~SKIFF1", 1),
    tie("DORY01~KETCH1", 1),
  ];
  const cells = ["OSPREY", ...many, "PUFFIN", "SKIFF1", "DORY01", "KETCH1"];
  const heard = told([], ties, [woven("osprey", cells)]);
  assert.deepEqual(nowOf(heard, AT).woven?.[0]?.ties, [
    ...[...many].reverse().map((other) => [other, "OSPREY"]),
    ["DORY01", "KETCH1"],
    ["PUFFIN", "SKIFF1"],
  ]);
});

it("a tie to a cell outside the network of ties is none of its ties", () => {
  const ties = [tie("GULL01~OSPREY", 9), tie("OSPREY~TERN01", 1)];
  const heard = told([], ties, [woven("osprey", ["OSPREY", "TERN01"])]);
  assert.deepEqual(nowOf(heard, AT).woven?.[0]?.ties, [["OSPREY", "TERN01"]]);
});

it("each network of ties draws the same ties, read by cell, among ties outside it", () => {
  // Two networks, a tie that bridges them and ties among cells in neither,
  // so each must read its own cells' ties and no other's.
  const ties = [
    tie("OSPREY~SKIFF1", 10),
    tie("GULL01~OSPREY", 9),
    tie("PUFFIN~SKIFF1", 8),
    tie("OSPREY~TERN01", 7),
    tie("DORY01~SKIFF1", 6),
    tie("GULL01~TERN01", 5),
    tie("KETCH1~YAWL01", 4),
    tie("DORY01~PUFFIN", 3),
  ];
  const heard = told([], ties, [
    woven("osprey", ["OSPREY", "TERN01", "GULL01"]),
    woven("skiff", ["SKIFF1", "DORY01"]),
  ]);
  assert.deepEqual(
    nowOf(heard, AT).woven?.map((each) => each.ties),
    [
      [
        ["GULL01", "OSPREY"],
        ["OSPREY", "TERN01"],
        ["GULL01", "TERN01"],
      ],
      [["DORY01", "SKIFF1"]],
    ],
  );
});

it("a node that serves no ties joins none, and one that weaves none says nothing of them", () => {
  const heard = told([], undefined, [woven("osprey", ["OSPREY", "TERN01"])]);
  assert.equal(nowOf(heard, AT).woven?.[0]?.ties, null);
  assert.equal(nowOf(told([], [], undefined), AT).woven, null);
  assert.deepEqual(nowOf(told([], [], []), AT).woven, []);
});

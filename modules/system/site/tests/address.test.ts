// The page's address for a machine: the name it asks for, the rows it opens and where the
// cursor lands, for a machine at hand, one folded past the eight drawn whole or for want of
// the word that tells it from the cloud's, one in each part of the cloud, one only counted,
// one stopped, one the reader holds in the part or the fold it was in and one the page
// doesn't have, as
// the records that may name it stand; and the
// address that says what is open, by the node's own name.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { addressed, askedOf, landingOf, ownAddress, recordsOf } from "../address.ts";
import { outline } from "../draw.ts";
import { AWAY, IDLE, listedOf, MORE, STOPPED, staysOf, WORK } from "../outline.ts";
import {
  CLOUD,
  cloudTold,
  fleetTold,
  lentUntold,
  machineTold,
  NEARLY_FULL,
  own,
  systemTold,
} from "./told.ts";

const FLEET = systemTold(fleetTold());
const LISTED = listedOf(FLEET);
const LIVE = { told: true, state: "live" };

/** Where the address of the machine `name` lands in the fleet, its records all in. */
function lands(name: string) {
  return landingOf(LISTED, name, "in");
}

it("reads the machine an address asks for, and none from any other", () => {
  assert.equal(askedOf("#machine=osprey"), "osprey");
  assert.equal(askedOf("#machine=kite%232"), "kite#2", "a name is decoded");
  for (const other of ["", "#machine=", "#machine=%E0%A4%A", "#device=osprey", "#outline"]) {
    assert.equal(askedOf(other), undefined, `${other} asked for a machine`);
  }
});

it("opens a machine at hand as its own row", () => {
  assert.deepEqual(lands("kestrel"), { path: ["machine:kestrel"], row: "machine:kestrel" });
});

it("opens a cloud machine inside its part of the cloud, which opens for it", () => {
  const work = `machine:${CLOUD}417287`;
  assert.deepEqual(lands(`${CLOUD}417287`), { path: [WORK, work], row: work });
  const idle = `machine:${CLOUD}700031`;
  assert.deepEqual(
    lands(`${CLOUD}700031`),
    { path: [IDLE, idle], row: idle },
    "an idle machine past the nine named opens all the same",
  );
  const stranded = `machine:${CLOUD}900000`;
  assert.deepEqual(lands(`${CLOUD}900000`), { path: [AWAY, stranded], row: stranded });
});

it("lands a machine the reader holds where it is kept, not where a reading would list it", () => {
  const key = `machine:${CLOUD}700003`;
  const fleet = (how: Parameters<typeof cloudTold>[1]) =>
    systemTold(fleetTold().map((each) => (each.key === key ? cloudTold("700003", how) : each)));
  const stays = staysOf(LISTED, [IDLE, key]);
  for (const [how, what] of [
    [{ cells: [1, 0] }, "took a cell"],
    [{ reached: false, health: "bad", side: ["out of reach"] }, "went out of reach"],
  ] as const) {
    assert.deepEqual(
      landingOf(listedOf(fleet(how), stays), `${CLOUD}700003`, "in"),
      { path: [IDLE, key], row: key },
      `a machine kept among the idle while it ${what} was landed on where it isn't drawn`,
    );
  }
  const stranded = `machine:${CLOUD}900000`;
  const emptied = systemTold(
    fleetTold().map((each) =>
      each.key === stranded
        ? cloudTold("900000", { reached: false, health: "bad", side: ["out of reach"] })
        : each,
    ),
  );
  assert.deepEqual(
    landingOf(listedOf(emptied, staysOf(LISTED, [AWAY, stranded])), `${CLOUD}900000`, "in"),
    { path: [AWAY, stranded], row: stranded },
    "one out of reach the reader holds was said only counted, beside its own row",
  );
  // At hand: the ninth is folded, the reader has it open there, and it goes out of reach
  // asking nothing, which the fold would only count.
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const hand = (last: Parameters<typeof machineTold>[1]) =>
    systemTold([machineTold("kestrel"), ...terns.slice(0, 7), machineTold("tern7", last)]);
  const folded = staysOf(listedOf(hand({})), [MORE, "machine:tern7"]);
  const quiet = hand({ reached: false, health: "bad", side: ["out of reach"] });
  assert.deepEqual(
    landingOf(listedOf(quiet, folded), "tern7", "in"),
    { path: [MORE, "machine:tern7"], row: "machine:tern7" },
    "one the reader holds in the fold at hand was said only counted, beside its own row",
  );
  assert.equal(
    landingOf(listedOf(quiet), "tern7", "in").row,
    MORE,
    "with nobody on it, one out of reach in the fold that asks nothing is only counted",
  );
});

it("lands a machine that is only counted on the row that counts it, saying why", () => {
  assert.deepEqual(lands(`${CLOUD}900058`), {
    path: [AWAY],
    row: AWAY,
    note: `${CLOUD}900058 is out of reach and holds no cells, so it is only counted here; the map has it.`,
  });
});

it("says of one only counted whose cells weren't read that they weren't, never that it holds none", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"], cells: null };
  const listed = listedOf(systemTold([machineTold("kestrel"), cloudTold("000001", gone)]));
  assert.deepEqual(landingOf(listed, `${CLOUD}000001`, "in"), {
    path: [AWAY],
    row: AWAY,
    note: `${CLOUD}000001 is out of reach, its cells not read, so it is only counted here; the map has it.`,
  });
});

it("opens one out of reach that carries a look of its own, as one that still holds cells", () => {
  const full = cloudTold("000001", {
    reached: false,
    health: "bad",
    side: ["out of reach", NEARLY_FULL.side],
  });
  const listed = listedOf(systemTold([machineTold("kestrel"), full]));
  assert.deepEqual(
    landingOf(listed, `${CLOUD}000001`, "in"),
    { path: [AWAY, full.key], row: full.key },
    "a machine the row names for its disk was landed on as one only counted",
  );
});

it("opens a machine folded past the eight inside the row that folds them", () => {
  const listed = listedOf(systemTold(fleetTold().map(own)));
  const folded = `machine:${CLOUD}700031`;
  assert.deepEqual(
    landingOf(listed, `${CLOUD}700031`, "in"),
    { path: [MORE, folded], row: folded },
    "a machine in reach past the eight drawn whole had no row to land on",
  );
  const stranded = `machine:${CLOUD}900000`;
  assert.deepEqual(landingOf(listed, `${CLOUD}900000`, "in"), {
    path: [MORE, stranded],
    row: stranded,
  });
  assert.deepEqual(landingOf(listed, `${CLOUD}900058`, "in"), {
    path: [MORE],
    row: MORE,
    note: `${CLOUD}900058 is out of reach and holds no cells, so it is only counted here; the map has it.`,
  });
  assert.deepEqual(landingOf(listed, "kestrel", "in"), {
    path: ["machine:kestrel"],
    row: "machine:kestrel",
  });
});

it("opens a machine not told from the cloud's inside the row that folds it, however few", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const listed = listedOf(
    systemTold([
      machineTold("kestrel"),
      machineTold("osprey", { figures: { lent: null } }),
      machineTold("wren", { ...gone, figures: { lent: null } }),
    ]),
  );
  assert.deepEqual(
    landingOf(listed, "osprey", "in"),
    { path: [MORE, "machine:osprey"], row: "machine:osprey" },
    "a machine in reach that isn't told from the cloud's had no row to land on",
  );
  assert.deepEqual(landingOf(listed, "wren", "in"), {
    path: [MORE],
    row: MORE,
    note: "wren is out of reach and holds no cells, so it is only counted here; the map has it.",
  });
});

it("lands a machine stopped on purpose on the line naming those stopped", () => {
  const stopped = Array.from({ length: 10 }, (_, at) =>
    machineTold(`kite${at}`, { reached: false, stopped: true }),
  );
  const listed = listedOf(systemTold([machineTold("kestrel"), ...stopped]));
  assert.deepEqual(landingOf(listed, "kite0", "in"), {
    row: STOPPED,
    note: "kite0 is stopped on purpose, so it is only named here; the map has it.",
  });
  assert.deepEqual(
    landingOf(listed, "kite9", "in").note,
    "kite9 is stopped on purpose, so it is only counted here; the map has it.",
    "one past those the line names is counted there",
  );
});

it("says a machine isn't here, waits while its record may come, and says so past the wait", () => {
  assert.deepEqual(lands("heron"), { note: "No machine here is called heron." });
  assert.deepEqual(lands("<b>"), { note: "No machine here has the name this address gives." });
  assert.deepEqual(landingOf(LISTED, "heron", "coming"), { waits: true });
  assert.deepEqual(landingOf(LISTED, "heron", "overdue"), {
    note: "No machine read here yet is called heron; the machines may not all be read.",
  });
  assert.deepEqual(landingOf(LISTED, "a b", "overdue"), {
    note: "No machine read here yet has the name this address gives; the machines may not all be read.",
  });
});

it("finds a machine by the node's name for it, or by its key past its kind", () => {
  const second = { ...machineTold("kite"), key: "machine:kite#2" };
  const odd = { ...machineTold("big bird"), key: "machine:big%20bird" };
  const listed = listedOf(systemTold([machineTold("kite"), second, odd]));
  const row = (name: string) => landingOf(listed, name, "in").row;
  assert.equal(row("kite"), "machine:kite");
  assert.equal(row("kite#2"), "machine:kite#2", "the second given one name wasn't found");
  assert.equal(row("big bird"), "machine:big%20bird", "a name the daemon encodes wasn't found");
});

it("takes the machine the page is read on for one at hand, though it's the cloud's", () => {
  const worker = cloudTold("417287", { cells: [2, 0] });
  const here = `${CLOUD}417287`;
  const listed = listedOf(systemTold([worker], { here }));
  assert.deepEqual(landingOf(listed, here, "in"), { path: [worker.key], row: worker.key });
});

it("the rows a landing names are the rows the page draws", () => {
  const now = new Date(2026, 11, 12, 2, 47).getTime();
  const halted = cloudTold("000042", { reached: false, stopped: true });
  const unsaid = (machine: ReturnType<typeof cloudTold>) =>
    machineTold(machine.key.slice("machine:".length), { figures: { lent: null } });
  for (const told of [
    fleetTold(),
    fleetTold().map(lentUntold),
    fleetTold().map(own),
    fleetTold().slice(0, 12).map(unsaid),
  ]) {
    const system = systemTold([...told, halted]);
    const listed = listedOf(system);
    const all = [...listed.hand, ...listed.more, ...listed.work, ...listed.idle, ...listed.away];
    for (const { name } of [...all, ...listed.stopped]) {
      const landing = landingOf(listed, name, "in");
      const drawn = outline(system, landing.path ?? [], now);
      assert.ok(
        drawn.includes(`role="treeitem" data-id="${landing.row}"`),
        `${name} lands on ${landing.row}, which the outline doesn't draw with it open`,
      );
    }
  }
});

it("knows when the records that may name a machine are still coming", () => {
  assert.equal(recordsOf(FLEET, LIVE, false), "in");
  assert.equal(recordsOf(FLEET, { told: false, state: "live" }, false), "coming");
  assert.equal(recordsOf(FLEET, { told: true, state: "connecting" }, false), "coming");
  assert.equal(recordsOf(FLEET, { told: false, state: "live" }, true), "overdue");
  const [machines, ...rest] = FLEET.parts;
  assert.ok(machines, "the machines part is told");
  const behind = { ...FLEET, parts: [{ ...machines, machinesUntold: 1 }, ...rest] };
  assert.equal(recordsOf(behind, LIVE, false), "coming", "a machine named before its record");
  assert.equal(recordsOf({ ...FLEET, untold: ["machines"] }, LIVE, false), "coming");
});

it("says what is open in the address: the machine open deepest, and none for a row of many", () => {
  const machines = [...LISTED.hand, ...LISTED.work];
  assert.equal(addressed(["machine:kestrel"], machines), "#machine=kestrel");
  const work = `machine:${CLOUD}417287`;
  assert.equal(addressed([WORK, work], machines), `#machine=${CLOUD}417287`);
  assert.equal(addressed([WORK], machines), "", "a part of the cloud has no address");
  assert.equal(addressed([], machines), "");
  const [nameless] = listedOf(
    systemTold([{ ...machineTold("unnamed", { address: null }), key: "machine:#1" }]),
  ).hand;
  assert.ok(nameless, "the nameless machine is at hand");
  assert.equal(ownAddress(nameless), undefined, "a machine the node named none has no address");
  const [homed] = listedOf(
    systemTold([machineTold("kite", { address: "system/#machine=kite%232" })]),
  ).hand;
  assert.ok(homed, "the homed machine is at hand");
  assert.equal(ownAddress(homed), "#machine=kite%232", "its home's own address is the one said");
});

it("goes by the node's own name for a machine the daemon shows by a plain one", () => {
  const key = "machine:kite%E2%80%8B";
  const kite = { ...machineTold("kite", { address: null }), key, called: "kite\u200b" };
  const listed = listedOf(systemTold([machineTold("kestrel"), kite, machineTold("kite")]));
  const shown = listed.hand.find((each) => each.key === key);
  assert.ok(shown, "the machine called otherwise is at hand");
  assert.deepEqual([shown.name, shown.called], ["kite", "kite\u200b"]);
  assert.equal(
    ownAddress(shown),
    "#machine=kite%E2%80%8B",
    "its address went by the name it is shown by, which is another machine's",
  );
  assert.equal(addressed([key], listed.hand), "#machine=kite%E2%80%8B");
  assert.deepEqual(
    landingOf(listed, "kite\u200b", "in"),
    { path: [key], row: key },
    "the node's own name didn't find the machine it names",
  );
  assert.equal(
    landingOf(listed, "kite", "in").row,
    "machine:kite",
    "the plain name found the one shown alike, not the one the node named so",
  );
});

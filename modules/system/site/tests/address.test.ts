// The page's address for a machine: the name it asks for, the rows it opens and where the
// cursor lands, for a machine at hand, one in each part of the cloud, one only counted, one
// stopped and one the page doesn't have, as the records that may name it stand; and the
// address that says what is open.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { addressed, askedOf, landingOf, ownAddress, recordsOf } from "../address.ts";
import { AWAY, IDLE, listedOf, STOPPED, WORK } from "../outline.ts";
import { CLOUD, cloudTold, fleetTold, machineTold, systemTold } from "./told.ts";

const FLEET = systemTold(fleetTold());
const LISTED = listedOf(FLEET);
const LIVE = { told: true, state: "live" };

/** Where the address of the machine `name` lands in the fleet, its records all in. */
function lands(name: string) {
  return landingOf(LISTED, "kestrel", name, "in");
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

it("lands a machine that is only counted on the row that counts it, saying why", () => {
  assert.deepEqual(lands(`${CLOUD}900058`), {
    path: [AWAY],
    row: AWAY,
    note: `${CLOUD}900058 is out of reach and holds no cells, so it is only counted here; the map has it.`,
  });
});

it("lands a machine stopped on purpose on the line naming those stopped", () => {
  const stopped = Array.from({ length: 10 }, (_, at) =>
    machineTold(`kite${at}`, { reached: false, stopped: true }),
  );
  const listed = listedOf(systemTold([machineTold("kestrel"), ...stopped]));
  assert.deepEqual(landingOf(listed, "kestrel", "kite0", "in"), {
    row: STOPPED,
    note: "kite0 is stopped on purpose, so it is only named here; the map has it.",
  });
  assert.deepEqual(
    landingOf(listed, "kestrel", "kite9", "in").note,
    "kite9 is stopped on purpose, so it is only counted here; the map has it.",
    "one past those the line names is counted there",
  );
});

it("says a machine isn't here, waits while its record may come, and says so past the wait", () => {
  assert.deepEqual(lands("heron"), { note: "No machine here is called heron." });
  assert.deepEqual(lands("<b>"), { note: "No machine here has the name this address gives." });
  assert.deepEqual(landingOf(LISTED, "kestrel", "heron", "coming"), { waits: true });
  assert.deepEqual(landingOf(LISTED, "kestrel", "heron", "overdue"), {
    note: "No machine read here yet is called heron; the machines may not all be read.",
  });
  assert.deepEqual(landingOf(LISTED, "kestrel", "a b", "overdue"), {
    note: "No machine read here yet has the name this address gives; the machines may not all be read.",
  });
});

it("finds a machine by the node's name for it, or by its key past its kind", () => {
  const second = { ...machineTold("kite"), key: "machine:kite#2" };
  const odd = { ...machineTold("big bird"), key: "machine:big%20bird" };
  const listed = listedOf(systemTold([machineTold("kite"), second, odd]));
  const row = (name: string) => landingOf(listed, "kestrel", name, "in").row;
  assert.equal(row("kite"), "machine:kite");
  assert.equal(row("kite#2"), "machine:kite#2", "the second given one name wasn't found");
  assert.equal(row("big bird"), "machine:big%20bird", "a name the daemon encodes wasn't found");
});

it("takes the machine the page is read on for one at hand, though it's the cloud's", () => {
  const worker = cloudTold("417287", { cells: [2, 0] });
  const here = `${CLOUD}417287`;
  const listed = listedOf(systemTold([worker], { here }));
  assert.deepEqual(landingOf(listed, here, here, "in"), { path: [worker.key], row: worker.key });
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

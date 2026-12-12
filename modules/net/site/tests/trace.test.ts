// A device's way out as a line of stops, and how each reaches the next.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { houseOf } from "../storeys.ts";
import { type Stop, traceOf } from "../trace.ts";
import { changed, IDS, networkFrom, records, type Told } from "./house.ts";

function traced(id: string, these: readonly Told[] = records): readonly Stop[] | undefined {
  const network = networkFrom(these);
  const house = houseOf(network);
  const device = house.byId.get(id);
  assert.ok(device, `the house holds ${id}`);
  return traceOf(device, network, house);
}

/** Each stop as its mark, its name, how it reaches the next, whether whole or dashed, how fast. */
const told = (stops: readonly Stop[] | undefined) =>
  stops?.map((stop) => [stop.mark, stop.name, stop.hop?.by, stop.hop?.medium, stop.hop?.rate]);

it("a device on Wi-Fi is traced through each storey to the modem and the provider", () => {
  assert.deepEqual(told(traced(IDS.kestrel)), [
    ["device", "kestrel", "Wi-Fi, 5 GHz", "wifi", "866 Mb/s"],
    ["roof", "Upstairs", "Wi-Fi", "wifi", ""],
    ["floor", "Main floor", "wire", "wire", "1 Gb/s"],
    ["ground", "Basement", "wire", "wire", "1 Gb/s"],
    ["modem", "Modem", "cable", "wire", "940 Mb/s"],
    ["world", "Example ISP", undefined, undefined, undefined],
  ]);
});

it("a hop whose link has no measured rate keeps its kind and says no rate", () => {
  const [, upstairs] = traced(IDS.kestrel) ?? [];
  assert.deepEqual(upstairs?.hop, { medium: "wifi", by: "Wi-Fi", rate: "" });
});

it("a device by wire is traced from its own storey down, its wire with no rate eero gave", () => {
  assert.deepEqual(told(traced(IDS.tern)), [
    ["device", "tern", "wire", "wire", ""],
    ["floor", "Main floor", "wire", "wire", "1 Gb/s"],
    ["ground", "Basement", "wire", "wire", "1 Gb/s"],
    ["modem", "Modem", "cable", "wire", "940 Mb/s"],
    ["world", "Example ISP", undefined, undefined, undefined],
  ]);
});

it("a device net gave no way out has no trace", () => {
  assert.equal(traced(IDS.wren), undefined);
  const empty = changed(`device:${IDS.tern}`, (record) => ({ ...record, path: { through: [] } }));
  assert.equal(traced(IDS.tern, empty), undefined);
});

it("a device behind a switch is traced through the switch, as its way out names it", () => {
  const behind = changed(`device:${IDS.tern}`, (record) => ({
    ...record,
    path: { through: [IDS.closet, IDS.basement, "modem"] },
  }));
  assert.deepEqual(
    told(traced(IDS.tern, behind))?.map(([mark, name]) => [mark, name]),
    [
      ["device", "tern"],
      ["switch", "Closet switch"],
      ["ground", "Basement"],
      ["modem", "Modem"],
      ["world", "Example ISP"],
    ],
  );
});

it("a line no test has measured says no rate, and one with no provider named is the internet", () => {
  const untested = records.filter((record) => record.kind !== "internet");
  const stops = traced(IDS.tern, [...untested, { key: "internet", kind: "internet" }]);
  assert.deepEqual(told(stops)?.slice(-2), [
    ["modem", "Modem", "cable", "wire", ""],
    ["world", "The internet", undefined, undefined, undefined],
  ]);
});

it("a way out that stops short of the modem ends where net's does, with no provider", () => {
  const short = changed(`device:${IDS.tern}`, (record) => ({
    ...record,
    path: { through: [IDS.main] },
  }));
  assert.deepEqual(
    told(traced(IDS.tern, short))?.map(([mark]) => mark),
    ["device", "floor"],
  );
});

it("while the modem's pages don't answer, a way out still ends on the modem and the provider", () => {
  // net tells no modem then, but each way out still names it, by the router's cable to it.
  const unanswered = records.filter((record) => record.key !== "device:modem");
  assert.deepEqual(told(traced(IDS.tern, unanswered)), [
    ["device", "tern", "wire", "wire", ""],
    ["floor", "Main floor", "wire", "wire", "1 Gb/s"],
    ["ground", "Basement", "wire", "wire", "1 Gb/s"],
    // What leaves a modem net hasn't read isn't known to be a cable.
    ["modem", "Modem", "", "wire", "940 Mb/s"],
    ["world", "Example ISP", undefined, undefined, undefined],
  ]);
});

// What device an address lands the network page on, as others link to it,
// what landing there opens, and what the address says of what is open.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { AT_REST, idOf, LINE_IN, MORE_AT_REST } from "../outline.ts";
import { houseOf } from "../storeys.ts";
import { addressed, addressOf, linkedTo, opening } from "../where.ts";
import { IDS, NOW, networkFrom, records, type Told } from "./house.ts";

it("a device's On the Map row lands on it, its mac's colons encoded as eero writes them", () => {
  // modules/eero's rows.rs writes each colon of `device=mac:<mac>` as %3A.
  assert.equal(
    linkedTo(networkFrom(), "#device=mac%3A00%3A00%3A5e%3A00%3A53%3A10"),
    "mac:00:00:5e:00:53:10",
  );
});

/** Where each device's own address, as the page writes it, lands, by the device. */
function landings(these: readonly Told[] = records): { ids: string[]; landed: (string | null)[] } {
  const network = networkFrom(these);
  const ids = network.devices.map((device) => device.id);
  const landed = network.devices.map((device) => linkedTo(network, addressOf(network, device)));
  return { ids, landed };
}

it("every device's own address, by its name, lands back on it", () => {
  const { ids, landed } = landings();
  assert.deepEqual(landed, ids);
  const network = networkFrom();
  const kestrel = network.devices.find((device) => device.id === IDS.kestrel);
  assert.ok(kestrel, "the house holds kestrel");
  assert.equal(addressOf(network, kestrel), "#device=kestrel");
});

it("two devices of one name are each addressed by net's id, and land on it", () => {
  const printer = records.find((each) => each["name"] === "Hall printer");
  assert.ok(printer, "the house has its printer");
  const twin = { ...printer, key: "device:mac:00:00:5e:00:53:1f", id: "mac:00:00:5e:00:53:1f" };
  const network = networkFrom([...records, twin]);
  const drawn = network.devices.find((device) => device.id === twin.id);
  assert.ok(drawn, "the twin was read");
  assert.equal(addressOf(network, drawn), "#device=mac%3A00%3A00%3A5e%3A00%3A53%3A1f");
  const { ids, landed } = landings([...records, twin]);
  assert.deepEqual(landed, ids);
});

it("a bare name and mycelium's #host= still land, since an old address never breaks", () => {
  const network = networkFrom();
  assert.deepEqual(
    [
      linkedTo(network, "#kestrel"),
      linkedTo(network, "#host=kestrel"),
      linkedTo(network, "#device=Kestrel"),
    ],
    [IDS.kestrel, IDS.kestrel, IDS.kestrel],
  );
});

it("an address naming no device opens on none", () => {
  const network = networkFrom();
  assert.equal(linkedTo(network, "#device=mac%3A00%3A00%3A5e%3A00%3A53%3Aff"), null);
  assert.equal(linkedTo(network, ""), null);
});

it("an address that doesn't decode opens on none, rather than stopping the page", () => {
  const network = networkFrom();
  assert.equal(linkedTo(network, "#device=%"), null);
  assert.equal(linkedTo(network, "#device=mac%3A00%E0%A4%A"), null);
});

it("landing on a device opens its storey and the device inside it", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(opening(IDS.kestrel, house), {
    path: [idOf("storey", IDS.upstairs), idOf("device", IDS.kestrel)],
    unfolds: [],
  });
});

it("landing on a Wi-Fi point opens its storey, and on the modem the line in", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(opening(IDS.main, house), { path: [idOf("storey", IDS.main)], unfolds: [] });
  assert.deepEqual(opening("modem", house), { path: [LINE_IN], unfolds: [] });
  assert.equal(opening("mac:nowhere", house), undefined);
});

it("landing on a device at rest opens the fold it stands behind, and it at their level", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(opening(IDS.gull, house), {
    path: [idOf("device", IDS.gull)],
    unfolds: [AT_REST],
  });
});

it("landing on one of the rest of those at rest opens that fold too", () => {
  const Day = 86_400;
  const more = Array.from({ length: 9 }, (_unused, at) => ({
    key: `device:rest:${at}`,
    kind: "device",
    id: `rest:${at}`,
    name: `Lamp ${at}`,
    roles: ["client"],
    detail: { eero: { last_active: new Date((NOW - (at + 1) * Day) * 1000).toISOString() } },
  }));
  const house = houseOf(networkFrom([...records, ...more]));
  // The tablet was never heard by eero's account, so it's listed last, the twelfth.
  assert.deepEqual(opening(IDS.tablet, house), {
    path: [idOf("device", IDS.tablet)],
    unfolds: [AT_REST, MORE_AT_REST],
  });
});

it("the address says the device open deepest, and is bare while none is", () => {
  const network = networkFrom();
  const storey = idOf("storey", IDS.upstairs);
  assert.equal(addressed([storey, idOf("device", IDS.kestrel)], network), "#device=kestrel");
  assert.equal(addressed([idOf("device", IDS.gull)], network), "#device=gull");
  assert.deepEqual(
    [addressed([storey], network), addressed([LINE_IN], network), addressed([], network)],
    ["", "", ""],
  );
  assert.equal(addressed([idOf("device", "mac:gone")], network), "");
});

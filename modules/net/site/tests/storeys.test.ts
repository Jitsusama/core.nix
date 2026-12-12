// The house the outline draws: which storey a device is on, the order of
// storeys, what each carries, and the joins between storeys.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { carried, carriedBy, houseOf, joinsOf, litBy, via } from "../storeys.ts";
import { changed, IDS, networkFrom, records, type Told, uncounted } from "./house.ts";

const names = (devices: readonly { readonly name: string }[]): string[] =>
  devices.map((device) => device.name);

it("the storeys go top floor first, each device on the point it hangs from, by name", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(
    house.storeys.map((storey) => [storey.point.name, names(storey.devices)]),
    [
      ["Upstairs", ["Hall printer", "kestrel", "Office display"]],
      ["Main floor", ["<b>Den</b> TV", "tern"]],
      ["Basement", ["Closet switch", "wren"]],
    ],
  );
});

it("the router is the gateway, and the modem stands on no storey", () => {
  const house = houseOf(networkFrom());
  assert.equal(house.gateway?.id, IDS.basement);
  assert.equal(house.modem?.id, "modem");
  assert.equal(house.rowOf("modem"), undefined);
  assert.deepEqual(
    [IDS.upstairs, IDS.kestrel, IDS.tern, IDS.basement].map(house.rowOf),
    [0, 0, 1, 2],
  );
});

it("a client heard now that net could put on no point stands with the router", () => {
  // Wren is on eero's list of devices on now, with no node eero names, so net gives it no
  // link and no way out: it is heard, and where it hangs isn't known.
  const network = networkFrom();
  const house = houseOf(network);
  const wren = house.byId.get(IDS.wren);
  assert.ok(wren, "the house holds wren");
  assert.equal(wren.path, undefined);
  assert.equal(via(network, wren), undefined);
  assert.equal(house.rowOf(IDS.wren), 2);
});

it("a switch nothing links, read by its own page, stands with the router", () => {
  assert.equal(houseOf(networkFrom()).rowOf(IDS.closet), 2);
});

it("with no cable to the modem net gives no way out, and each device stands on its link's", () => {
  const unplugged = records
    .filter((record) => record.key !== `link:${IDS.basement}|modem`)
    .map((record) => ({ ...record, path: undefined }));
  const network = networkFrom(unplugged);
  const house = houseOf(network);
  const kestrel = house.byId.get(IDS.kestrel);
  assert.ok(kestrel, "the house holds kestrel");
  assert.equal(via(network, kestrel), IDS.upstairs);
  assert.deepEqual(
    house.storeys.map((storey) => [storey.point.name, names(storey.devices)]),
    [
      ["Upstairs", ["Hall printer", "kestrel", "Office display"]],
      ["Main floor", ["<b>Den</b> TV", "tern"]],
      ["Basement", ["Closet switch", "wren"]],
    ],
  );
});

it("a device behind a switch stands on the storey the switch does", () => {
  const behind = changed(`device:${IDS.tern}`, (record) => ({
    ...record,
    path: { through: [IDS.closet, IDS.basement, "modem"] },
  }));
  const house = houseOf(
    networkFrom(
      changed(
        `device:${IDS.closet}`,
        (record) => ({ ...record, path: { through: [IDS.basement, "modem"] } }),
        behind,
      ),
    ),
  );
  assert.equal(house.rowOf(IDS.tern), 2);
});

it("the ground lies at the top of the first storey under it, else under the last", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(
    house.storeys.map((storey) => storey.ground),
    [undefined, undefined, "top"],
  );
  const renamed = changed(`device:${IDS.basement}`, (record) => ({ ...record, name: "Den" }));
  assert.deepEqual(
    houseOf(networkFrom(renamed)).storeys.map((storey) => [storey.point.name, storey.ground]),
    [
      ["Upstairs", undefined],
      ["Main floor", undefined],
      ["Den", "foot"],
    ],
  );
});

it("what a device carries is both ways together, and none where eero counts none", () => {
  const house = houseOf(networkFrom());
  const of = (id: string) => {
    const device = house.byId.get(id);
    assert.ok(device, `the house holds ${id}`);
    return carried(device);
  };
  assert.deepEqual([of(IDS.kestrel), of(IDS.printer), of(IDS.tv)], [40.5, 0, undefined]);
  const [upstairs, main] = house.storeys;
  assert.equal(carriedBy(upstairs?.devices ?? []), 42.7);
  assert.equal(carriedBy(main?.devices ?? []), 6.7);
  assert.equal(carriedBy([]), undefined);
});

it("a speed told with neither way now is carried as none, never as nothing moving", () => {
  const house = houseOf(networkFrom(uncounted()));
  const kestrel = house.byId.get(IDS.kestrel);
  assert.ok(kestrel, "the house holds kestrel");
  assert.deepEqual(kestrel.speed, { downMbps: undefined, upMbps: undefined });
  assert.equal(carried(kestrel), undefined, "a device eero counted neither way of read as idle");
  assert.equal(carriedBy(house.storeys[0]?.devices ?? []), undefined);
  const oneWay = changed(
    `device:${IDS.kestrel}`,
    (record) => ({ ...record, speed: { down_mbps: 1.5, up_mbps: null } }),
    uncounted(),
  );
  const half = houseOf(networkFrom(oneWay)).byId.get(IDS.kestrel);
  assert.equal(half === undefined ? undefined : carried(half), 1.5);
});

it("the join under a storey is how its point reaches the next: a wire whole, Wi-Fi dashed", () => {
  const network = networkFrom();
  assert.deepEqual(joinsOf(network, houseOf(network)), ["wifi", "wire", "wire"]);
});

/** The house with its upper two points each reaching the basement's by Wi-Fi alone. */
function star(): readonly Told[] {
  const up = changed(`device:${IDS.upstairs}`, (record) => ({
    ...record,
    path: { through: [IDS.basement, "modem"] },
  }));
  const linked = changed(
    `link:${IDS.main}|${IDS.upstairs}`,
    (record) => ({ ...record, b: { device: IDS.basement, radio: "5 GHz low" } }),
    up,
  );
  return changed(
    `link:${IDS.basement}|${IDS.main}`,
    (record) => ({ ...record, medium: "wifi" }),
    linked,
  );
}

it("where a point reaches past the storey below, each storey's own way is the one beside it", () => {
  const network = networkFrom(star());
  assert.deepEqual(joinsOf(network, houseOf(network)), ["wifi", "wifi", "wire"]);
});

it("a router on the top storey joins down to the line in past every storey", () => {
  // The points keep their links and swap their names, so the router is upstairs.
  const swapped = changed(
    `device:${IDS.upstairs}`,
    (record) => ({ ...record, name: "Basement" }),
    changed(`device:${IDS.basement}`, (record) => ({ ...record, name: "Upstairs" })),
  );
  const network = networkFrom(swapped);
  const house = houseOf(network);
  assert.deepEqual(
    house.storeys.map((storey) => storey.point.id),
    [IDS.basement, IDS.main, IDS.upstairs],
  );
  // Main reaches the router above it by wire, the basement's point reaches Main by Wi-Fi,
  // and only the router's own wire runs on to the line in.
  assert.deepEqual(joinsOf(network, house), ["wire", "wifi", "wire"]);
});

it("a point with no way out has no join of its own", () => {
  const lost = changed(`device:${IDS.upstairs}`, (record) => ({ ...record, path: undefined }));
  const network = networkFrom(lost);
  assert.deepEqual(joinsOf(network, houseOf(network)), [undefined, "wire", "wire"]);
});

it("a traced device lights each join its way out runs along", () => {
  const network = networkFrom();
  const house = houseOf(network);
  const lit = (id: string): number[] => {
    const device = house.byId.get(id);
    assert.ok(device, `the house holds ${id}`);
    return [...litBy(network, house, device)].sort((one, other) => one - other);
  };
  assert.deepEqual(lit(IDS.kestrel), [0, 1, 2]);
  assert.deepEqual(lit(IDS.tern), [1, 2]);
  assert.deepEqual(lit(IDS.wren), [], "a device with no way out lit a path");
});

it("while the modem's pages don't answer, the router still joins down to the line in", () => {
  // net tells no modem then, and each way out still ends on it, by the router's cable.
  const unanswered = records.filter((record) => record.key !== "device:modem");
  const network = networkFrom(unanswered);
  const house = houseOf(network);
  assert.equal(house.modem, undefined);
  assert.equal(house.gateway?.id, IDS.basement);
  assert.deepEqual(joinsOf(network, house), ["wifi", "wire", "wire"]);
  const kestrel = house.byId.get(IDS.kestrel);
  assert.ok(kestrel, "the house holds kestrel");
  assert.deepEqual(
    [...litBy(network, house, kestrel)].sort((one, other) => one - other),
    [0, 1, 2],
  );
});

it("the house of no records has no storey", () => {
  const house = houseOf(networkFrom(records.filter((record) => record.kind !== "device")));
  assert.deepEqual([house.storeys, house.gateway, house.modem], [[], undefined, undefined]);
});

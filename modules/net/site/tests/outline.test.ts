// What each row of the outline says before it's opened: a row's few words
// and its one figure, how a device's window and mark are drawn, and what a
// find matches.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Device } from "../model.ts";
import {
  AT_REST,
  deviceOf,
  deviceSaid,
  foundIn,
  foundSaid,
  idOf,
  LINE_IN,
  lineSaid,
  MORE_AT_REST,
  litOf,
  moreSaid,
  partsOf,
  restingSaid,
  restSaid,
  signalOf,
  storeySaid,
  strengthOf,
  whereOf,
} from "../outline.ts";
import { type House, houseOf } from "../storeys.ts";
import { changed, first, IDS, NOW, networkFrom, records, type Told } from "./house.ts";

const HOUR = 3600;
const DAY = 24 * HOUR;

function read(these: readonly Told[] = records) {
  const network = networkFrom(these);
  return { network, house: houseOf(network) };
}

function held(house: House, id: string): Device {
  const device = house.byId.get(id);
  assert.ok(device, `the house holds ${id}`);
  return device;
}

/** Where the hardware addresses of the clients a case adds start, past the house's own. */
const CROWD_FROM = 0xa0;

/** A client like the house's display, on the storey of `point`, named and numbered `at`. */
function another(at: number, point: string = IDS.upstairs): readonly Told[] {
  const id = `mac:00:00:5e:00:53:${(at + CROWD_FROM).toString(16)}`;
  return [
    {
      key: `device:${id}`,
      kind: "device",
      id,
      name: `Lamp ${at}`,
      roles: ["client"],
      addresses: [],
      path: { through: [point, "modem"] },
    },
    {
      key: `link:${point}|${id}`,
      kind: "link",
      a: { device: id, radio: "2.4 GHz" },
      b: { device: point, radio: "2.4 GHz" },
      medium: "wifi",
    },
  ];
}

it("a row is named by its kind and what tells it apart, and the name reads back", () => {
  const id = idOf("device", 'mac:00:00:5e:00:53:20 "den"');
  assert.deepEqual(
    partsOf(id),
    ["device", 'mac:00:00:5e:00:53:20 "den"'],
    "a name read back wrong",
  );
  assert.notEqual(idOf("fold", "a", "b"), idOf("fold", "a,b"), "two rows shared a name");
});

it("a name no row was given reads as nothing", () => {
  assert.deepEqual(partsOf("kestrel"), [], "a bare word read as a row's name");
  assert.deepEqual(partsOf('{"kind":"device"}'), [], "an object read as a row's name");
  assert.deepEqual(partsOf("[1, 2]"), [], "a list of numbers read as a row's name");
});

it("a row's name says which device it is, and names none for a row of another kind", () => {
  assert.equal(deviceOf(idOf("device", "mac:00:00:5e:00:53:20")), "mac:00:00:5e:00:53:20");
  assert.equal(deviceOf(idOf("storey", "eero:3")), undefined, "a storey read as a device");
  assert.equal(deviceOf(LINE_IN), undefined, "the line in read as a device");
  assert.equal(deviceOf(undefined), undefined, "no row read as a device");
});

it("the line in and the folds are named apart from every storey and device", () => {
  assert.equal(new Set([LINE_IN, AT_REST, MORE_AT_REST]).size, 3);
  assert.deepEqual(partsOf(MORE_AT_REST), ["fold", "more"]);
});

it("a storey says how many devices it holds, what is worth a look, and what it carries", () => {
  const { network, house } = read();
  const [upstairs, main, basement] = house.storeys;
  assert.ok(upstairs && main && basement, "the house has three storeys");
  assert.deepEqual(storeySaid(upstairs, network, house), {
    says: "3 devices",
    asks: "its 2.4 GHz radio is busy",
    whole:
      "Upstairs' 2.4 GHz radio is busy 55% of the time. Hall printer has a weak signal to Upstairs: \u221278 dBm, and from \u221270 down its speed falls.",
    figure: "42.7 Mb/s now",
  });
  assert.deepEqual(storeySaid(main, network, house), {
    says: "2 devices",
    asks: "",
    whole: "",
    figure: "6.70 Mb/s now",
  });
  assert.equal(storeySaid(basement, network, house).says, "2 devices \u00b7 the router");
});

it("a storey whose devices carry nothing is idle, and one eero counts none of says no figure", () => {
  const still = records.map((record) =>
    record.kind === "device" && record["speed"] !== undefined
      ? { ...record, speed: { down_mbps: 0, up_mbps: 0 } }
      : record,
  );
  const quiet = read(still);
  assert.equal(storeySaid(first(quiet.house.storeys), quiet.network, quiet.house).figure, "idle");
  const uncounted = read(records.map((record) => ({ ...record, speed: undefined })));
  assert.equal(
    storeySaid(first(uncounted.house.storeys), uncounted.network, uncounted.house).figure,
    "",
  );
});

it("a Wi-Fi point that is down says so in its row's words: no way out known", () => {
  const down = read(
    changed(`device:${IDS.upstairs}`, (record) => ({ ...record, path: undefined })),
  );
  assert.equal(
    storeySaid(first(down.house.storeys), down.network, down.house).says,
    "3 devices \u00b7 no way out known",
  );
});

it("a device says its band, what is asked of it, and the one figure of what it carries", () => {
  const { network, house } = read();
  const said = (id: string) => deviceSaid(held(house, id), network);
  assert.deepEqual(said(IDS.kestrel), { says: "5 GHz", asks: "", whole: "", figure: "40.5 Mb/s" });
  assert.deepEqual(said(IDS.printer), {
    says: "2.4 GHz",
    asks: "faint, \u221278 dBm",
    whole:
      "Hall printer has a weak signal to Upstairs: \u221278 dBm, and from \u221270 down its speed falls.",
    figure: "idle",
  });
  assert.deepEqual([said(IDS.tern).says, said(IDS.tern).figure], ["by wire", "6.70 Mb/s"]);
  assert.deepEqual([said(IDS.tv).says, said(IDS.tv).figure], ["5 GHz", ""]);
  assert.deepEqual([said(IDS.closet).says, said(IDS.closet).figure], ["switch", ""]);
});

it("the line in says its provider, what is worth a look on it, and what the house carries", () => {
  const { network, house } = read();
  assert.deepEqual(lineSaid(network, house), {
    says: "Example ISP",
    asks: "one channel is losing data",
    whole:
      "The modem's downstream channel 16 has lost 878 pieces of data it couldn't repair since the modem started, against at most 12 on any other.",
    figure: "50.2 Mb/s now",
  });
  const unnamed = read(records.filter((record) => record.kind !== "internet"));
  assert.equal(lineSaid(unnamed.network, unnamed.house).says, "the modem");
});

it("those at rest say how many they are and when the last was heard", () => {
  const { house } = read();
  assert.equal(restSaid(house, NOW), "3 devices, the last heard 3 hours ago");
});

it("a device at rest says where it was last heard and how long ago, as far as eero said", () => {
  const { house } = read();
  const said = (id: string) => restingSaid(held(house, id), house, NOW);
  assert.deepEqual([said(IDS.gull).says, said(IDS.gull).figure], ["last on Main floor", "3h"]);
  assert.deepEqual([said(IDS.porch).says, said(IDS.porch).figure], ["last on Basement", "5h"]);
  assert.deepEqual([said(IDS.tablet).says, said(IDS.tablet).figure], ["", ""]);
});

it("past the first nine at rest, the rest are counted with the longest away", () => {
  const more = Array.from({ length: 10 }, (_unused, at) => ({
    key: `device:rest:${at}`,
    kind: "device",
    id: `rest:${at}`,
    name: `Lamp ${at}`,
    roles: ["client"],
    detail: { eero: { last_active: new Date((NOW - (at + 10) * DAY) * 1000).toISOString() } },
  }));
  const { house } = read([...records, ...more]);
  assert.equal(house.resting.length, 13);
  assert.equal(moreSaid(house, NOW), "and 4 more, the longest away 19 days");
});

it("a window is lit for a device heard, whole where it is busy, hollow where it is faint", () => {
  const { network, house } = read();
  const [upstairs] = house.storeys;
  assert.deepEqual(
    upstairs?.devices.map((device) => [device.name, litOf(device, network)]),
    [
      ["Hall printer", "faint"],
      ["kestrel", "busy"],
      ["Office display", "lit"],
    ],
  );
});

it("a floor of fifteen devices has fifteen windows, each by how its device is heard", () => {
  const crowd = Array.from({ length: 12 }, (_unused, at) => another(at)).flat();
  const { network, house } = read([...records, ...crowd]);
  const [upstairs] = house.storeys;
  assert.equal(upstairs?.devices.length, 15);
  const lit = upstairs?.devices.map((device) => litOf(device, network)) ?? [];
  assert.deepEqual(
    [
      lit.filter((each) => each === "lit").length,
      lit.filter((each) => each === "busy").length,
      lit.filter((each) => each === "faint").length,
    ],
    [13, 1, 1],
  );
});

it("a device's own mark is its signal's arcs, a plug on a wire, or asleep at rest", () => {
  const { network, house } = read();
  const mark = (id: string) => signalOf(held(house, id), network, house);
  assert.deepEqual([IDS.kestrel, IDS.tv, IDS.printer, IDS.tern, IDS.closet, IDS.gull].map(mark), [
    3,
    2,
    1,
    "wired",
    "wired",
    "resting",
  ]);
  assert.deepEqual(
    [-52, -60, -61, -70, -78].map((dbm) => strengthOf(dbm).word),
    ["strong", "fair", "fair", "faint", "faint"],
  );
});

it("a device on Wi-Fi that net gave no signal for lights no arc", () => {
  const unheard = changed(`link:${IDS.upstairs}|${IDS.kestrel}`, (record) => ({
    ...record,
    signal_dbm: undefined,
  }));
  const { network, house } = read(unheard);
  assert.equal(signalOf(held(house, IDS.kestrel), network, house), 0);
});

it("a find matches devices by name wherever they are, those at rest among them", () => {
  const { house } = read();
  const found = (query: string) => foundIn(house, query).map(({ device, by }) => [device.name, by]);
  assert.deepEqual(found("t"), [
    ["Hall printer", undefined],
    ["kestrel", undefined],
    ["<b>Den</b> TV", undefined],
    ["tern", undefined],
    ["Closet switch", undefined],
    ["Porch light", undefined],
    ["Spare tablet", undefined],
  ]);
  assert.deepEqual(found("  PRINT "), [["Hall printer", undefined]]);
  assert.deepEqual(found("upstairs"), [], "a storey is no device");
  assert.deepEqual(found(""), []);
});

it("a find matches by address or maker too, and says what it matched by", () => {
  const { house } = read();
  const found = (query: string) => foundIn(house, query).map(({ device, by }) => [device.name, by]);
  assert.deepEqual(found("4.61"), [["kestrel", "192.168.4.61"]]);
  assert.deepEqual(found("example"), [
    ["kestrel", "Example Computers"],
    ["Porch light", "Example Lamps"],
  ]);
  assert.equal(foundSaid(2, house), "2 of 10 devices");
});

it("a found device says where it is: its storey by name, or at rest", () => {
  const { house } = read();
  assert.deepEqual(
    [IDS.kestrel, IDS.wren, IDS.gull].map((id) => whereOf(held(house, id), house)),
    ["Upstairs", "Basement", "at rest"],
  );
});

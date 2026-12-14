// What each row of the outline says before it's opened: a row's few words
// and its one figure, how a device's window and mark are drawn, and what a
// find matches.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Device } from "../model.ts";
import {
  deviceOf,
  deviceSaid,
  foundIn,
  foundSaid,
  idOf,
  LINE_IN,
  lineSaid,
  litOf,
  partsOf,
  signalOf,
  spanIn,
  storeySaid,
  strengthOf,
  whereOf,
} from "../outline.ts";
import { type House, houseOf } from "../storeys.ts";
import {
  changed,
  first,
  IDS,
  networkFrom,
  records,
  silent,
  type Told,
  uncounted,
} from "./house.ts";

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

it("the line in is named apart from every storey and device", () => {
  assert.deepEqual(partsOf(LINE_IN), ["line"]);
});

it("a storey says how many devices it holds, what is worth a look, and what it carries", () => {
  const { network, house } = read();
  const [upstairs, main, basement] = house.storeys;
  assert.ok(upstairs && main && basement, "the house has three storeys");
  assert.deepEqual(storeySaid(upstairs, network, house, true), {
    says: "3 devices",
    asks: "its 2.4 GHz radio is busy",
    whole:
      "Upstairs' 2.4 GHz radio, on channel 6, is busy 55% of the time. Hall printer has a weak signal to Upstairs: \u221278 dBm, and from \u221270 down its speed falls.",
    figure: "42.7 Mb/s now",
  });
  assert.deepEqual(storeySaid(main, network, house, true), {
    says: "2 devices",
    asks: "",
    whole: "",
    figure: "6.70 Mb/s now",
  });
  assert.equal(storeySaid(basement, network, house, true).says, "2 devices \u00b7 the router");
});

/** The house with every speed eero counted told as nothing moving either way. */
function still(): readonly Told[] {
  return records.map((record) =>
    record["speed"] === undefined
      ? record
      : { ...record, speed: { ...(record["speed"] as object), down_mbps: 0, up_mbps: 0 } },
  );
}

it("a storey whose devices carry nothing is idle, and one eero counts none of says no figure", () => {
  const quiet = read(still());
  assert.equal(
    storeySaid(first(quiet.house.storeys), quiet.network, quiet.house, true).figure,
    "idle",
  );
  // On most reads eero gives neither way, and net tells each speed with both null.
  const none = read(uncounted());
  assert.equal(
    storeySaid(first(none.house.storeys), none.network, none.house, true).figure,
    "",
    "a storey eero counted nothing on said a figure",
  );
  assert.equal(
    deviceSaid(held(none.house, IDS.printer), none.network).figure,
    "",
    "a device eero counted neither way of said it was idle",
  );
});

it("on a read where eero counted no speed, the line in alone says so, once", () => {
  const none = read(uncounted());
  assert.equal(lineSaid(none.network, none.house, true).figure, "not counted");
  // A house no speed is told of at all, as one of Wi-Fi points alone, says nothing.
  const untold = read(records.map((record) => ({ ...record, speed: undefined })));
  assert.equal(lineSaid(untold.network, untold.house, true).figure, "");
});

it("what eero last counted isn't said as now once eero has stopped answering", () => {
  const stale = read(silent("eero", "eero's record stopped being written at its last read"));
  assert.equal(
    storeySaid(first(stale.house.storeys), stale.network, stale.house, true).figure,
    "42.7 Mb/s",
  );
  assert.equal(lineSaid(stale.network, stale.house, true).figure, "50.2 Mb/s");
});

it("what was counted before net's feed stopped isn't said as now either", () => {
  // The records stand as they last were while net is away, eero's source still answering.
  const { network, house } = read();
  assert.equal(storeySaid(first(house.storeys), network, house, false).figure, "42.7 Mb/s");
  assert.equal(lineSaid(network, house, false).figure, "50.2 Mb/s");
  assert.equal(storeySaid(first(house.storeys), network, house, true).figure, "42.7 Mb/s now");
});

it("a caller that doesn't say whether the page is live says no figure as now", () => {
  // Each caller must say, which the page's own are held to as they are typechecked. These
  // cases aren't, so this holds what one that left it out would draw: the weaker claim.
  const { network, house } = read();
  const unsaid = [network, house] as unknown as [typeof network, typeof house, boolean];
  assert.equal(storeySaid(first(house.storeys), ...unsaid).figure, "42.7 Mb/s");
  assert.equal(lineSaid(...unsaid).figure, "50.2 Mb/s");
});

it("while the modem's pages don't answer, the line in says so after its provider", () => {
  // net tells no modem then, only that its source isn't answering.
  const unanswered = silent("modem", "its system page didn't answer").filter(
    (record) => record.key !== "device:modem" && !record.key.startsWith("concern:lost"),
  );
  const { network, house } = read(unanswered);
  const said = lineSaid(network, house, true);
  assert.deepEqual(
    [said.says, said.aside, said.asks],
    ["Example ISP", "the modem isn't answering", ""],
  );
  assert.equal(lineSaid(read().network, read().house, true).aside, "");
});

it("a Wi-Fi point that is down says so in its row's words: no way out known", () => {
  const down = read(
    changed(`device:${IDS.upstairs}`, (record) => ({ ...record, path: undefined })),
  );
  assert.equal(
    storeySaid(first(down.house.storeys), down.network, down.house, true).says,
    "3 devices \u00b7 no way out known",
  );
});

it("a device says its band, what is asked of it, and the one figure of what it carries", () => {
  const { network, house } = read();
  const said = (id: string) => deviceSaid(held(house, id), network);
  assert.deepEqual(said(IDS.kestrel), {
    says: "5 GHz",
    asks: "",
    whole: "",
    figure: "40.5 Mb/s",
    doing: undefined,
    quiet: undefined,
  });
  assert.deepEqual(said(IDS.printer), {
    says: "2.4 GHz",
    asks: "faint, \u221278 dBm",
    whole:
      "Hall printer has a weak signal to Upstairs: \u221278 dBm, and from \u221270 down its speed falls.",
    figure: "idle",
    doing: undefined,
    quiet: undefined,
  });
  assert.deepEqual([said(IDS.tern).says, said(IDS.tern).figure], ["by wire", "6.70 Mb/s"]);
  assert.deepEqual([said(IDS.closet).says, said(IDS.closet).figure], ["switch", ""]);
  // Wren is heard on no link net can name, so its own radio says its band.
  assert.deepEqual([said(IDS.wren).says, said(IDS.wren).figure], ["5 GHz", "800 kb/s"]);
});

it("the line in says its provider, what is worth a look on it, and what the house carries", () => {
  const { network, house } = read();
  assert.deepEqual(lineSaid(network, house, true), {
    says: "Example ISP",
    aside: "",
    asks: "one channel is losing data",
    whole:
      "The modem's downstream channel 16 has lost 878 pieces of data it couldn't repair since the modem started, against at most 12 on any other; if that keeps climbing, Example ISP can check the line.",
    figure: "50.2 Mb/s now",
  });
  const unnamed = read(records.filter((record) => record.kind !== "internet"));
  assert.equal(lineSaid(unnamed.network, unnamed.house, true).says, "the modem");
});

it("a window is lit for a device heard, whole where it is busy, hollow where it is faint", () => {
  const { network, house } = read();
  const [upstairs] = house.storeys;
  assert.deepEqual(
    upstairs?.devices.map((device) => [device.name, litOf(device, network)]),
    [
      ["Hall printer", "faint"],
      ["kestrel", "busy"],
      ["Office", "lit"],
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

it("a device's own mark is its signal's arcs, or a plug on a wire", () => {
  const { network, house } = read();
  const mark = (id: string) => signalOf(held(house, id), network);
  assert.deepEqual([IDS.kestrel, IDS.tv, IDS.printer, IDS.tern, IDS.closet].map(mark), [
    3,
    2,
    1,
    "wired",
    "wired",
  ]);
  assert.equal(mark(IDS.wren), 0, "a client on Wi-Fi that net put on no link was drawn on a wire");
  assert.deepEqual(
    [-52, -60, -61, -70, -78].map((dbm) => strengthOf(dbm).word),
    ["strong", "fair", "fair", "faint", "faint"],
  );
});

it("a device on Wi-Fi that net gave no signal for lights no arc", () => {
  const unheard = changed(`link:${IDS.upstairs}|${IDS.kestrel}`, (record) => ({
    ...record,
    signal_dbm: null,
  }));
  const { network, house } = read(unheard);
  assert.equal(signalOf(held(house, IDS.kestrel), network), 0);
});

it("a find matches devices by name wherever they are", () => {
  const { house } = read();
  const found = (query: string) => foundIn(house, query).map(({ device, by }) => [device.name, by]);
  assert.deepEqual(found("t"), [
    ["Hall printer", undefined],
    ["kestrel", undefined],
    ["<b>Den</b> TV", undefined],
    ["tern", undefined],
    ["Closet switch", undefined],
  ]);
  assert.deepEqual(found("  PRINT "), [["Hall printer", undefined]]);
  assert.deepEqual(found("upstairs"), [], "a storey is no device");
  assert.deepEqual(found(""), []);
  assert.deepEqual(found("   "), [], "a find of spaces alone found something");
});

it("what a find matched is found in the name as written, whatever lowering does to it", () => {
  assert.deepEqual(spanIn("Hall printer", "PRINT"), [5, 10]);
  assert.equal(spanIn("Hall printer", "zzz"), undefined);
  // A dotted capital I lowers to two letters, which moves every place after it by one.
  const name = "\u0130stanbul TV";
  const span = spanIn(name, "tv");
  assert.ok(span, "a name holding a letter that lowers longer wasn't matched");
  assert.equal(name.slice(...span), "TV");
});

it("a find matches by address or maker too, and says what it matched by", () => {
  const { house } = read();
  const found = (query: string) => foundIn(house, query).map(({ device, by }) => [device.name, by]);
  assert.deepEqual(found("4.61"), [["kestrel", "192.168.4.61"]]);
  assert.deepEqual(found("example"), [["kestrel", "Example Computers"]]);
  assert.equal(foundSaid(1, house), "1 of 7 devices");
});

it("a found device says where it is: its storey by name", () => {
  const { house } = read();
  assert.deepEqual(
    [IDS.kestrel, IDS.wren].map((id) => whereOf(held(house, id), house)),
    ["Upstairs", "Basement"],
  );
});

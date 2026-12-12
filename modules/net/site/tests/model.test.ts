// What the network page makes of net's records, told as net's daemon tells
// them, one watch a kind.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { networkOf } from "../model.ts";
import { changed, IDS, NOW, networkFrom, records, told } from "./house.ts";

const DAY = 86_400;

it("nothing is drawn until every kind has been told once", () => {
  const { watched, kinds } = told(records.filter((record) => record.kind !== "internet"));
  assert.equal(networkOf(watched, kinds), undefined);
});

it("an empty kind, once told, still lets the network be drawn", () => {
  const { watched } = told(records.filter((record) => record.kind !== "concern"));
  const kinds = new Set(["device", "link", "source", "internet", "concern"]);
  assert.deepEqual(networkOf(watched, kinds)?.concerns, []);
});

it("concerns come worst first by their rank, not in the order a watch hears them", () => {
  assert.deepEqual(
    networkFrom().concerns.map((concern) => concern.kind),
    ["lost", "busy", "weak"],
  );
});

it("a concern net gave no rank goes after every one it placed", () => {
  const unranked = changed("concern:lost:modem:downstream channel 16", (record) => ({
    ...record,
    rank: undefined,
  }));
  assert.equal(networkFrom(unranked).concerns.at(-1)?.kind, "lost");
});

it("a concern's own kind is read from its concern field, not the record's kind", () => {
  const [worst] = networkFrom().concerns;
  assert.deepEqual(
    { kind: worst?.kind, device: worst?.device, on: worst?.on },
    { kind: "lost", device: "modem", on: "downstream channel 16" },
  );
});

it("a record that can't be read is left out and named, the rest still drawn", () => {
  const network = networkFrom();
  assert.deepEqual(network.unread, ["device device:mac:00:00:5e:00:53:99"]);
  assert.equal(network.devices.length, 14);
});

it("net's names are read into the page's own, and only what the page draws", () => {
  const network = networkFrom();
  const kestrel = network.devices.find((device) => device.id === IDS.kestrel);
  assert.deepEqual(kestrel?.speed, { downMbps: 38, upMbps: 2.5 });
  assert.deepEqual(kestrel?.path, { through: ["eero:3", "eero:2", "eero:1", "modem"] });
  const upstairs = network.devices.find((device) => device.id === IDS.upstairs);
  assert.deepEqual(upstairs?.radios[0], { name: "2.4 GHz", busyPct: 55 });
});

it("what eero alone says of a device is read from the record's detail", () => {
  const network = networkFrom();
  const kestrel = network.devices.find((device) => device.id === IDS.kestrel);
  assert.deepEqual(
    { joined: kestrel?.joinedAt, heard: kestrel?.heardAt, on: kestrel?.lastOn },
    { joined: NOW - 12 * DAY, heard: NOW - 40, on: "eero:3" },
  );
  const tablet = network.devices.find((device) => device.id === IDS.tablet);
  assert.deepEqual(
    { joined: tablet?.joinedAt, heard: tablet?.heardAt, on: tablet?.lastOn },
    { joined: undefined, heard: undefined, on: undefined },
  );
});

it("a moment eero wrote as no date is read as none", () => {
  const garbled = changed(`device:${IDS.gull}`, (record) => ({
    ...record,
    detail: { eero: { last_active: "lately", node: 2 } },
  }));
  const gull = networkFrom(garbled).devices.find((device) => device.id === IDS.gull);
  assert.deepEqual([gull?.heardAt, gull?.lastOn], [undefined, undefined]);
});

it("a link keeps its medium, its rate where net gave one, and its signal", () => {
  const network = networkFrom();
  const between = (a: string, b: string) =>
    network.links.find((link) => link.a.device === a && link.b.device === b);
  const backhaul = between(IDS.upstairs, IDS.main);
  assert.deepEqual(
    [backhaul?.medium, backhaul?.speedMbps, backhaul?.signalDbm, backhaul?.channel],
    ["wifi", undefined, -61, 36],
  );
  assert.deepEqual(between(IDS.basement, "modem")?.a, {
    device: IDS.basement,
    radio: undefined,
    port: "wan",
  });
});

it("the modem's channels keep what each lost, and a reading it didn't give is none", () => {
  const modem = networkFrom().devices.find((device) => device.id === "modem")?.modem;
  assert.equal(modem?.address, "100.64.0.98/20");
  assert.deepEqual(
    modem?.downstream.map((channel) => [channel.channel, channel.uncorrectable, channel.snrDb]),
    [
      [13, 4, 40.1],
      [14, 0, 39.8],
      [15, 12, 40.4],
      [16, 878, 38.6],
      [17, 3, 40],
      [18, undefined, undefined],
      [19, 7, 39.5],
      [159, 0, 41.2],
    ],
  );
  assert.equal(modem?.upstream[3]?.powerDbmv, undefined);
});

it("the sources come by name, and the internet is the one record of its kind", () => {
  const network = networkFrom();
  assert.deepEqual(network.sources, [
    { name: "eero", state: "answering" },
    { name: "modem", state: "answering" },
  ]);
  assert.deepEqual(network.internet, {
    provider: "Example ISP",
    downMbps: 940,
    upMbps: 38,
    measuredAt: NOW - 7200,
  });
});

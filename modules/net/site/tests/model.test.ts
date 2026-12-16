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

it("the consoles away come last on first, one with no time last, and hold back no drawing", () => {
  const away = (end: string, name: string, since: number | null) => ({
    key: `away:mac:${end}`,
    kind: "away",
    id: `mac:${end}`,
    name,
    since,
  });
  const these = [away("60", "Old", null), ...records, away("61", "Switch", NOW - DAY)];
  // Two last on in the one second, and two of one name, stand in one order however heard.
  const tied = [away("71", "Pad", NOW), away("70", "Pad", NOW), away("72", "Deck", NOW)];
  const first = (heard: typeof tied) =>
    networkFrom([...records, ...heard])
      .away.slice(0, 3)
      .map(({ id }) => id);
  assert.deepEqual(first(tied), ["mac:72", "mac:70", "mac:71"]);
  assert.deepEqual(first([...tied].reverse()), ["mac:72", "mac:70", "mac:71"]);
  assert.deepEqual(
    networkFrom(these).away.map(({ name, since }) => [name, since]),
    [
      ["Switch", NOW - DAY],
      ["<b>Deck</b>", NOW - 2 * DAY],
      ["Old", undefined],
    ],
  );
  // Told the kinds a daemon from before consoles away tells, not the page's own list, so a
  // page that came to wait on them is caught.
  const { watched, kinds } = told(records.filter((record) => record.kind !== "away"));
  assert.ok(!kinds.has("away"), "the daemon from before told consoles away");
  assert.deepEqual(networkOf(watched, kinds)?.away, [], "the house waited on consoles away");
});

it("concerns come worst first by their rank, not in the order a watch hears them", () => {
  // A watch hears records by key, so the house is told here last record first.
  assert.deepEqual(
    networkFrom([...records].reverse()).concerns.map((concern) => concern.kind),
    ["lost", "busy", "weak", "ceiling", "ceiling"],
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
  // No record of net's lacks its name, so one that does is told here alone.
  const nameless = {
    key: "device:mac:00:00:5e:00:53:99",
    kind: "device",
    id: "mac:00:00:5e:00:53:99",
  };
  const network = networkFrom([...records, nameless]);
  assert.deepEqual(network.unread, ["device device:mac:00:00:5e:00:53:99"]);
  assert.equal(network.devices.length, 11);
  assert.deepEqual(networkFrom().unread, [], "the house as net tells it wasn't read whole");
});

it("a thermostat's and a TV's own figures are read from their devices, and no one else's", () => {
  const network = networkFrom();
  const of = (id: string) => network.devices.find((device) => device.id === id);
  assert.deepEqual(of(IDS.office)?.thermostat, {
    answering: true,
    readAt: NOW,
    temperatureC: 21.9,
    humidity: 47,
    running: "heating",
    mode: "heat",
    targetC: 22,
    heatBelowC: 20,
    coolAboveC: 25,
    sensors: [
      { name: "Bedroom", temperatureC: 20.5, occupied: false },
      { name: "Kitchen", temperatureC: 22.4, occupied: true },
    ],
  });
  assert.deepEqual(of(IDS.tv)?.television, { power: "on", answering: true, app: undefined });
  assert.deepEqual(
    [of(IDS.kestrel)?.thermostat, of(IDS.kestrel)?.television],
    [undefined, undefined],
    "a device net asks nothing of was read as a thermostat or a TV",
  );
});

it("a thermostat net tells no answer from, nor its figures, is read as silent with none", () => {
  const silent = changed(`device:${IDS.office}`, (record) => ({
    ...record,
    thermostat: { answering: false, read_at: null, temperature_c: null, sensors: [{ name: 7 }] },
  }));
  const office = networkFrom(silent).devices.find((device) => device.id === IDS.office);
  assert.deepEqual(office?.thermostat, {
    answering: false,
    readAt: undefined,
    temperatureC: undefined,
    humidity: undefined,
    running: undefined,
    mode: undefined,
    targetC: undefined,
    heatBelowC: undefined,
    coolAboveC: undefined,
    sensors: [],
  });
});

it("a field net tells as null, as it does each a source didn't give, is read as none", () => {
  const network = networkFrom();
  const tv = network.devices.find((device) => device.id === IDS.tv);
  assert.deepEqual(
    [tv?.vendor, tv?.model, tv?.upS, tv?.speed],
    [undefined, undefined, undefined, undefined],
  );
  const wired = network.links.find((link) => link.a.device === IDS.tern);
  assert.deepEqual(
    [wired?.speedMbps, wired?.channel, wired?.signalDbm],
    [undefined, undefined, undefined],
  );
});

it("a speed eero gave neither way of, as on most reads, is kept as counted neither way", () => {
  const uncounted = changed(`device:${IDS.kestrel}`, (record) => ({
    ...record,
    speed: { ...(record["speed"] as object), down_mbps: null, up_mbps: null },
  }));
  const kestrel = networkFrom(uncounted).devices.find((device) => device.id === IDS.kestrel);
  assert.deepEqual(kestrel?.speed, { downMbps: undefined, upMbps: undefined });
});

it("net's names are read into the page's own, and only what the page draws", () => {
  const network = networkFrom();
  const kestrel = network.devices.find((device) => device.id === IDS.kestrel);
  assert.deepEqual(kestrel?.speed, { downMbps: 38, upMbps: 2.5 });
  assert.deepEqual(kestrel?.path, { through: ["eero:3", "eero:2", "eero:1", "modem"] });
  const upstairs = network.devices.find((device) => device.id === IDS.upstairs);
  assert.deepEqual(upstairs?.radios[0], { name: "2.4 GHz", busyPct: 55 });
});

it("when eero first saw a device is read from the record's detail, as eero writes it", () => {
  const network = networkFrom();
  const joined = (id: string) => network.devices.find((device) => device.id === id)?.joinedAt;
  // eero writes a moment to the thousandth of a second, and some to the millionth.
  assert.equal(joined(IDS.kestrel), NOW - 12 * DAY);
  assert.equal(joined(IDS.printer), Date.UTC(2020, 10, 13, 22, 18, 36) / 1000);
  assert.equal(joined(IDS.closet), undefined, "a device eero doesn't tell of joined all the same");
});

it("a moment eero wrote as no date is read as none", () => {
  const garbled = changed(`device:${IDS.kestrel}`, (record) => ({
    ...record,
    detail: { eero: { first_seen: "lately" } },
  }));
  const kestrel = networkFrom(garbled).devices.find((device) => device.id === IDS.kestrel);
  assert.equal(kestrel?.joinedAt, undefined);
});

it("a link keeps its medium, its rate where net gave one, and its signal", () => {
  const network = networkFrom();
  const between = (a: string, b: string) =>
    network.links.find((link) => link.a.device === a && link.b.device === b);
  const backhaul = between(IDS.upstairs, IDS.main);
  assert.deepEqual(
    [backhaul?.medium, backhaul?.speedMbps, backhaul?.signalDbm, backhaul?.channel],
    ["wifi", undefined, undefined, 36],
  );
  const joined = between(IDS.kestrel, IDS.upstairs);
  assert.deepEqual(
    [joined?.medium, joined?.speedMbps, joined?.signalDbm, joined?.channel],
    ["wifi", 866, -52, 36],
  );
  assert.deepEqual(between("modem", IDS.basement)?.b, {
    device: IDS.basement,
    radio: undefined,
    port: "1",
  });
});

it("the modem's channels keep what each lost: a wide one no number, one off no reading", () => {
  const modem = networkFrom().devices.find((device) => device.id === "modem")?.modem;
  assert.deepEqual(
    modem?.downstream.map((channel) => [
      channel.channel,
      channel.kind,
      channel.uncorrectable,
      channel.snrDb,
      channel.active,
    ]),
    [
      [13, "sc-qam", 4, 40.1, true],
      [14, "sc-qam", 0, 39.8, true],
      [15, "sc-qam", 12, 40.4, true],
      [16, "sc-qam", 878, 38.6, true],
      [17, "sc-qam", 3, 40, true],
      [18, "sc-qam", 9, 39.9, true],
      [19, "sc-qam", 7, 39.5, true],
      // The wide channel DOCSIS 3.1 added, which net tells by where it sits and no number.
      [undefined, "ofdm", 0, 41.2, true],
    ],
  );
  assert.equal(modem?.downstream.at(-1)?.frequencyHz, 663_000_000);
  assert.deepEqual(
    modem?.upstream.map((channel) => [
      channel.channel,
      channel.kind,
      channel.powerDbmv,
      channel.active,
    ]),
    [
      [1, "atdma", 44, true],
      [2, "atdma", 43.5, true],
      [3, "atdma", 45, true],
      [4, "atdma", 44.5, true],
      // The two the modem has switched off, told with no figure.
      [0, "ofdma", undefined, false],
      [1, "ofdma", undefined, false],
    ],
  );
});

it("the sources come by name, and the internet is the one record of its kind", () => {
  const network = networkFrom();
  assert.deepEqual(network.sources, [
    { name: "eero", state: "answering", readAt: NOW, since: undefined, reason: undefined },
    { name: "modem", state: "answering", readAt: NOW, since: undefined, reason: undefined },
    { name: "switch", state: "answering", readAt: NOW - 50, since: undefined, reason: undefined },
  ]);
  assert.deepEqual(network.internet, {
    provider: "Example ISP",
    downMbps: 940,
    upMbps: 38,
    measuredAt: NOW - 7200,
  });
});

it("a source that stopped answering keeps when it last did, since when, and net's reason", () => {
  const stopped = changed("source:eero", (record) => ({
    ...record,
    state: "unreachable",
    read_at: NOW - 900,
    since: NOW - 900,
    reason: "eero's record stopped being written at its last read",
  }));
  assert.deepEqual(networkFrom(stopped).sources[0], {
    name: "eero",
    state: "unreachable",
    readAt: NOW - 900,
    since: NOW - 900,
    reason: "eero's record stopped being written at its last read",
  });
});

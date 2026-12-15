// What is worth a look, and where it is said: on the row it belongs to, in
// a few words while it's shut, and as a row of its own once it opens.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Device } from "../model.ts";
import { houseOf } from "../storeys.ts";
import {
  about,
  lineLooks,
  losing,
  onDevice,
  onLine,
  onStorey,
  saidOf,
  storeyLooks,
} from "../worth.ts";
import {
  changed,
  first,
  IDS,
  networkFrom,
  records,
  saidSilent,
  switchSilent,
  type Told,
} from "./house.ts";

function read(these: readonly Told[] = records) {
  const network = networkFrom(these);
  return { network, house: houseOf(network) };
}

/** The device `id` of `house`, which the case's house holds. */
function held(house: ReturnType<typeof houseOf>, id: string): Device {
  const device = house.byId.get(id);
  assert.ok(device, `the house holds ${id}`);
  return device;
}

const concern = (kind: string, device: string, more: object = {}): Told => ({
  key: `concern:${kind}:${device}`,
  kind: "concern",
  concern: kind,
  device,
  says: `Something ${kind} about it.`,
  rank: 9,
  ...more,
});

it("each concern is said on the row it belongs to: its storey, or the line in", () => {
  const { network, house } = read();
  const kinds = (concerns: readonly { readonly kind: string }[]) =>
    concerns.map((each) => each.kind);
  assert.deepEqual(kinds(onStorey(network, house, IDS.upstairs)), ["busy", "weak"]);
  assert.deepEqual(kinds(onStorey(network, house, IDS.main)), []);
  assert.deepEqual(kinds(onLine(network, house)), ["lost"]);
});

it("the internet's own ceiling is the line's speed and no fault, so no row says it", () => {
  const { network, house } = read();
  assert.deepEqual(
    network.concerns.filter((each) => each.kind === "ceiling").map((each) => each.on),
    ["down", "up"],
    "net tells the house's two ceilings",
  );
  assert.deepEqual(
    onLine(network, house).map((each) => each.kind),
    ["lost"],
  );
});

it("a shut row says the worst alone, in a few words", () => {
  const { network, house } = read();
  assert.equal(saidOf(onStorey(network, house, IDS.upstairs), house), "its 2.4 GHz radio is busy");
  assert.equal(saidOf(onLine(network, house), house), "one channel is losing data");
  assert.equal(saidOf([], house), "");
});

it("a storey whose only concern is a device's names the device", () => {
  const { network, house } = read(
    records.filter((record) => !record.key.startsWith("concern:busy")),
  );
  assert.equal(
    saidOf(onStorey(network, house, IDS.upstairs), house),
    "Hall printer is faintly heard",
  );
});

it("several channels losing data are one saying, counted", () => {
  const second = concern("lost", "modem", { on: "downstream channel 13", rank: 0.5 });
  const { network, house } = read([...records, { ...second, key: "concern:lost:modem:13" }]);
  assert.equal(saidOf(onLine(network, house), house), "2 channels are losing data");
  assert.deepEqual(
    [...losing(network, house)]
      .map((each) => each.channel)
      .sort((one, other) => (one ?? 0) - (other ?? 0)),
    [13, 16],
  );
});

it("a wide channel losing data is told by where it sits, as net names one with no number", () => {
  // As net words it (modules/net/src/room.rs): the kind and the frequency, to a tenth.
  const on = "downstream ofdm channel at 663.0 MHz";
  const wide = concern("lost", "modem", { on, says: `The modem's ${on} has lost 1500.` });
  const { network, house } = read([
    ...records.filter((record) => !record.key.startsWith("concern:lost")),
    wide,
  ]);
  assert.deepEqual(
    [...losing(network, house)].map((each) => [each.kind, each.frequencyHz]),
    [["ofdm", 663_000_000]],
  );
  assert.equal(saidOf(onLine(network, house), house), "one channel is losing data");
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says, look.figure]),
    [["Channel at 663.0 MHz, down", "data lost past mending, in 12 days", "0"]],
  );
});

it("a device filling the line and one on a slow cable are said by name", () => {
  const fills = concern("fills", IDS.kestrel, { on: "up" });
  const slow = concern("slow", IDS.tern, { other: IDS.main });
  const { network, house } = read([...records, fills, slow]);
  assert.equal(saidOf(about(network, IDS.kestrel), house), "kestrel fills the line up");
  assert.equal(saidOf(about(network, IDS.tern), house), "tern is on a slow cable");
  assert.equal(
    onDevice(first(about(network, IDS.kestrel)), network, held(house, IDS.kestrel)),
    "fills the line up",
  );
});

it("a device's own row says what is asked of it: faint, with its signal", () => {
  const { network, house } = read();
  const [weak] = about(network, IDS.printer);
  assert.ok(weak, "the printer is faintly heard");
  assert.equal(onDevice(weak, network, held(house, IDS.printer)), "faint, \u221278 dBm");
});

it("a slow cable on a device's row names its speed where net gave one", () => {
  const slow = concern("slow", IDS.tern, { other: IDS.main });
  const wired = changed(`link:${IDS.main}|${IDS.tern}`, (record) => ({
    ...record,
    speed_mbps: 100,
  }));
  const { network, house } = read([...wired, slow]);
  assert.equal(
    onDevice(first(about(network, IDS.tern)), network, held(house, IDS.tern)),
    "slow cable, 100 Mb/s",
  );
});

it("a concern of a kind the page doesn't know is said in net's own words", () => {
  const odd = concern("odd", IDS.tern);
  const { network, house } = read([...records, odd]);
  assert.equal(saidOf(about(network, IDS.tern), house), "Something odd about it");
});

it("a storey opened says its own concerns as rows: a busy radio with its meter", () => {
  const { network, house } = read();
  assert.deepEqual(storeyLooks(network, house, IDS.upstairs), [
    {
      name: "2.4 GHz radio",
      says: "busy",
      share: 0.55,
      figure: "55%",
      whole: "Upstairs' 2.4 GHz radio, on channel 6, is busy 55% of the time.",
    },
  ]);
});

it("a point on a slow cable says its port and the cable's speed", () => {
  const slow = concern("slow", IDS.main, { other: IDS.basement });
  const wired = changed(`link:${IDS.basement}|${IDS.main}`, (record) => ({
    ...record,
    speed_mbps: 100,
  }));
  const { network, house } = read([...wired, slow]);
  assert.deepEqual(
    storeyLooks(network, house, IDS.main).map((look) => [look.name, look.says, look.figure]),
    [["Its cable, port 1", "slow", "100 Mb/s"]],
  );
});

it("the line in opened says the channel losing data, what it lost and over how long", () => {
  const { network, house } = read();
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says, look.share, look.figure]),
    [["Channel 16, down", "data lost past mending, in 12 days", undefined, "878"]],
  );
  assert.deepEqual(
    [...losing(network, house)].map((each) => each.channel),
    [16],
  );
});

it("a concern about the modem that names no channel is said in net's words", () => {
  const odd = concern("odd", "modem");
  const { network, house } = read([...records.filter((record) => record.kind !== "concern"), odd]);
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says]),
    [["The modem", "Something odd about it"]],
  );
  assert.deepEqual([...losing(network, house)], []);
});

it("a slow cable to a modem whose pages don't answer is still said on the line in", () => {
  // net files the router's cable to the modem on the modem, by its id, read or not
  // (modules/net/src/room.rs), and names a modem it didn't read by that id.
  const slow = concern("slow", "modem", {
    on: "ethernet",
    other: IDS.basement,
    says: "modem's cable to Basement runs at 100 Mb/s.",
  });
  const unanswered = records.filter(
    (record) => record.key !== "device:modem" && record.kind !== "concern",
  );
  const { network, house } = read([...unanswered, slow]);
  assert.equal(house.modem, undefined, "net tells no modem while its pages don't answer");
  assert.deepEqual(
    onLine(network, house).map((each) => each.kind),
    ["slow"],
  );
  assert.equal(saidOf(onLine(network, house), house), "Modem is on a slow cable");
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says]),
    [["The modem", "modem's cable to Basement runs at 100 Mb/s"]],
  );
  // With the modem read, the same concern is said the same way.
  const read_ = read([...records.filter((record) => record.kind !== "concern"), slow]);
  assert.equal(saidOf(onLine(read_.network, read_.house), read_.house), "Modem is on a slow cable");
});

/** net's concern for a switch whose pages stopped answering where its reader looks for it. */
const STOPPED = saidSilent("its pages can stop");
/** And for one eero lists at another address than the one its reader is set to read. */
const MOVED = saidSilent("eero lists its hardware address");
/** Where net ranks a silent switch in the cases' house: after a channel that loses data. */
const AFTER_A_LOSS = 3;

/**
 * The house with its own concerns gone and the switch silent as net tells one: none of the
 * switch's own devices, its source unreachable, and `said`, or `says` in its place.
 */
function silentSwitch(more: readonly Told[] = [], said = STOPPED, says = said["says"]) {
  const quiet = { ...said, says, rank: AFTER_A_LOSS };
  const rest = records.filter((record) => record.kind !== "concern");
  return read(switchSilent(quiet, [...rest, ...more]));
}

it("a switch that stopped answering has no row of its own, so the line in says it", () => {
  const { network, house } = silentSwitch();
  assert.deepEqual(
    [...house.byId.values()].filter((device) => device.roles.includes("switch")),
    [],
    "net tells no device for a silent switch",
  );
  assert.equal(
    network.sources.find((source) => source.name === "switch")?.state,
    "unreachable",
    "net tells the switch's source as not answering",
  );
  assert.deepEqual(
    onLine(network, house).map((each) => each.kind),
    ["unanswered"],
  );
  assert.equal(
    saidOf(onLine(network, house), house),
    "The switch hasn't answered for 5 d 8 h",
    "the shut row says how long and leaves the mending to the sentence",
  );
  assert.deepEqual(
    house.storeys.flatMap((storey) => onStorey(network, house, storey.point.id)),
    [],
    "no storey says it too",
  );
});

it("the line in opened names the switch, that it hasn't answered, and for how long", () => {
  const { network, house } = silentSwitch();
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says, look.share, look.figure]),
    [["The switch", "hasn't answered", undefined, "5 d 8 h"]],
  );
  assert.deepEqual(
    lineLooks(network, house).map((look) => look.whole),
    [STOPPED["says"]],
    "net's whole sentence, the mending in it, is said where the pointer rests",
  );
});

it("a switch eero lists at another address is said the same way, by how long", () => {
  const { network, house } = silentSwitch([], MOVED);
  assert.equal(saidOf(onLine(network, house), house), "The switch hasn't answered for 2 h");
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says, look.share, look.figure]),
    [["The switch", "hasn't answered", undefined, "2 h"]],
  );
  assert.deepEqual(
    lineLooks(network, house).map((look) => look.whole),
    [MOVED["says"]],
    "net's whole sentence, the two addresses in it, is said where the pointer rests",
  );
});

it("a channel losing data is said before a silent switch, as net ranks them", () => {
  const lost = records.filter((record) => record.key.startsWith("concern:lost"));
  const { network, house } = silentSwitch(lost);
  assert.deepEqual(
    onLine(network, house).map((each) => each.kind),
    ["lost", "unanswered"],
  );
  assert.equal(saidOf(onLine(network, house), house), "one channel is losing data");
  assert.deepEqual(
    lineLooks(network, house).map((look) => look.name),
    ["Channel 16, down", "The switch"],
  );
});

it("a silence net words another way is said in net's words, with no figure made up", () => {
  const { network, house } = silentSwitch([], STOPPED, "The switch is quiet.");
  assert.equal(saidOf(onLine(network, house), house), "The switch is quiet");
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says, look.figure]),
    [["The switch", "is quiet", ""]],
    "the row names the switch once: what follows its name is what it says",
  );
});

it("a silence that opens with another name than the row's is said whole beside it", () => {
  const { network, house } = silentSwitch([], STOPPED, "Its pages are quiet; no more is known.");
  assert.equal(saidOf(onLine(network, house), house), "Its pages are quiet");
  assert.deepEqual(
    lineLooks(network, house).map((look) => [look.name, look.says, look.figure]),
    [["The switch", "Its pages are quiet", ""]],
  );
});

it("a concern of any other kind about a device with no row is said on no row", () => {
  const gone = concern("weak", "aa:bb:cc:00:00:99");
  const { network, house } = read([...records.filter((record) => record.kind !== "concern"), gone]);
  assert.deepEqual(onLine(network, house), []);
  assert.deepEqual(
    house.storeys.flatMap((storey) => onStorey(network, house, storey.point.id)),
    [],
  );
});

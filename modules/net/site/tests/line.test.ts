// The line in, opened: its channels as bars, what it carries now, and
// whether the modem keeps a page a browser opens.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { flowing, pageOf, stripOf, stripSaid } from "../line.ts";
import type { Channel } from "../model.ts";
import { changed, IDS, networkFrom, records } from "./house.ts";

const channel = (number: number, more: Partial<Channel> = {}): Channel => ({
  channel: number,
  kind: "sc-qam",
  powerDbmv: 2,
  snrDb: 40,
  uncorrectable: 0,
  ...more,
});

it("a channel down stands by how clear it is, one up by how strong, between the least and most", () => {
  const down = stripOf(
    [channel(1, { snrDb: 25 }), channel(2, { snrDb: 45 }), channel(3, { snrDb: 60 })],
    "down",
  );
  assert.deepEqual(
    down.map((bar) => [bar.channel, bar.state, Number(bar.share.toFixed(2))]),
    [
      [1, "read", 0.28],
      [2, "read", 0.7],
      [3, "read", 0.7],
    ],
  );
  const [up] = stripOf([channel(1, { snrDb: undefined, powerDbmv: 40 })], "up");
  assert.deepEqual([up?.state, Number(up?.share.toFixed(2))], ["read", 0.49]);
});

it("the channel losing data stands whole, whatever its reading", () => {
  const bars = stripOf([channel(15), channel(16, { snrDb: 38.6 })], "down", new Set([16]));
  assert.deepEqual(
    bars.map((bar) => [bar.channel, bar.state, bar.share]),
    [
      [15, "read", bars[0]?.share],
      [16, "losing", 0.95],
    ],
  );
  assert.ok(
    (bars[0]?.share ?? 1) < 0.95,
    "a channel that loses none stood as tall as the one that does",
  );
});

it("a channel with no reading keeps its place at the least height, and is never losing", () => {
  const bars = stripOf(
    [channel(17), channel(18, { snrDb: undefined }), channel(19)],
    "down",
    new Set([18]),
  );
  assert.deepEqual(
    bars.map((bar) => [bar.channel, bar.state]),
    [
      [17, "read"],
      [18, "unread"],
      [19, "read"],
    ],
  );
  assert.equal(bars[1]?.share, 0.28);
});

it("the channels keep their places: by number, the wide ones after the narrow", () => {
  const bars = stripOf([channel(159, { kind: "ofdm" }), channel(16), channel(3)], "down");
  assert.deepEqual(
    bars.map((bar) => bar.channel),
    [3, 16, 159],
  );
});

it("a strip says in words how many channels it holds, which lose data and which gave no reading", () => {
  const modem = networkFrom().devices.find((device) => device.id === "modem")?.modem;
  assert.ok(modem, "the house has its modem");
  assert.equal(
    stripSaid(stripOf(modem.downstream, "down", new Set([16])), "down"),
    "8 channels down, channel 16 losing data, 1 with no reading",
  );
  assert.equal(stripSaid(stripOf(modem.upstream, "up"), "up"), "4 channels up, 1 with no reading");
  assert.equal(stripSaid(stripOf([channel(1)], "up"), "up"), "1 channel up");
});

it("what the line carries now is what every device does, each way", () => {
  const { down, up } = flowing(networkFrom());
  assert.deepEqual([Number(down?.toFixed(1)), Number(up?.toFixed(1))], [47.2, 3]);
});

it("a house where eero counts no device carries nothing it can say", () => {
  const uncounted = records.map((record) => ({ ...record, speed: undefined }));
  assert.deepEqual(flowing(networkFrom(uncounted)), { down: undefined, up: undefined });
  const one = changed(
    `device:${IDS.tern}`,
    (record) => ({ ...record, speed: { up_mbps: 2 } }),
    uncounted,
  );
  assert.deepEqual(flowing(networkFrom(one)), { down: undefined, up: 2 });
});

it("the modem's page is offered only where its address is one a browser opens", () => {
  for (const [address, page] of [
    ["192.168.100.1", "http://192.168.100.1/"],
    [" 192.168.100.1 ", "http://192.168.100.1/"],
    ["http://192.168.100.1/status.html", "http://192.168.100.1/status.html"],
    ["https://modem.example/", "https://modem.example/"],
    // As a modem says its place on its provider's network: an address with its mask.
    ["100.64.0.98/20", undefined],
    ["192.168.100.256", undefined],
    ["192.168.100", undefined],
    ["fe80::1", undefined],
    ["modem.example", undefined],
    ["javascript:alert(1)", undefined],
    ["file:///etc/passwd", undefined],
    ["", undefined],
    [undefined, undefined],
  ] as const) {
    assert.equal(pageOf(address), page, `${JSON.stringify(address)} read otherwise`);
  }
});

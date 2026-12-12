// The line in, opened: its channels as bars, what it carries now, and
// where a browser opens the modem's own page.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { flowing, pageOf, stripOf, stripSaid } from "../line.ts";
import type { Channel } from "../model.ts";
import { changed, IDS, networkFrom, uncounted } from "./house.ts";

const channel = (number: number | undefined, more: Partial<Channel> = {}): Channel => ({
  channel: number,
  kind: "sc-qam",
  frequencyHz: undefined,
  powerDbmv: 2,
  snrDb: 40,
  uncorrectable: 0,
  active: true,
  ...more,
});

/** A wide channel down, as net tells one: no number, and where it sits. */
const wide = (frequencyHz: number, more: Partial<Channel> = {}): Channel =>
  channel(undefined, { kind: "ofdm", frequencyHz, ...more });

it("a channel down stands by how clear it is, one up by how strong, between the least and most", () => {
  const down = stripOf(
    [channel(1, { snrDb: 25 }), channel(2, { snrDb: 45 }), channel(3, { snrDb: 60 })],
    "down",
  );
  assert.deepEqual(
    down.map((bar) => [bar.named, bar.state, Number(bar.share.toFixed(2))]),
    [
      ["channel 1", "read", 0.28],
      ["channel 2", "read", 0.7],
      ["channel 3", "read", 0.7],
    ],
  );
  const [up] = stripOf([channel(1, { snrDb: undefined, powerDbmv: 40 })], "up");
  assert.deepEqual([up?.state, Number(up?.share.toFixed(2))], ["read", 0.49]);
});

it("the channel losing data stands whole, whatever its reading", () => {
  const lossy = channel(16, { snrDb: 38.6 });
  const bars = stripOf([channel(15), lossy], "down", new Set([lossy]));
  assert.deepEqual(
    bars.map((bar) => [bar.named, bar.state, bar.share]),
    [
      ["channel 15", "read", bars[0]?.share],
      ["channel 16", "losing", 0.95],
    ],
  );
  assert.ok(
    (bars[0]?.share ?? 1) < 0.95,
    "a channel that loses none stood as tall as the one that does",
  );
});

it("a channel in use with no reading keeps its place at the least height, never losing", () => {
  const unread = channel(18, { snrDb: undefined });
  const bars = stripOf([channel(17), unread, channel(19)], "down", new Set([unread]));
  assert.deepEqual(
    bars.map((bar) => [bar.named, bar.state]),
    [
      ["channel 17", "read"],
      ["channel 18", "unread"],
      ["channel 19", "read"],
    ],
  );
  assert.equal(bars[1]?.share, 0.28);
});

it("a channel the modem has switched off is no bar: it is not a reading missed", () => {
  // As net tells the two wide channels up a modem isn't using: no figure, and not active.
  const off = (number: number): Channel =>
    channel(number, { kind: "ofdma", powerDbmv: undefined, snrDb: undefined, active: false });
  const bars = stripOf([channel(1, { powerDbmv: 44 }), off(0), off(1)], "up");
  assert.deepEqual(
    bars.map((bar) => [bar.named, bar.state]),
    [["channel 1", "read"]],
  );
  assert.equal(stripSaid(bars, "up"), "1 channel up");
  // Down, one the modem isn't locked to is left out the same way.
  assert.deepEqual(stripOf([wide(663_000_000, { active: false })], "down"), []);
});

it("a wide channel down, which has no number, is a bar after the narrow, by where it sits", () => {
  const bars = stripOf(
    [wide(663_000_000), channel(16), wide(455_600_000, { snrDb: 43 }), channel(3)],
    "down",
  );
  assert.deepEqual(
    bars.map((bar) => [bar.named, bar.wide, bar.state]),
    [
      ["channel 3", false, "read"],
      ["channel 16", false, "read"],
      ["the channel at 455.6 MHz", true, "read"],
      ["the channel at 663.0 MHz", true, "read"],
    ],
  );
});

it("a wide channel losing data stands whole, and the strip names it by where it sits", () => {
  const lossy = wide(455_600_000);
  const bars = stripOf([channel(1), lossy], "down", new Set([lossy]));
  assert.deepEqual(
    bars.map((bar) => bar.state),
    ["read", "losing"],
  );
  assert.equal(stripSaid(bars, "down"), "2 channels down, the channel at 455.6 MHz losing data");
});

it("a strip says in words how many channels it holds, which lose data and which gave no reading", () => {
  const modem = networkFrom().devices.find((device) => device.id === "modem")?.modem;
  assert.ok(modem, "the house has its modem");
  const lossy = modem.downstream.find((each) => each.channel === 16);
  assert.ok(lossy, "the house's modem has its channel 16");
  assert.equal(
    stripSaid(stripOf(modem.downstream, "down", new Set([lossy])), "down"),
    "8 channels down, channel 16 losing data",
  );
  // The modem tells six channels up and has two of them switched off.
  assert.equal(stripSaid(stripOf(modem.upstream, "up"), "up"), "4 channels up");
  assert.equal(stripSaid(stripOf([channel(1)], "up"), "up"), "1 channel up");
  assert.equal(
    stripSaid(stripOf([channel(1), channel(2, { powerDbmv: undefined })], "up"), "up"),
    "2 channels up, 1 with no reading",
  );
});

it("what the line carries now is what every device does, each way", () => {
  const { down, up } = flowing(networkFrom());
  assert.deepEqual([Number(down?.toFixed(1)), Number(up?.toFixed(1))], [47.2, 3]);
});

it("a house where eero counts no device carries nothing it can say", () => {
  // On most of its reads eero gives no device a speed either way, and net tells each null.
  const none = uncounted();
  assert.deepEqual(flowing(networkFrom(none)), { down: undefined, up: undefined });
  const one = changed(
    `device:${IDS.tern}`,
    (record) => ({ ...record, speed: { down_mbps: null, up_mbps: 2 } }),
    none,
  );
  assert.deepEqual(flowing(networkFrom(one)), { down: undefined, up: 2 });
});

it("the modem's page is at an address of four numbers alone, and nothing else a record says", () => {
  for (const [address, page] of [
    ["192.168.100.1", "http://192.168.100.1/"],
    [" 192.168.100.1 ", "http://192.168.100.1/"],
    // Whole addresses a record might hold are never followed: a link is made, not taken.
    ["http://192.168.100.1/status.html", undefined],
    ["https://modem.example/", undefined],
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

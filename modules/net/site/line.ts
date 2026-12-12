// The line in, opened: the modem's channels as a strip of bars each way,
// what the line carries now, and where a browser opens the modem's own
// page. A bar is a channel the modem is using: its height is the channel's
// own reading, how clear it is down and how strong up, the one net names
// as losing data stands whole, and one in use that gave no reading keeps
// its place, hollow and at the least height. A channel the modem has
// switched off is no bar, since it is not a reading missed. Nothing here
// touches the page, so each is proven in node.

import type { Channel, Network } from "./model.ts";

/** How a channel's bar is drawn: by its reading, whole where it loses data, hollow with none. */
interface Bar {
  /** What a strip calls it: by its number, or by where it sits for a wide one, which has none. */
  readonly named: string;
  readonly state: "read" | "losing" | "unread";
  /** How tall it stands, from the least a bar is drawn at to the whole strip. */
  readonly share: number;
  /** Whether it is one of the wide channels, drawn twice as wide as a narrow one. */
  readonly wide: boolean;
}

/** The wide channels DOCSIS 3.1 added, which sort after the narrow ones. */
const WIDE = /^ofdm/u;

/** The least a bar stands, the most one that is read does, and one losing data: of the strip. */
const LEAST = 0.28;
const MOST = 0.7;
const WHOLE = 0.95;

/** The readings a strip's bars are scaled between: clearness down in dB, strength up in dBmV. */
const SCALES = {
  down: { low: 25, high: 45 },
  up: { low: 25, high: 55 },
} as const;

const MEGA = 1e6;

/** A frequency in megahertz to a tenth, as net's own sentences say one (its model.rs). */
function megahertz(hertz: number): string {
  return (hertz / MEGA).toFixed(1);
}

/**
 * Channels in their places: the narrow ones by number, then the wide ones,
 * which have none, by where they sit, since the modem lists them in the
 * order it locked on and a drawn place keeps its position between readings.
 */
function ordered(list: readonly Channel[]): readonly Channel[] {
  const wide = (channel: Channel): number => Number(WIDE.test(channel.kind));
  const place = (channel: Channel): number =>
    channel.channel ?? channel.frequencyHz ?? Number.MAX_SAFE_INTEGER;
  return [...list].sort((x, y) => wide(x) - wide(y) || place(x) - place(y));
}

/** What a strip calls `channel`: its number, or where it sits for one with none. */
function namedOf(channel: Channel): string {
  if (channel.channel !== undefined) {
    return `channel ${channel.channel}`;
  }
  return channel.frequencyHz === undefined
    ? "a wide channel"
    : `the channel at ${megahertz(channel.frequencyHz)} MHz`;
}

/**
 * The bars of one way's `channels`, those the modem is using: each by its
 * reading, the ones among `losing` whole. One with no reading is never
 * losing, whatever net names, since a bar that says nothing can't say that
 * either.
 */
function stripOf(
  channels: readonly Channel[],
  way: "down" | "up",
  losing: ReadonlySet<Channel> = new Set(),
): readonly Bar[] {
  const { low, high } = SCALES[way];
  const used = ordered(channels.filter((channel) => channel.active));
  return used.map((channel) => {
    const bar = { named: namedOf(channel), wide: WIDE.test(channel.kind) };
    const reading = way === "down" ? channel.snrDb : channel.powerDbmv;
    if (reading === undefined) {
      return { ...bar, state: "unread", share: LEAST };
    }
    if (losing.has(channel)) {
      return { ...bar, state: "losing", share: WHOLE };
    }
    const within = Math.min(1, Math.max(0, (reading - low) / (high - low)));
    return { ...bar, state: "read", share: LEAST + within * (MOST - LEAST) };
  });
}

/** What a strip says to a reader who can't see it: how many channels, and which lose data. */
function stripSaid(bars: readonly Bar[], way: "down" | "up"): string {
  const count = `${bars.length} ${bars.length === 1 ? "channel" : "channels"} ${way}`;
  const losing = bars.filter((bar) => bar.state === "losing").map((bar) => bar.named);
  const unread = bars.filter((bar) => bar.state === "unread").length;
  return [
    count,
    losing.length === 0 ? "" : `${losing.join(", ")} losing data`,
    unread === 0 ? "" : `${unread} with no reading`,
  ]
    .filter(Boolean)
    .join(", ");
}

/** What the house carries each way now, as eero counts it, or none where it counts none. */
function flowing(network: Network): {
  readonly down: number | undefined;
  readonly up: number | undefined;
} {
  const sum = (each: readonly (number | undefined)[]): number | undefined => {
    const counted = each.filter((one) => one !== undefined);
    return counted.length === 0 ? undefined : counted.reduce((total, one) => total + one, 0);
  };
  return {
    down: sum(network.devices.map((device) => device.speed?.downMbps)),
    up: sum(network.devices.map((device) => device.speed?.upMbps)),
  };
}

/** Four numbers a dot apart, each a byte: an address typed alone, with no mask after it. */
const DOTTED = /^(?<a>\d{1,3})\.(?<b>\d{1,3})\.(?<c>\d{1,3})\.(?<d>\d{1,3})$/u;
const BYTE_MOST = 255;

/**
 * Where a browser opens the modem's own page: at `address`, the one net
 * read the modem's pages at, which it tells as the modem's own in the
 * house, or nowhere when that is not four numbers alone. The link is made
 * here from those numbers and never taken whole from a record, so nothing
 * a modem's pages say, as its place on its provider's network, can send a
 * reader anywhere else.
 */
function pageOf(address: string | undefined): string | undefined {
  const parts = DOTTED.exec(address?.trim() ?? "")?.groups;
  if (parts === undefined) {
    return undefined;
  }
  const bytes = Object.values(parts).map(Number);
  return bytes.every((byte) => byte <= BYTE_MOST) ? `http://${bytes.join(".")}/` : undefined;
}

export type { Bar };
export { flowing, megahertz, pageOf, stripOf, stripSaid };

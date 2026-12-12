// The line in, opened: the modem's channels as a strip of bars each way,
// what the line carries now, and whether the modem keeps a page a browser
// opens. A bar's height is the channel's own reading, how clear it is down
// and how strong up, and the one net names as losing data stands whole; a
// channel the modem gave no reading for keeps its place, hollow and at the
// least height. Nothing here touches the page, so each is proven in node.

import type { Channel, Network } from "./model.ts";

/** How a channel's bar is drawn: by its reading, whole where it loses data, hollow with none. */
interface Bar {
  readonly channel: number;
  readonly state: "read" | "losing" | "unread";
  /** How tall it stands, from the least a bar is drawn at to the whole strip. */
  readonly share: number;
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

/**
 * Channels in number order, single-carrier first, since the modem lists
 * them in the order it locked on, and a drawn place keeps its position
 * between readings.
 */
function ordered(list: readonly Channel[]): readonly Channel[] {
  const wide = (channel: Channel): number => Number(WIDE.test(channel.kind));
  return [...list].sort((x, y) => wide(x) - wide(y) || x.channel - y.channel);
}

/**
 * The bars of one way's `channels`: each by its reading, the ones among
 * `losing` whole. One with no reading is never losing, whatever net names,
 * since a bar that says nothing can't say that either.
 */
function stripOf(
  channels: readonly Channel[],
  way: "down" | "up",
  losing: ReadonlySet<number> = new Set(),
): readonly Bar[] {
  const { low, high } = SCALES[way];
  return ordered(channels).map((channel) => {
    const reading = way === "down" ? channel.snrDb : channel.powerDbmv;
    if (reading === undefined) {
      return { channel: channel.channel, state: "unread", share: LEAST };
    }
    if (losing.has(channel.channel)) {
      return { channel: channel.channel, state: "losing", share: WHOLE };
    }
    const within = Math.min(1, Math.max(0, (reading - low) / (high - low)));
    return { channel: channel.channel, state: "read", share: LEAST + within * (MOST - LEAST) };
  });
}

/** What a strip says to a reader who can't see it: how many channels, and which lose data. */
function stripSaid(bars: readonly Bar[], way: "down" | "up"): string {
  const count = `${bars.length} ${bars.length === 1 ? "channel" : "channels"} ${way}`;
  const losing = bars.filter((bar) => bar.state === "losing").map((bar) => bar.channel);
  const unread = bars.filter((bar) => bar.state === "unread").length;
  return [
    count,
    losing.length === 0 ? "" : `channel ${losing.join(", ")} losing data`,
    unread === 0 ? "" : `${unread} with no reading`,
  ]
    .filter(Boolean)
    .join(", ");
}

/** What the house carries each way now, as eero counts each device, or none where it counts none. */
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
 * Where a browser opens the modem's own page, from the address the modem
 * gives, or nowhere when that is no address a browser opens: an address
 * with its mask, as a modem says its place on the provider's network, an
 * address of another kind, or words. A whole http address stands as it is.
 */
function pageOf(address: string | undefined): string | undefined {
  const said = address?.trim() ?? "";
  const parts = DOTTED.exec(said)?.groups;
  if (parts !== undefined) {
    const bytes = Object.values(parts).map(Number);
    return bytes.every((byte) => byte <= BYTE_MOST) ? `http://${bytes.join(".")}/` : undefined;
  }
  try {
    const { protocol, href } = new URL(said);
    return protocol === "http:" || protocol === "https:" ? href : undefined;
  } catch {
    return undefined;
  }
}

export type { Bar };
export { flowing, pageOf, stripOf, stripSaid };

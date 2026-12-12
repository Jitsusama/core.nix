// A device's way out to the internet as a line of stops: the device, its
// Wi-Fi point, each storey after it, the modem and the provider, with how
// each stop reaches the next and how fast where net measured it. A hop net
// gave no rate says none, and a device net gave no way out has no trace.
// Nothing here touches the page, so each case is proven in node.

import type { Device, Network } from "./model.ts";
import { endAt, type House, linkBetween, type Medium, mediumOf } from "./storeys.ts";
import { linkSpeed, rate } from "./words.ts";

/** What a stop is drawn as: the device, a storey by its place, a switch, the modem, the world. */
type Mark = "device" | "roof" | "floor" | "ground" | "switch" | "modem" | "world";

/** How a stop reaches the next. */
interface Hop {
  readonly medium: Medium;
  /** The few words above the link: Wi-Fi with its band, wire, cable. */
  readonly by: string;
  /** How fast, below the link, and nothing where no rate was measured. */
  readonly rate: string;
}

/** One stop of a trace, and its hop on to the next; the last has none. */
interface Stop {
  readonly mark: Mark;
  readonly name: string;
  readonly hop: Hop | undefined;
}

/** What `device` is drawn as where it is a stop on another's way. */
function markOf(device: Device | undefined, house: House): Mark {
  if (device === undefined) {
    return "floor";
  }
  if (device === house.modem) {
    return "modem";
  }
  const row = house.rowOf(device.id);
  const storey = row === undefined ? undefined : house.storeys[row];
  if (storey?.point !== device) {
    return "switch";
  }
  if (row === 0) {
    return "roof";
  }
  return storey.ground === "top" ? "ground" : "floor";
}

/** The hop from `from` to `to`: its link's medium, the band a device joined on, and its rate. */
function hopOf(network: Network, from: string, to: string): Hop {
  const link = linkBetween(network, from, to);
  const medium = mediumOf(link);
  const band = link === undefined ? undefined : endAt(link, from).radio;
  const wifi = band === undefined ? "Wi-Fi" : `Wi-Fi, ${band}`;
  const wired = link?.medium === "coax" ? "cable" : "wire";
  return {
    medium,
    by: medium === "wifi" ? wifi : wired,
    rate: link?.speedMbps === undefined ? "" : linkSpeed(link.speedMbps),
  };
}

/** The modem's hop out to its provider: the cable, at the speed the line was last measured at. */
function lineOut(network: Network, modem: Device): Hop {
  const measured = network.internet?.downMbps;
  return {
    medium: "wire",
    by: modem.modem === undefined ? "" : "cable",
    rate: measured === undefined ? "" : rate(measured),
  };
}

/**
 * The stops of `device`'s way out, or none where net gave it no way. A
 * point's own band isn't said on its hop, since an eero names its radios
 * for their channels, which reads as a place rather than a band.
 */
function traceOf(device: Device, network: Network, house: House): readonly Stop[] | undefined {
  const through = device.path?.through ?? [];
  if (through.length === 0) {
    return undefined;
  }
  const ids = [device.id, ...through];
  const stops = ids.map((id, at): Stop => {
    const here = house.byId.get(id);
    const next = ids[at + 1];
    const hop = next === undefined ? undefined : hopOf(network, id, next);
    const plain = at === 0 || hop?.medium !== "wifi" ? hop : { ...hop, by: "Wi-Fi" };
    return {
      mark: at === 0 ? "device" : markOf(here, house),
      name: here?.name ?? id,
      hop: plain,
    };
  });
  const last = house.byId.get(ids.at(-1) ?? "");
  const end = stops.at(-1);
  if (last === undefined || last !== house.modem || end === undefined) {
    return stops;
  }
  return [
    ...stops.slice(0, -1),
    { ...end, hop: lineOut(network, last) },
    { mark: "world", name: network.internet?.provider ?? "The internet", hop: undefined },
  ];
}

export type { Mark, Stop };
export { traceOf };

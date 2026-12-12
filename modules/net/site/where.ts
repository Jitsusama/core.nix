// How an address names a device, both ways: by the name the page shows,
// since the address bar is on Joel's screen too, and by net's id only
// where two devices share a name; what landing on one opens, and what the
// address says once something is opened or shut. Nothing here touches the
// page, so each case is proven in node.

import type { Device, Network } from "./model.ts";
import { AT_REST, deviceOf, idOf, LINE_IN, MORE_AT_REST, RESTING_LISTED } from "./outline.ts";
import type { House } from "./storeys.ts";
import { slug } from "./words.ts";

/** The forms a link once named a device by, all still landing. */
const ASKED = /^(?<form>device|host)=/u;

/** The devices a slug of a name picks out. */
const named = (network: Network, name: string): readonly string[] =>
  network.devices.filter((device) => slug(device.name) === name).map((device) => device.id);

/** What an address names `device` by. */
function fragment(network: Network, device: Device): string {
  const name = slug(device.name);
  return name !== "" && named(network, name).length === 1 ? name : device.id;
}

/** `device`'s own address on this page, as the sites' homes write one. */
function addressOf(network: Network, device: Device): string {
  return `#device=${encodeURIComponent(fragment(network, device))}`;
}

/**
 * The device an address's fragment names. The sites' shared form is
 * #device=<name>; a bare name or id, and #host=<name> from mycelium, still
 * land, since an address that was once a home never breaks. One that
 * doesn't decode, typed or cut short, names nothing, so the page opens as
 * it would with none rather than stopping.
 */
function linkedTo(network: Network, hash: string): string | null {
  let decoded: string;
  try {
    decoded = decodeURIComponent(hash.slice(1));
  } catch {
    return null;
  }
  const asked = decoded.replace(ASKED, "");
  if (asked === "") {
    return null;
  }
  if (network.devices.some((device) => device.id === asked)) {
    return asked;
  }
  const ids = named(network, slug(asked));
  return ids.length === 1 ? (ids[0] ?? null) : null;
}

/** What the outline holds open: the rows opened in place, and the folds opened. */
interface Opened {
  /** The rows opened, the outermost first, each holding the next. */
  readonly path: readonly string[];
  readonly unfolds: readonly string[];
}

/**
 * What opening the device `id` opens: its storey and the device inside it,
 * or, for one at rest, the fold of those at rest, and of the rest of them
 * where it is listed past the first few, and the device at their level.
 * Nothing for a device the house holds nowhere, as a Wi-Fi point or the
 * modem, whose row is opened by itself.
 */
function opening(id: string, house: House): Opened | undefined {
  const row = house.rowOf(id);
  const storey = row === undefined ? undefined : house.storeys[row];
  if (storey !== undefined) {
    return storey.point.id === id
      ? { path: [idOf("storey", id)], unfolds: [] }
      : { path: [idOf("storey", storey.point.id), idOf("device", id)], unfolds: [] };
  }
  if (id === house.modem?.id) {
    return { path: [LINE_IN], unfolds: [] };
  }
  const at = house.resting.findIndex((device) => device.id === id);
  if (at === -1) {
    return undefined;
  }
  return {
    path: [idOf("device", id)],
    unfolds: at < RESTING_LISTED ? [AT_REST] : [AT_REST, MORE_AT_REST],
  };
}

/**
 * The address of what's open along `path`: the device open deepest, since a
 * device is what an address can name; bare when none is.
 */
function addressed(path: readonly string[], network: Network): string {
  const id = deviceOf(path.at(-1));
  const device = id === undefined ? undefined : network.devices.find((each) => each.id === id);
  return device === undefined ? "" : addressOf(network, device);
}

export type { Opened };
export { addressed, addressOf, fragment, linkedTo, opening };

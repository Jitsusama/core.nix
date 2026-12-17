// How an address names a device, both ways: by the name the page shows,
// since the address bar is on Joel's screen too, and by net's id only
// where two devices share a name; what landing on one opens, what is said
// of one that isn't there, where an open device is followed to, and what
// the address says once something is opened or shut. Nothing here touches
// the page, so each case is proven in node.

import type { Device, Network } from "./model.ts";
import { deviceOf, idOf, LINE_IN } from "./outline.ts";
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
 * What an address's fragment says, decoded. One that doesn't decode, typed
 * or cut short, says nothing, so the page opens as it would with none
 * rather than stopping.
 */
function saidBy(hash: string): string {
  try {
    return decodeURIComponent(hash.slice(1));
  } catch {
    return "";
  }
}

/**
 * The name an address asks for a device by, where it asks in a form that
 * names one, #device= or #host=. A bare fragment asks for none: it may be
 * a place on the page, as the skip link's is, and is only tried.
 */
function askedOf(hash: string): string | undefined {
  const said = saidBy(hash);
  return ASKED.test(said) ? said.replace(ASKED, "") || undefined : undefined;
}

/**
 * The device an address's fragment names. The sites' shared form is
 * #device=<name>; a bare name or id, and #host=<name> from mycelium, still
 * land, since an address that was once a home never breaks. What a page
 * writes for a device now (`fragment`) is read first, as the house's page
 * reads its own: net gives some ids no colon (`modem`, `switch`), so one
 * device's id may be the name another is addressed by, and the name wins,
 * the first keeping its own name's address.
 */
function linkedTo(network: Network, hash: string): string | null {
  const asked = saidBy(hash).replace(ASKED, "");
  if (asked === "") {
    return null;
  }
  const written = network.devices.filter((device) => fragment(network, device) === asked);
  const one = written.find((device) => device.id !== asked) ?? written[0];
  if (one !== undefined) {
    return one.id;
  }
  if (network.devices.some((device) => device.id === asked)) {
    return asked;
  }
  const ids = named(network, slug(asked));
  return ids.length === 1 ? (ids[0] ?? null) : null;
}

/**
 * What the page says, while it is so, of an address asking for `name` where it lands on no
 * device: that none has the name, or that more than one does, as when a device names itself
 * after another, so its name opens neither. The name itself is never said back: it is a
 * link's own words, which the address bar shows, and the foot's voice is the page's.
 */
function notThere(name: string, network: Network): string {
  const some = named(network, slug(name)).length > 1 ? "More than one" : "No";
  return `${some} device here now has the name this address gives.`;
}

/**
 * The rows opening the device `id` opens, the outermost first: its storey
 * and the device inside it, its storey alone for a Wi-Fi point, the line
 * in for the modem. Nothing for a device the house holds nowhere.
 */
function opening(id: string, house: House): readonly string[] | undefined {
  const row = house.rowOf(id);
  const storey = row === undefined ? undefined : house.storeys[row];
  if (storey !== undefined) {
    return storey.point.id === id
      ? [idOf("storey", id)]
      : [idOf("storey", storey.point.id), idOf("device", id)];
  }
  return id === house.modem?.id ? [LINE_IN] : undefined;
}

/** What landing on an address does: the rows it opens, and what the foot says of it. */
interface Landing {
  readonly opens: readonly string[] | undefined;
  readonly says: string;
}

/**
 * What landing on `hash` does as the house stands, or nothing while that
 * can't be known yet. Until the mesh has told a storey, net tells the
 * modem and the switch alone, as in the round before eero's daemon has
 * written its record: no device of the house is known to be there or not,
 * so only what is there to open, the modem's line in, is landed on, and
 * any other address waits, to be tried once the house is told.
 */
function landingOn(hash: string, network: Network, house: House): Landing | undefined {
  const id = linkedTo(network, hash);
  const opens = id === null ? undefined : opening(id, house);
  if (opens === undefined && house.storeys.length === 0) {
    return undefined;
  }
  const asked = askedOf(hash);
  return { opens, says: id === null && asked !== undefined ? notThere(asked, network) : "" };
}

/**
 * The way down `path` as the house stands now: where a device is open and
 * is heard on another storey than the one it was opened on, as one carried
 * about the house is, the way to it there, so what the reader opened
 * stays open. `path` itself where nothing moved, or the device is gone,
 * which is the walk's to shut.
 */
function following(path: readonly string[], house: House): readonly string[] {
  const id = deviceOf(path.at(-1));
  const now = id === undefined ? undefined : opening(id, house);
  return now === undefined || now.join() === path.join() ? path : now;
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

export type { Landing };
export {
  addressed,
  addressOf,
  askedOf,
  following,
  fragment,
  landingOn,
  linkedTo,
  notThere,
  opening,
};

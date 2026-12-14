// The house the outline draws, read from the network: a storey for each
// Wi-Fi point, top floor first, with the devices that hang from it, and
// the joins between storeys, how one point reaches the next. Every device
// net tells is heard now; a game console off the network is net's `away`,
// which hangs from no storey and is drawn under them (draw.ts). Nothing
// here touches the page, so each case is proven in node.

import type { Device, End, Link, Network } from "./model.ts";
import { rank, underGround } from "./words.ts";

/** How a link carries: through the air, or along a wire or the provider's cable. */
type Medium = "wifi" | "wire";

/** One storey: its Wi-Fi point and the devices on it, by name. */
interface Storey {
  readonly point: Device;
  readonly devices: readonly Device[];
  /** Where the ground is drawn: at its top where it is under it, at its foot under the house. */
  readonly ground: "top" | "foot" | undefined;
}

/** The network as a house, with the ways to look things up. */
interface House {
  readonly byId: ReadonlyMap<string, Device>;
  /** The storeys, top floor first; the first wears the roof. */
  readonly storeys: readonly Storey[];
  readonly gateway: Device | undefined;
  readonly modem: Device | undefined;
  /** Which storey the device or point `id` is on, by its place among the storeys. */
  readonly rowOf: (id: string) => number | undefined;
}

const has = (device: Device, role: string): boolean => device.roles.includes(role);

/**
 * net's id for the modem (modules/net/src/sources/modem.rs). Each way out ends on it, and the
 * router's cable names it, whether or not its pages answered, so it is known by this where net
 * tells no modem.
 */
const MODEM = "modem";

/** What the modem is called where net tells none, as net names it once its pages answer. */
const MODEM_NAMED = "Modem";

/** The link between `a` and `b`, in either order. */
function linkBetween(network: Network, a: string, b: string | undefined): Link | undefined {
  return b === undefined
    ? undefined
    : network.links.find(
        (link) =>
          (link.a.device === a && link.b.device === b) ||
          (link.a.device === b && link.b.device === a),
      );
}

/** The end of `link` at `id`, so either order reads the same. */
function endAt(link: Link, id: string): End {
  return link.a.device === id ? link.a : link.b;
}

/** How `link` carries: Wi-Fi through the air, anything else along a wire. */
function mediumOf(link: Link | undefined): Medium {
  return link?.medium === "wifi" ? "wifi" : "wire";
}

/**
 * What `device` reaches the internet through first: the first hop of its
 * way out, or, for a device net gave no way out, the far end of its own
 * link. A Wi-Fi point with no way out names none, since each of its links
 * but one leads to a device on it.
 */
function via(network: Network, device: Device): string | undefined {
  const first = device.path?.through[0];
  if (first !== undefined || has(device, "access-point")) {
    return first;
  }
  const own = network.links.find(
    (link) => link.a.device === device.id || link.b.device === device.id,
  );
  if (own === undefined) {
    return undefined;
  }
  return own.a.device === device.id ? own.b.device : own.a.device;
}

/**
 * What `device` carries now, both ways together, or none where eero counts none: no speed told,
 * or one told with neither way, as on most of eero's reads. One way alone is that way's.
 */
function carried(device: Device): number | undefined {
  const { downMbps, upMbps } = device.speed ?? {};
  return downMbps === undefined && upMbps === undefined
    ? undefined
    : (downMbps ?? 0) + (upMbps ?? 0);
}

/** What `devices` carry now together, or none where none of them is counted. */
function carriedBy(devices: readonly Device[]): number | undefined {
  const each = devices.map(carried).filter((one) => one !== undefined);
  return each.length === 0 ? undefined : each.reduce((sum, one) => sum + one, 0);
}

/** How far up a device's way its Wi-Fi point is looked for, past any loop. */
const FARTHEST_HOPS = 8;

/** Where the ground is drawn on each of `points`: at the first under it, else under the last. */
function groundsOf(points: readonly Device[]): readonly Storey["ground"][] {
  const under = points.findIndex((point) => underGround(point.name));
  return points.map((_point, at) => {
    if (under === -1) {
      return at === points.length - 1 ? "foot" : undefined;
    }
    return at === under ? "top" : undefined;
  });
}

/** How `network` stands as a house: its storeys, its gateway and its modem. */
function houseOf(network: Network): House {
  const byId = new Map(network.devices.map((device) => [device.id, device]));
  const points = network.devices
    .filter((device) => has(device, "access-point"))
    .sort((one, other) => rank(one.name) - rank(other.name) || one.name.localeCompare(other.name));
  const gateway =
    network.devices.find((device) => has(device, "router")) ??
    points.find((point) => via(network, point) === MODEM) ??
    points[0];
  const modem = network.devices.find((device) => has(device, "modem"));
  // Up a device's way to the internet to the first point it reaches; past
  // the modem, or lost, it counts as the gateway's: a switch read by its own
  // page, or a client eero names no node for, hangs from nothing net can
  // name, but it answers, so it stands with the router.
  const home = (device: Device): string | undefined => {
    let at: Device | undefined = device;
    for (let hop = 0; at !== undefined && hop < FARTHEST_HOPS; hop += 1) {
      if (has(at, "access-point")) {
        return at.id;
      }
      if (has(at, "modem")) {
        return gateway?.id;
      }
      const next = via(network, at);
      at = next === undefined ? undefined : byId.get(next);
    }
    return gateway?.id;
  };
  const heard = network.devices.filter(
    (device) => !has(device, "access-point") && device !== modem,
  );
  const grounds = groundsOf(points);
  const storeys = points.map((point, at) => ({
    point,
    devices: heard
      .filter((device) => home(device) === point.id)
      .sort((one, other) => one.name.localeCompare(other.name, "en", { sensitivity: "base" })),
    ground: grounds[at],
  }));
  const rows = new Map<string, number>();
  storeys.forEach((storey, at) => {
    for (const each of [storey.point, ...storey.devices]) {
      rows.set(each.id, at);
    }
  });
  return { byId, storeys, gateway, modem, rowOf: (id) => rows.get(id) };
}

/** One point's way to the next point or the modem: the rows it runs between, and how. */
interface Span {
  /** The upper and the lower of its two rows; the row after the last storey is the line in. */
  readonly top: number;
  readonly foot: number;
  readonly medium: Medium;
}

/** The row `id` stands on: its storey's, or the line in's for the modem, read or not. */
function rowAt(house: House, id: string): number | undefined {
  return id === MODEM || id === house.modem?.id ? house.storeys.length : house.rowOf(id);
}

/**
 * The spans a way out runs along: from `from` through each of `through`,
 * one for each step that changes rows, Wi-Fi where the step's link is.
 * A device on the same row as the last, as a switch beside its point, adds
 * none.
 */
function spansAlong(
  network: Network,
  house: House,
  from: string,
  through: readonly string[],
): readonly Span[] {
  const spans: Span[] = [];
  let at = from;
  for (const next of through) {
    const [here, there] = [rowAt(house, at), rowAt(house, next)];
    if (here !== undefined && there !== undefined && here !== there) {
      spans.push({
        top: Math.min(here, there),
        foot: Math.max(here, there),
        medium: mediumOf(linkBetween(network, at, next)),
      });
    }
    at = next;
  }
  return spans;
}

/** How each storey's point reaches the next point or the modem, by the storey's place. */
function uplinks(network: Network, house: House): readonly (Span | undefined)[] {
  return house.storeys.map(({ point }) => {
    const through = point.path?.through ?? [];
    const next = through.findIndex(
      (id) => id === MODEM || house.byId.get(id)?.roles.includes("access-point") === true,
    );
    const steps = through.slice(0, next + 1);
    const spans = spansAlong(network, house, point.id, steps);
    return spans.length === 0
      ? undefined
      : {
          top: Math.min(...spans.map((span) => span.top)),
          foot: Math.max(...spans.map((span) => span.foot)),
          medium: spans.some((span) => span.medium === "wifi") ? "wifi" : "wire",
        };
  });
}

/**
 * The join drawn under each storey, down to the next row: how one Wi-Fi
 * point reaches the next, whole for a wire and dashed for Wi-Fi, or none
 * where no point's way out passes. Where several pass, it is the two
 * storeys' own join when they reach each other, else the upper storey's
 * way, else the lower's, else the first to pass, so each storey's own way
 * is the one drawn beside it.
 */
function joinsOf(network: Network, house: House): readonly (Medium | undefined)[] {
  const ups = uplinks(network, house);
  return house.storeys.map((_storey, gap) => {
    const passing = ups.filter((span) => span !== undefined && span.top <= gap && gap < span.foot);
    const own = [ups[gap], ups[gap + 1]].filter((span) => passing.includes(span));
    const direct = own.find((span) => span?.top === gap && span.foot === gap + 1);
    return (direct ?? own[0] ?? passing[0])?.medium;
  });
}

/** The joins `device`'s way out runs along, by the storey each is drawn under. */
function litBy(network: Network, house: House, device: Device): ReadonlySet<number> {
  const lit = new Set<number>();
  for (const span of spansAlong(network, house, device.id, device.path?.through ?? [])) {
    for (let gap = span.top; gap < span.foot; gap += 1) {
      lit.add(gap);
    }
  }
  return lit;
}

export type { House, Medium, Storey };
export {
  carried,
  carriedBy,
  endAt,
  houseOf,
  joinsOf,
  linkBetween,
  litBy,
  MODEM,
  MODEM_NAMED,
  mediumOf,
  via,
};

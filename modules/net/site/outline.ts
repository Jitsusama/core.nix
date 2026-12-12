// What each row of the outline says before it's opened: a storey's count,
// what is worth a look there and what it carries; a device's band, what is
// asked of it and its one figure; the line in; those at rest; and the
// devices a find matches. A row's words are few and its figure is one, so
// the eye reads a column of each. How a row is named is here too, so the
// walk, what is open and the address find it again in the next drawing.
// Nothing here touches the page, so each case is proven in node.

import { flowing } from "./line.ts";
import type { Device, Network } from "./model.ts";
import { carried, carriedBy, endAt, type House, linkBetween, type Storey, via } from "./storeys.ts";
import { aged, ago, lasted, plural, rate } from "./words.ts";
import { about, onDevice, onLine, onStorey, saidOf } from "./worth.ts";

/** The name of a row: what kind of thing it is, then what tells it from the others of its kind. */
const idOf = (...parts: readonly string[]): string => JSON.stringify(parts);

/** What a row's name was made of, and nothing for words that name no row. */
function partsOf(id: string): readonly string[] {
  let read: unknown;
  try {
    read = JSON.parse(id);
  } catch {
    return [];
  }
  return Array.isArray(read) && read.every((part) => typeof part === "string") ? read : [];
}

/** The device the row named `id` is, by net's id for it, and none for a row of another kind. */
function deviceOf(id: string | undefined): string | undefined {
  const [kind, device] = partsOf(id ?? "");
  return kind === "device" ? device : undefined;
}

/** The line in's row, the fold of those at rest, and the fold of the rest of them. */
const LINE_IN = idOf("line");
const AT_REST = idOf("fold", "rest");
const MORE_AT_REST = idOf("fold", "more");

/** How many of those at rest are listed before the rest is folded. */
const RESTING_LISTED = 9;
/** From this much carried, both ways together, a device's window is lit whole. */
const BUSY_MBPS = 5;
/** The signals a mark's arcs step at: stronger than the first is three, then two, then one. */
const STRONG_DBM = -60;
const FAINT_DBM = -70;

/** What a row says after its name, and its one figure. */
interface Said {
  /** Its plain words. */
  readonly says: string;
  /** What is worth a look, in gold after them, and net's own sentence for it. */
  readonly asks: string;
  readonly whole: string;
  /** Its one figure, at the page's far edge. */
  readonly figure: string;
}

/** What is carried, as a row's figure says it: a rate, idle for none, nothing where uncounted. */
function carriedSaid(mbps: number | undefined, after = ""): string {
  if (mbps === undefined) {
    return "";
  }
  const said = rate(mbps);
  return said === "0 b/s" ? "idle" : `${said}${after}`;
}

/** net's own sentences for `concerns`, one after another, for where the pointer rests. */
function wholeOf(concerns: readonly { readonly says: string }[]): string {
  return concerns.map((concern) => concern.says).join(" ");
}

/** A storey's row: how many devices, that it is the router, what is worth a look, what it carries. */
function storeySaid(storey: Storey, network: Network, house: House): Said {
  const { point, devices } = storey;
  const concerns = onStorey(network, house, point.id);
  const lost = point.path === undefined ? "no way out known" : "";
  const router = point === house.gateway ? "the router" : "";
  return {
    says: [plural(devices.length, "device"), router, lost].filter(Boolean).join(" \u00b7 "),
    asks: saidOf(concerns, house),
    whole: wholeOf(concerns),
    figure: carriedSaid(carriedBy(devices), " now"),
  };
}

/** How `device` hangs from what carries it: its band on Wi-Fi, by wire, or what it is. */
function hangsBy(device: Device, network: Network): string {
  const up = via(network, device);
  const link = linkBetween(network, device.id, up);
  if (link === undefined) {
    return device.roles.includes("switch") ? "switch" : "";
  }
  if (link.medium !== "wifi") {
    return "by wire";
  }
  return endAt(link, device.id).radio ?? "Wi-Fi";
}

/** A device's row on its storey: its band, what is asked of it, and what it carries. */
function deviceSaid(device: Device, network: Network): Said {
  const concerns = about(network, device.id);
  return {
    says: hangsBy(device, network),
    asks: concerns.map((concern) => onDevice(concern, network, device)).join(", "),
    whole: wholeOf(concerns),
    figure: carriedSaid(carried(device)),
  };
}

/** The line in's row: the provider, what is worth a look on the line, and what it carries. */
function lineSaid(network: Network, house: House): Said {
  const concerns = onLine(network, house);
  const { down, up } = flowing(network);
  const both = down === undefined && up === undefined ? undefined : (down ?? 0) + (up ?? 0);
  return {
    says: network.internet?.provider ?? "the modem",
    asks: saidOf(concerns, house),
    whole: wholeOf(concerns),
    figure: carriedSaid(both, " now"),
  };
}

/** The fold of those at rest: how many, and when the last of them was heard. */
function restSaid(house: House, now: number): string {
  const last = house.resting.map((device) => device.heardAt).find((at) => at !== undefined);
  const heard = last === undefined ? "" : `, the last heard ${ago(last, now)}`;
  return `${plural(house.resting.length, "device")}${heard}`;
}

/** The storey `device` was last heard on, by its point's name, where eero said and it stands. */
function lastOn(device: Device, house: House): string | undefined {
  const row = device.lastOn === undefined ? undefined : house.rowOf(device.lastOn);
  return row === undefined ? undefined : house.storeys[row]?.point.name;
}

/** A device at rest: the storey it was last on, and how long since it was heard. */
function restingSaid(device: Device, house: House, now: number): Said {
  const on = lastOn(device, house);
  const at = device.heardAt;
  return {
    says: on === undefined ? "" : `last on ${on}`,
    asks: "",
    whole: "",
    figure: at === undefined ? "" : aged(at, now),
  };
}

/** What the fold of the rest of those at rest says: how many more, and the longest away. */
function moreSaid(house: House, now: number): string {
  const rest = house.resting.slice(RESTING_LISTED);
  const oldest = rest.map((device) => device.heardAt).findLast((at) => at !== undefined);
  const away = oldest === undefined ? "" : `, the longest away ${lasted(now - oldest)}`;
  return `and ${rest.length} more${away}`;
}

/** How a device is drawn in a storey's window: lit, lit whole where busy, hollow where faint. */
type Lit = "lit" | "busy" | "faint";

/** How `device`'s window is lit: hollow where net names it faintly heard, whole where it's busy. */
function litOf(device: Device, network: Network): Lit {
  if (about(network, device.id).some((concern) => concern.kind === "weak")) {
    return "faint";
  }
  return (carried(device) ?? 0) >= BUSY_MBPS ? "busy" : "lit";
}

/** How a device's own mark is drawn: how many of its three arcs, or a plug, or asleep. */
type Signal = 0 | 1 | 2 | 3 | "wired" | "resting";

/** How many arcs a signal of `dbm` lights, and the word for it. */
function strengthOf(dbm: number): { readonly arcs: 1 | 2 | 3; readonly word: string } {
  if (dbm > STRONG_DBM) {
    return { arcs: 3, word: "strong" };
  }
  return dbm > FAINT_DBM ? { arcs: 2, word: "fair" } : { arcs: 1, word: "faint" };
}

/** `device`'s own mark: its signal's arcs on Wi-Fi, a plug on a wire, asleep at rest. */
function signalOf(device: Device, network: Network, house: House): Signal {
  if (house.resting.includes(device)) {
    return "resting";
  }
  const link = linkBetween(network, device.id, via(network, device));
  if (link?.medium !== "wifi") {
    return "wired";
  }
  return link.signalDbm === undefined ? 0 : strengthOf(link.signalDbm).arcs;
}

/** A device a find matched, and what it matched by when that isn't its name. */
interface Found {
  readonly device: Device;
  readonly by: string | undefined;
}

/** Every device a find looks through: those on a storey, then those at rest. */
function findable(house: House): readonly Device[] {
  return [...house.storeys.flatMap((storey) => storey.devices), ...house.resting];
}

/** The devices `query` finds, by name, address or maker, wherever they are. */
function foundIn(house: House, query: string): readonly Found[] {
  const words = query.trim().toLowerCase();
  if (words === "") {
    return [];
  }
  const holds = (value: string | undefined): boolean =>
    value?.toLowerCase().includes(words) === true;
  return findable(house).flatMap((device): Found[] => {
    if (holds(device.name)) {
      return [{ device, by: undefined }];
    }
    const by = [...device.addresses, device.vendor, device.model].find(holds);
    return by === undefined ? [] : [{ device, by }];
  });
}

/** How many of the house's devices a find shows. */
function foundSaid(found: number, house: House): string {
  return `${found} of ${plural(findable(house).length, "device")}`;
}

/** Where a found device is: its storey by name, or at rest. */
function whereOf(device: Device, house: House): string {
  const row = house.rowOf(device.id);
  return row === undefined ? "at rest" : (house.storeys[row]?.point.name ?? "");
}

export type { Found, Lit, Said, Signal };
export {
  AT_REST,
  deviceOf,
  deviceSaid,
  foundIn,
  foundSaid,
  idOf,
  LINE_IN,
  lastOn,
  lineSaid,
  litOf,
  MORE_AT_REST,
  moreSaid,
  partsOf,
  RESTING_LISTED,
  restingSaid,
  restSaid,
  signalOf,
  storeySaid,
  strengthOf,
  whereOf,
};

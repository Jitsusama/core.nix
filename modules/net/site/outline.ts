// What each row of the outline says before it's opened: a storey's count,
// what is worth a look there and what it carries; a device's band, what is
// asked of it and its one figure, or for a thermostat or a TV net asks
// itself, what it's doing by one mark; the line in; and the devices a find
// matches. A row's words are few and its figure is one, so the eye reads a
// column of each. How a row is named is here too, so the walk, what is
// open and the address find it again in the next drawing. Nothing here
// touches the page, so each case is proven in node.

import { flowing } from "./line.ts";
import type { Device, Network, Television, Thermostat } from "./model.ts";
import { quiet } from "./standing.ts";
import { carried, carriedBy, endAt, type House, linkBetween, type Storey, via } from "./storeys.ts";
import { degrees, plural, rate } from "./words.ts";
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

/** The line in's row. */
const LINE_IN = idOf("line");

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

/**
 * What a thermostat or a TV is doing, drawn as one mark in place of its
 * band, and the word the mark says: a flame or a snowflake, lit while it
 * heats or cools, unlit at rest by the way it's set; a screen, on or in
 * standby. The words are the launcher's own.
 */
interface Doing {
  readonly mark: "heat" | "heat-off" | "cool" | "cool-off" | "screen-on" | "screen-off";
  readonly word: string;
}

/** A device net asks itself that didn't answer, and when it last did, where it ever has. */
interface Quiet {
  readonly since: number | undefined;
}

/** A device's row, which may say what it's doing, or that it stopped answering, in its words' place. */
interface DeviceSaid extends Said {
  readonly doing: Doing | undefined;
  readonly quiet: Quiet | undefined;
}

/** The line in's row, which also says, aside, that the modem isn't answering. */
interface LineSaid extends Said {
  readonly aside: string;
}

/**
 * What follows a figure eero counted: that it is now, while eero answers and the page is
 * `live`. Once eero has stopped, net itself has, or the sites' server is gone, what was last
 * counted is drawn still, and isn't said as now.
 */
function nowOf(network: Network, live: boolean): string {
  return live && quiet(network, "eero") === undefined ? " now" : "";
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

/**
 * A storey's row: how many devices, that it's the router, what's worth a look, and what it
 * carries, said as now while the page is `live`, which each caller says: none says now by
 * leaving it out.
 */
function storeySaid(storey: Storey, network: Network, house: House, live: boolean): Said {
  const { point, devices } = storey;
  const concerns = onStorey(network, house, point.id);
  const lost = point.path === undefined ? "no way out known" : "";
  const router = point === house.gateway ? "the router" : "";
  return {
    says: [plural(devices.length, "device"), router, lost].filter(Boolean).join(" \u00b7 "),
    asks: saidOf(concerns, house),
    whole: wholeOf(concerns),
    figure: carriedSaid(carriedBy(devices), nowOf(network, live)),
  };
}

/**
 * How `device` hangs from what carries it: its band on Wi-Fi, by wire, or what it is. One
 * heard on no link net can name says the band of its own radio, where it has one.
 */
function hangsBy(device: Device, network: Network): string {
  const up = via(network, device);
  const link = linkBetween(network, device.id, up);
  if (link === undefined) {
    return device.roles.includes("switch") ? "switch" : (device.radios[0]?.name ?? "");
  }
  if (link.medium !== "wifi") {
    return "by wire";
  }
  return endAt(link, device.id).radio ?? "Wi-Fi";
}

/** What a thermostat doing `running` wears, set to `mode`; none for a word net doesn't know. */
function thermostatDoing({ running, mode }: Thermostat): Doing | undefined {
  switch (running) {
    case "heating":
      return { mark: "heat", word: "heating" };
    case "cooling":
      return { mark: "cool", word: "cooling" };
    case "idle":
      return { mark: mode === "cool" ? "cool-off" : "heat-off", word: "resting" };
    default:
      return undefined;
  }
}

/** What a TV wears for its power: none where it gave no word of it. */
function televisionDoing({ power }: Television): Doing | undefined {
  switch (power) {
    case "on":
      return { mark: "screen-on", word: "on" };
    case "standby":
      return { mark: "screen-off", word: "standby" };
    default:
      return undefined;
  }
}

/**
 * What a device net asks itself says beside its band: what it's doing, or that it
 * stopped answering, with its temperature as a thermostat's figure while it answers. A TV
 * answering with no word of its power is drawn as any other device, so none.
 */
function ownSaid(device: Device): Pick<DeviceSaid, "doing" | "quiet" | "figure"> | undefined {
  const { thermostat, television } = device;
  if (thermostat !== undefined) {
    if (!thermostat.answering) {
      return { doing: undefined, quiet: { since: thermostat.readAt }, figure: "" };
    }
    const { temperatureC } = thermostat;
    const figure = temperatureC === undefined ? "" : degrees(temperatureC);
    return { doing: thermostatDoing(thermostat), quiet: undefined, figure };
  }
  if (television === undefined) {
    return undefined;
  }
  const figure = carriedSaid(carried(device));
  if (!television.answering) {
    return { doing: undefined, quiet: { since: undefined }, figure };
  }
  const shown = televisionDoing(television);
  return shown === undefined ? undefined : { doing: shown, quiet: undefined, figure };
}

/**
 * A device's row on its storey: its band, what is asked of it, and what it carries; and, for
 * a thermostat or a TV, what it's doing ahead of its band, which stays so it is still seen
 * and heard.
 */
function deviceSaid(device: Device, network: Network): DeviceSaid {
  const concerns = about(network, device.id);
  const asked = {
    asks: concerns.map((concern) => onDevice(concern, network, device)).join(", "),
    whole: wholeOf(concerns),
  };
  const says = hangsBy(device, network);
  const own = ownSaid(device);
  return own === undefined
    ? {
        says,
        ...asked,
        figure: carriedSaid(carried(device)),
        doing: undefined,
        quiet: undefined,
      }
    : { says, ...asked, ...own };
}

/** What the line in's figure says on a read where eero told speeds and counted none of them. */
const UNCOUNTED = "not counted";

/**
 * The line in's row: the provider, that the modem isn't answering, what is worth a look on
 * the line, and what the house carries. On most of its reads eero counts no device's speed,
 * and every row then says no figure; that it wasn't counted is said here alone, once, on the
 * row that says the house's. What it carries is said as now while the page is `live`, which
 * each caller says.
 */
function lineSaid(network: Network, house: House, live: boolean): LineSaid {
  const concerns = onLine(network, house);
  const { down, up } = flowing(network);
  const both = down === undefined && up === undefined ? undefined : (down ?? 0) + (up ?? 0);
  const told = network.devices.some((device) => device.speed !== undefined);
  return {
    says: network.internet?.provider ?? "the modem",
    aside: quiet(network, "modem") === undefined ? "" : "the modem isn't answering",
    asks: saidOf(concerns, house),
    whole: wholeOf(concerns),
    figure: both === undefined && told ? UNCOUNTED : carriedSaid(both, nowOf(network, live)),
  };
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

/** How a device's own mark is drawn: how many of its three arcs, or a plug. */
type Signal = 0 | 1 | 2 | 3 | "wired";

/** How many arcs a signal of `dbm` lights, and the word for it. */
function strengthOf(dbm: number): { readonly arcs: 1 | 2 | 3; readonly word: string } {
  if (dbm > STRONG_DBM) {
    return { arcs: 3, word: "strong" };
  }
  return dbm > FAINT_DBM ? { arcs: 2, word: "fair" } : { arcs: 1, word: "faint" };
}

/**
 * `device`'s own mark: its signal's arcs on Wi-Fi, a plug on a wire. One with a radio that net
 * put on no link is on Wi-Fi with no signal told, so no arc is lit.
 */
function signalOf(device: Device, network: Network): Signal {
  const link = linkBetween(network, device.id, via(network, device));
  const wifi = link === undefined ? device.radios.length > 0 : link.medium === "wifi";
  if (!wifi) {
    return "wired";
  }
  return link?.signalDbm === undefined ? 0 : strengthOf(link.signalDbm).arcs;
}

/** A device a find matched, and what it matched by when that isn't its name. */
interface Found {
  readonly device: Device;
  readonly by: string | undefined;
}

/** Every device a find looks through: those on a storey, top floor first. */
function findable(house: House): readonly Device[] {
  return house.storeys.flatMap((storey) => storey.devices);
}

/**
 * Where `words` stand in `value` as it is written, from its first letter to past its last,
 * whatever their case. A letter can lower to more letters than it is, so a place found in the
 * lowered value is not its place in the one written: each stretch as long as the words, or
 * shorter, is lowered by itself instead.
 */
function spanIn(value: string, words: string): readonly [number, number] | undefined {
  const sought = words.trim().toLowerCase();
  if (sought === "") {
    return undefined;
  }
  for (let at = 0; at < value.length; at += 1) {
    for (let long = Math.min(sought.length, value.length - at); long > 0; long -= 1) {
      if (value.slice(at, at + long).toLowerCase() === sought) {
        return [at, at + long];
      }
    }
  }
  return undefined;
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

/** Where a found device is: its storey, by its point's name. */
function whereOf(device: Device, house: House): string {
  const row = house.rowOf(device.id);
  return row === undefined ? "" : (house.storeys[row]?.point.name ?? "");
}

export type { DeviceSaid, Doing, Found, LineSaid, Lit, Quiet, Said, Signal };
export {
  deviceOf,
  deviceSaid,
  foundIn,
  foundSaid,
  idOf,
  LINE_IN,
  lineSaid,
  litOf,
  nowOf,
  partsOf,
  signalOf,
  spanIn,
  storeySaid,
  strengthOf,
  whereOf,
};

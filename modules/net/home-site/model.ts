// What the home page draws, read from net's device records (modules/net's
// src/serve.rs): each device in the house, a thermostat or a TV net asks
// itself, with the figures its own block in the record gives, in the
// shape net.home-device/1 declares them (modules/net/AGENTS.md, Home),
// and each game console, on while it's among the devices and away while
// net's records of the consoles off the network hold it.
// Every other device is only on the network, so it's kept only for what
// tells one device from another in a line to type. Nothing here touches
// the page, so every case is proven in node, and a record the page
// couldn't read is counted rather than drawn as if it were whole.

import type { Fields, Record } from "../../local-sites/kit/records.ts";
import { isObject, number, object, text, texts } from "../../local-sites/kit/records.ts";

/** One of a thermostat's room sensors, and whether it feels someone there. */
interface Sensor {
  readonly name: string;
  readonly temperatureC: number | undefined;
  readonly occupied: boolean | undefined;
}

/**
 * A thermostat as net last asked it (modules/net's src/model/thermostat.rs),
 * in degrees Celsius whatever its own screen shows. One that didn't answer
 * the last ask keeps what it said before, read at `readAt`.
 */
interface Thermostat {
  readonly kind: "thermostat";
  readonly answering: boolean;
  readonly readAt: number | undefined;
  readonly temperatureC: number | undefined;
  readonly humidity: number | undefined;
  /** What it's doing now, in net's words: heating, cooling or idle. */
  readonly running: string | undefined;
  /** What it's set to: off, heat, cool or auto. */
  readonly mode: string | undefined;
  readonly targetC: number | undefined;
  readonly heatBelowC: number | undefined;
  readonly coolAboveC: number | undefined;
  readonly sensors: readonly Sensor[];
}

/** An app a TV has, by Samsung's id for it and the name net's own list gives it. */
interface App {
  readonly id: string;
  readonly name: string;
}

/** A TV as net last asked it: its power in its own word, the app on screen, the apps it has. */
interface Television {
  readonly kind: "television";
  readonly answering: boolean;
  readonly readAt: number | undefined;
  readonly power: string | undefined;
  readonly app: App | undefined;
  readonly apps: readonly App[];
}

/**
 * A game console, which net never asks: on while it's among the network's devices, and away
 * while eero lists it as off, since when eero last saw it on. It holds no control yet.
 */
interface Console {
  readonly kind: "console";
  readonly on: boolean;
  /** When one away was last on the network; none for one on, or one never seen on. */
  readonly lastOn: number | undefined;
  /**
   * When eero was last read saying one on is on the network, its record's `read_at`, since
   * on is only what that reading said; none for one away.
   */
  readonly readAt: number | undefined;
  /**
   * What model it is, as eero names it, for one on. Of one away the sites' feed passes only
   * its id, name and since (modules/local-sites/home.nix), so none is read, whatever the
   * record holds.
   */
  readonly model: string | undefined;
}

/** A device in the house: net's id for it, its name, its addresses, and what it is. */
interface Place {
  readonly id: string;
  readonly name: string;
  readonly addresses: readonly string[];
  readonly is: Thermostat | Television | Console;
}

/** A device only on the network, kept for what a line to type must tell a place apart from. */
interface Other {
  readonly id: string;
  readonly name: string;
  readonly addresses: readonly string[];
  readonly macs: readonly string[];
  /**
   * Set on a console away, which the network page doesn't count among its devices and net's
   * finder looks for only after those on the network.
   */
  readonly away?: true;
}

/** The house as net's records tell it, and how many records couldn't be read. */
interface House {
  /** Each device in the house, in the order net tells them. */
  readonly places: readonly Place[];
  /** Every device net tells, the places among them, as a line's word is told apart against. */
  readonly devices: readonly Other[];
  readonly unread: number;
}

/** The objects a field holds, each that's an object. */
function objects(value: Fields, field: string): readonly Fields[] {
  const listed = value[field];
  return Array.isArray(listed) ? listed.filter(isObject) : [];
}

function sensorOf(value: Fields): Sensor | undefined {
  const name = text(value, "name");
  const occupied = value["occupied"];
  return name === undefined
    ? undefined
    : {
        name,
        temperatureC: number(value, "temperature_c"),
        occupied: typeof occupied === "boolean" ? occupied : undefined,
      };
}

function thermostatOf(value: Fields): Thermostat {
  return {
    kind: "thermostat",
    answering: value["answering"] === true,
    readAt: number(value, "read_at"),
    temperatureC: number(value, "temperature_c"),
    humidity: number(value, "humidity"),
    running: text(value, "running"),
    mode: text(value, "mode"),
    targetC: number(value, "target_c"),
    heatBelowC: number(value, "heat_below_c"),
    coolAboveC: number(value, "cool_above_c"),
    sensors: objects(value, "sensors").flatMap((each) => sensorOf(each) ?? []),
  };
}

function appOf(value: Fields): App | undefined {
  const id = text(value, "id");
  const name = text(value, "name");
  return id === undefined || name === undefined ? undefined : { id, name };
}

/** A TV's figures; when it was read is its device's, since its block says none of its own. */
function televisionOf(value: Fields, readAt: number | undefined): Television {
  const app = object(value, "app");
  return {
    kind: "television",
    answering: value["answering"] === true,
    readAt,
    power: text(value, "power"),
    app: app === undefined ? undefined : appOf(app),
    apps: objects(value, "apps").flatMap((each) => appOf(each) ?? []),
  };
}

/** The role net gives a device made for playing games (modules/net's src/model.rs). */
const GAME_CONSOLE = "game-console";

/**
 * What a device in the house is, from its own block, or from its role for a game console, which
 * has no block; none for one only on the network.
 */
function isOf(record: Record): Thermostat | Television | Console | undefined {
  const thermostat = object(record, "thermostat");
  if (thermostat !== undefined) {
    return thermostatOf(thermostat);
  }
  const television = object(record, "television");
  if (television !== undefined) {
    return televisionOf(television, number(record, "read_at"));
  }
  return texts(record, "roles")?.includes(GAME_CONSOLE) === true
    ? {
        kind: "console",
        on: true,
        lastOn: undefined,
        readAt: number(record, "read_at"),
        model: text(record, "model"),
      }
    : undefined;
}

/**
 * Each game console off the network, from net's records of them, after the devices on it, the
 * one last on first and any never seen on last, as net and the network page list them, since
 * a watch holds its records in the order it first heard each; two last on at once, or never,
 * by name and then id, so they stand the same on every load; one with no id or name is left
 * out, as it names nothing a reader could find. Only consoles are listed off the network, so
 * each is one. Only its id, name and since are read, the fields the sites' feed passes.
 */
function awayOf(records: readonly Record[]): readonly Place[] {
  const places = records.flatMap((record) => {
    const id = text(record, "id");
    const name = text(record, "name");
    if (id === undefined || name === undefined) {
      return [];
    }
    const is: Console = {
      kind: "console",
      on: false,
      lastOn: number(record, "since"),
      readAt: undefined,
      model: undefined,
    };
    return [{ id, name, addresses: [], is }];
  });
  // One never seen on counts as before any time, so it sorts last.
  return places.sort(
    (one, other) =>
      (other.is.lastOn ?? -1) - (one.is.lastOn ?? -1) ||
      before(one.name, other.name) ||
      before(one.id, other.id),
  );
}

/** Whether `one` sorts before `other`, by code unit so every reader's locale agrees. */
function before(one: string, other: string): number {
  if (one === other) {
    return 0;
  }
  return one < other ? -1 : 1;
}

/**
 * The house as net's device records tell it, each record read as far as it can be, then the
 * consoles net's `away` records hold.
 */
function houseOf(records: readonly Record[], away: readonly Record[] = []): House {
  const places: Place[] = [];
  const devices: Other[] = [];
  let unread = 0;
  for (const record of records) {
    const id = text(record, "id");
    const name = text(record, "name");
    if (id === undefined || name === undefined) {
      unread += 1;
      continue;
    }
    const addresses = texts(record, "addresses") ?? [];
    devices.push({ id, name, addresses, macs: texts(record, "macs") ?? [] });
    const is = isOf(record);
    if (is !== undefined) {
      places.push({ id, name, addresses, is });
    }
  }
  for (const each of awayOf(away)) {
    // One the devices hold is on, whatever a watch a moment behind still says of it, by its id
    // or by the hardware address its id names, which net adds to a docked console's own.
    if (devices.some((device) => device.id === each.id || heldBy(device, each.id))) {
      continue;
    }
    // Kept among the devices too, marked away, so a line's word and an address's fragment tell
    // it apart without counting it where the network page and net's finder don't.
    devices.push({ id: each.id, name: each.name, addresses: [], macs: [], away: true });
    places.push(each);
  }
  return { places, devices, unread };
}

/** Whether `device` holds the hardware address the id `id` names, as `mac:` and the address. */
function heldBy(device: Other, id: string): boolean {
  const told = id.toLowerCase();
  return device.macs.some((mac) => `mac:${mac.toLowerCase()}` === told);
}

export type { App, Console, House, Other, Place, Sensor, Television, Thermostat };
export { heldBy, houseOf };

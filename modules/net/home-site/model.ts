// What the home page draws, read from net's device records (modules/net's
// src/serve.rs): each device in the house, a thermostat or a TV net asks
// itself, with the figures its own block in the record gives, in the
// shape net.home-device/1 declares them (modules/net/AGENTS.md, Home).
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

/** A device in the house: net's id for it, its name, its addresses, and what it is. */
interface Place {
  readonly id: string;
  readonly name: string;
  readonly addresses: readonly string[];
  readonly is: Thermostat | Television;
}

/** A device only on the network, kept for what a line to type must tell a place apart from. */
interface Other {
  readonly id: string;
  readonly name: string;
  readonly addresses: readonly string[];
  readonly macs: readonly string[];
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

/** What a device in the house is, from its own block, or none for one only on the network. */
function isOf(record: Record): Thermostat | Television | undefined {
  const thermostat = object(record, "thermostat");
  if (thermostat !== undefined) {
    return thermostatOf(thermostat);
  }
  const television = object(record, "television");
  return television === undefined ? undefined : televisionOf(television, number(record, "read_at"));
}

/** The house as net's device records tell it, each record read as far as it can be. */
function houseOf(records: readonly Record[]): House {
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
  return { places, devices, unread };
}

export type { App, House, Other, Place, Sensor, Television, Thermostat };
export { houseOf };

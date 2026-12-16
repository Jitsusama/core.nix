// What the network page draws, read from net's records (modules/net's
// src/serve.rs): a record a device, a link, a source, a concern and a game
// console away, and the internet's one. They are rebuilt here into one Network, in the shape
// net's own record has, its fields named as the page's code names things,
// so the drawing reads one thing, and only the fields the page draws. net
// tells a field a source didn't give as null, which is read as none.
// Nothing here touches the page, so every case is proven in node, and a
// record the page couldn't read is said rather than drawn as if it were
// whole.

import type { Held, Record } from "../../local-sites/kit/records.ts";
import { isObject, number, object, text, texts } from "../../local-sites/kit/records.ts";

/** A JSON object, read as nothing more. */
interface Fields {
  readonly [field: string]: unknown;
}

/** A device's way to the internet: each hop after it, as far as the modem. */
interface Path {
  readonly through: readonly string[];
}

/** One of an eero's radios, as eero reads it. */
interface Radio {
  readonly name: string;
  readonly busyPct: number | undefined;
}

/**
 * What a device carries each way now, as eero counts it. On most of its
 * reads eero gives neither way, and the speed is told all the same, since
 * net keeps the hour's busiest beside it: counted neither way, not idle.
 */
interface Speed {
  readonly downMbps: number | undefined;
  readonly upMbps: number | undefined;
}

/** One of the modem's channels, as its status pages give it. */
interface Channel {
  /** Its number, which a wide channel down has none of: net tells that one by where it sits. */
  readonly channel: number | undefined;
  readonly kind: string;
  readonly frequencyHz: number | undefined;
  readonly powerDbmv: number | undefined;
  readonly snrDb: number | undefined;
  readonly uncorrectable: number | undefined;
  /** Down, whether the modem is locked to it; up, whether it's in use. One that isn't has none. */
  readonly active: boolean;
}

/** The modem's own facts, beside its device's. */
interface Modem {
  readonly downstream: readonly Channel[];
  readonly upstream: readonly Channel[];
}

/** One of a thermostat's room sensors, and whether it feels someone there. */
interface Sensor {
  readonly name: string;
  readonly temperatureC: number | undefined;
  readonly occupied: boolean | undefined;
}

/**
 * A thermostat as net last asked it itself (modules/net's src/model/thermostat.rs),
 * its temperatures in degrees Celsius. One that didn't answer the last ask
 * keeps what it said before, read at `readAt`.
 */
interface Thermostat {
  readonly answering: boolean;
  readonly readAt: number | undefined;
  readonly temperatureC: number | undefined;
  readonly humidity: number | undefined;
  /** What it's doing now, in net's words: heating, cooling or idle. */
  readonly running: string | undefined;
  /** What it's set to: heat, cool, auto or off. */
  readonly mode: string | undefined;
  readonly targetC: number | undefined;
  readonly heatBelowC: number | undefined;
  readonly coolAboveC: number | undefined;
  readonly sensors: readonly Sensor[];
}

/** A TV as net last asked it itself: on, standby, or no word, and the app on its screen. */
interface Television {
  readonly power: string | undefined;
  readonly answering: boolean;
  /** The app's name, while it shows one net knows. */
  readonly app: string | undefined;
}

/** One device on the network, by net's id for it. */
interface Device {
  readonly id: string;
  readonly name: string;
  readonly roles: readonly string[];
  readonly addresses: readonly string[];
  readonly source: string | undefined;
  readonly vendor: string | undefined;
  readonly model: string | undefined;
  readonly upS: number | undefined;
  readonly readAt: number | undefined;
  /** When eero first saw it, in seconds since the epoch. */
  readonly joinedAt: number | undefined;
  readonly path: Path | undefined;
  readonly radios: readonly Radio[];
  readonly speed: Speed | undefined;
  readonly modem: Modem | undefined;
  readonly thermostat: Thermostat | undefined;
  readonly television: Television | undefined;
}

/** One end of a link: its device, and the radio or port it uses there. */
interface End {
  readonly device: string;
  readonly radio: string | undefined;
  readonly port: string | undefined;
}

/** A link between two devices. */
interface Link {
  readonly a: End;
  readonly b: End;
  readonly medium: string;
  readonly channel: number | undefined;
  readonly speedMbps: number | undefined;
  readonly signalDbm: number | undefined;
}

/** One place net reads, and how it stands. */
interface Source {
  readonly name: string;
  readonly state: string;
  /** When it last answered, and since when it hasn't, in seconds since the epoch. */
  readonly readAt: number | undefined;
  readonly since: number | undefined;
  /** Why it isn't answering, in net's own words. */
  readonly reason: string | undefined;
}

/** The internet as eero last measured it. */
interface Internet {
  readonly provider: string | undefined;
  readonly downMbps: number | undefined;
  readonly upMbps: number | undefined;
  readonly measuredAt: number | undefined;
}

/** Something net names worth a look, in its own words. */
interface Concern {
  readonly kind: string;
  readonly device: string;
  readonly on: string | undefined;
  readonly other: string | undefined;
  readonly says: string;
  /** Its place in net's order, worst first from 0. */
  readonly rank: number;
}

/** A game console off the network, as net keeps it: its name, and when it was last on. */
interface Away {
  readonly id: string;
  readonly name: string;
  /** When it was last on, where its source said. */
  readonly since: number | undefined;
}

/** The whole network as the page draws it. */
interface Network {
  readonly devices: readonly Device[];
  readonly links: readonly Link[];
  readonly sources: readonly Source[];
  readonly internet: Internet | undefined;
  readonly concerns: readonly Concern[];
  /**
   * The game consoles off the network, the one last on first and one with no time last, a tie
   * by name and then by id so two readings never swap them.
   */
  readonly away: readonly Away[];
  /** What the records held that couldn't be read, for the page to say. */
  readonly unread: readonly string[];
}

/** The watches the page holds, one a kind net serves it. */
interface Watched {
  readonly device: Held;
  readonly link: Held;
  readonly source: Held;
  readonly internet: Held;
  readonly concern: Held;
  readonly away: Held;
}

/**
 * The kinds the page waits for before it draws. The consoles away aren't among them: a daemon
 * from before net served them tells none, and the house is drawn whole without them.
 */
const KINDS = ["device", "link", "source", "internet", "concern"] as const;
const AWAY = "away";

/** The objects in `record`'s field `field`, leaving out anything else. */
function objects(record: Fields, field: string): readonly Fields[] {
  const value = record[field];
  return Array.isArray(value) ? value.filter(isObject) : [];
}

/** Each of `values` read by `reader`, leaving out those it couldn't. */
function read<T>(values: readonly Fields[], reader: (value: Fields) => T | undefined): T[] {
  return values.flatMap((value) => {
    const got = reader(value);
    return got === undefined ? [] : [got];
  });
}

function pathOf(value: Fields | undefined): Path | undefined {
  return value === undefined ? undefined : { through: texts(value, "through") ?? [] };
}

function radioOf(value: Fields): Radio | undefined {
  const name = text(value, "name");
  return name === undefined ? undefined : { name, busyPct: number(value, "busy_pct") };
}

function speedOf(value: Fields | undefined): Speed | undefined {
  return value === undefined
    ? undefined
    : { downMbps: number(value, "down_mbps"), upMbps: number(value, "up_mbps") };
}

function channelOf(value: Fields): Channel | undefined {
  const kind = text(value, "kind");
  return kind === undefined
    ? undefined
    : {
        channel: number(value, "channel"),
        kind,
        frequencyHz: number(value, "frequency_hz"),
        powerDbmv: number(value, "power_dbmv"),
        snrDb: number(value, "snr_db"),
        uncorrectable: number(value, "uncorrectable"),
        active: value["active"] !== false,
      };
}

function modemOf(value: Fields | undefined): Modem | undefined {
  return value === undefined
    ? undefined
    : {
        downstream: read(objects(value, "downstream"), channelOf),
        upstream: read(objects(value, "upstream"), channelOf),
      };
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

function thermostatOf(value: Fields | undefined): Thermostat | undefined {
  return value === undefined
    ? undefined
    : {
        answering: value["answering"] === true,
        readAt: number(value, "read_at"),
        temperatureC: number(value, "temperature_c"),
        humidity: number(value, "humidity"),
        running: text(value, "running"),
        mode: text(value, "mode"),
        targetC: number(value, "target_c"),
        heatBelowC: number(value, "heat_below_c"),
        coolAboveC: number(value, "cool_above_c"),
        sensors: read(objects(value, "sensors"), sensorOf),
      };
}

function televisionOf(value: Fields | undefined): Television | undefined {
  return value === undefined
    ? undefined
    : {
        power: text(value, "power"),
        answering: value["answering"] === true,
        app: text(object(value, "app") ?? {}, "name"),
      };
}

const MILLISECONDS = 1000;

/** The moment `field` of `value` names, as eero writes one, in seconds since the epoch. */
function moment(value: Fields, field: string): number | undefined {
  const at = Date.parse(text(value, field) ?? "");
  return Number.isFinite(at) ? Math.floor(at / MILLISECONDS) : undefined;
}

/**
 * When eero first saw a device, which eero alone says, kept whole under
 * the record's `detail` (modules/net/src/sources/eero.rs).
 */
function joinedOf(record: Record): number | undefined {
  return moment(object(object(record, "detail") ?? {}, "eero") ?? {}, "first_seen");
}

function deviceOf(record: Record): Device | undefined {
  const id = text(record, "id");
  const name = text(record, "name");
  if (id === undefined || name === undefined) {
    return undefined;
  }
  return {
    id,
    name,
    roles: texts(record, "roles") ?? [],
    addresses: texts(record, "addresses") ?? [],
    source: text(record, "source"),
    vendor: text(record, "vendor"),
    model: text(record, "model"),
    upS: number(record, "up_s"),
    readAt: number(record, "read_at"),
    joinedAt: joinedOf(record),
    path: pathOf(object(record, "path")),
    radios: read(objects(record, "radios"), radioOf),
    speed: speedOf(object(record, "speed")),
    modem: modemOf(object(record, "modem")),
    thermostat: thermostatOf(object(record, "thermostat")),
    television: televisionOf(object(record, "television")),
  };
}

function endOf(value: Fields | undefined): End | undefined {
  const device = value === undefined ? undefined : text(value, "device");
  return value === undefined || device === undefined
    ? undefined
    : { device, radio: text(value, "radio"), port: text(value, "port") };
}

function linkOf(record: Record): Link | undefined {
  const a = endOf(object(record, "a"));
  const b = endOf(object(record, "b"));
  const medium = text(record, "medium");
  if (a === undefined || b === undefined || medium === undefined) {
    return undefined;
  }
  return {
    a,
    b,
    medium,
    channel: number(record, "channel"),
    speedMbps: number(record, "speed_mbps"),
    signalDbm: number(record, "signal_dbm"),
  };
}

function sourceOf(record: Record): Source | undefined {
  const name = text(record, "name");
  const state = text(record, "state");
  return name === undefined || state === undefined
    ? undefined
    : {
        name,
        state,
        readAt: number(record, "read_at"),
        since: number(record, "since"),
        reason: text(record, "reason"),
      };
}

function internetOf(record: Record): Internet {
  return {
    provider: text(record, "provider"),
    downMbps: number(record, "down_mbps"),
    upMbps: number(record, "up_mbps"),
    measuredAt: number(record, "measured_at"),
  };
}

/** A concern, its own kind told as `concern` since `kind` is the record's. */
function concernOf(record: Record): Concern | undefined {
  const kind = text(record, "concern");
  const device = text(record, "device");
  const says = text(record, "says");
  return kind === undefined || device === undefined || says === undefined
    ? undefined
    : {
        kind,
        device,
        says,
        on: text(record, "on"),
        other: text(record, "other"),
        // One with no place goes after every one net placed.
        rank: number(record, "rank") ?? Number.MAX_SAFE_INTEGER,
      };
}

/** Whether `one` sorts before `other`, by code unit so every reader's locale agrees. */
function before(one: string, other: string): number {
  if (one === other) {
    return 0;
  }
  return one < other ? -1 : 1;
}

function awayOf(record: Record): Away | undefined {
  const id = text(record, "id");
  const name = text(record, "name");
  return id === undefined || name === undefined
    ? undefined
    : { id, name, since: number(record, "since") };
}

/**
 * The network the watches hold, or none until each kind has been told
 * once, so a page never draws half a network as if it were all of it.
 */
function networkOf(watched: Watched, told: ReadonlySet<string>): Network | undefined {
  if (!KINDS.every((kind) => told.has(kind))) {
    return undefined;
  }
  const unread: string[] = [];
  const each = <T>(held: Held, reader: (record: Record) => T | undefined, kind: string): T[] =>
    held.all().flatMap((record) => {
      const got = reader(record);
      if (got === undefined) {
        unread.push(`${kind} ${record.key}`);
        return [];
      }
      return [got];
    });
  const devices = each(watched.device, deviceOf, "device");
  const sources = each(watched.source, sourceOf, "source");
  const [internet] = watched.internet.all();
  return {
    devices,
    links: each(watched.link, linkOf, "link"),
    sources: [...sources].sort((one, other) => one.name.localeCompare(other.name)),
    internet: internet === undefined ? undefined : internetOf(internet),
    // A watch hears records by key, so net's worst-first order comes back
    // from each concern's rank.
    concerns: each(watched.concern, concernOf, "concern").sort(
      (one, other) => one.rank - other.rank,
    ),
    away: each(watched.away, awayOf, AWAY).sort(
      (one, other) =>
        (other.since ?? -1) - (one.since ?? -1) ||
        before(one.name, other.name) ||
        before(one.id, other.id),
    ),
    unread,
  };
}

export type {
  Away,
  Channel,
  Concern,
  Device,
  End,
  Link,
  Network,
  Sensor,
  Source,
  Television,
  Thermostat,
  Watched,
};
export { AWAY, KINDS, networkOf };

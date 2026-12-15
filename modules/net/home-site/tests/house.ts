// The made-up house the tests share, told as net's daemon tells its device
// records (modules/net/src/serve.rs): a thermostat heating, a TV on with an
// app on screen, an eero and a phone only on the network; and apart, a
// game console on the network and one away, which a case adds where it
// reads them. house.json holds it, so a case changes one record and reads
// the rest as they are. Every device eero read carries that read's one
// time, as net gives it (src/sources/eero.rs), and only the thermostat's
// own reading has another.

import { readFileSync } from "node:fs";
import type { Record } from "../../../local-sites/kit/records.ts";
import { type House, houseOf, type Place } from "../model.ts";

interface Kept {
  readonly now: number;
  readonly devices: readonly Record[];
  readonly consoles: readonly Record[];
  readonly away: readonly Record[];
}

const kept: Kept = JSON.parse(readFileSync(new URL("house.json", import.meta.url), "utf8"));

/** The moment the house's times are told against, in seconds since the epoch. */
const NOW = kept.now;
/** Every device record, as net tells them. */
const RECORDS = kept.devices;
/** A game console's device record, on the network, and net's record of one away from it. */
const CONSOLES = kept.consoles;
const AWAY = kept.away;
/** The house's own, by the ids net gives them. */
const HALL = "mac:02:00:00:00:00:0d";
const LIVING = "mac:02:00:00:00:00:90";
const DEN = "eero:2001";
const SWITCH = "mac:02:00:00:00:00:0f";
const DECK = "mac:02:00:00:00:00:18";

/** The records with the one keyed `key` changed by `change`. */
function changed(key: string, change: (record: Record) => Record): readonly Record[] {
  return RECORDS.map((record) => (record.key === key ? change(record) : record));
}

/** The records with the device `id`'s own block `block` mended by `fields`. */
function mended(id: string, block: string, fields: object): readonly Record[] {
  return changed(`device:${id}`, (record) => ({
    ...record,
    [block]: { ...(record[block] as object), ...fields },
  }));
}

/** The records with the device `id` renamed `name`. */
function renamed(id: string, name: string, records = RECORDS): readonly Record[] {
  return records.map((record) => (record.key === `device:${id}` ? { ...record, name } : record));
}

/** The house the records make, by default the made-up one, with any consoles `away`. */
function house(records: readonly Record[] = RECORDS, away: readonly Record[] = []): House {
  return houseOf(records, away);
}

/** The made-up house with its console on and its console away. */
function played(): House {
  return house([...RECORDS, ...CONSOLES], AWAY);
}

/** The place `id` in the house `these` make. */
function place(id: string, these: House = house()): Place {
  const found = these.places.find((each) => each.id === id);
  if (found === undefined) {
    throw new Error(`the house holds no place ${id}`);
  }
  return found;
}

export {
  AWAY,
  CONSOLES,
  changed,
  DECK,
  DEN,
  HALL,
  house,
  LIVING,
  mended,
  NOW,
  place,
  played,
  RECORDS,
  renamed,
  SWITCH,
};

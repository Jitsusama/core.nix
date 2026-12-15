// The made-up house the tests share, told as net's daemon tells it
// (modules/net/src/serve.rs): each record is net's own object with its key
// and kind, a concern's own kind under `concern` and its place worst first
// under `rank`. It is net.json, the one the live test's stand-in net
// holds, so the node tests and the browser read the same house.

import { readFileSync } from "node:fs";
import { Held } from "../../../local-sites/kit/records.ts";
import { houseOf } from "../storeys.ts";
import { KINDS, type Network, networkOf, type Watched } from "../model.ts";
import type { Mycelium } from "../mycelium.ts";

interface Told {
  readonly key: string;
  readonly kind: string;
  readonly [field: string]: unknown;
}

/** What a round tells otherwise than the house does: the keys gone, and the records told. */
interface Otherwise {
  readonly gone: readonly string[];
  readonly told: readonly Told[];
}

interface Kept {
  readonly now: number;
  readonly kinds: { readonly [kind: string]: readonly Told[] };
  /** What the round before eero's daemon has written its record tells otherwise. */
  readonly before_eero: Otherwise;
  /** Both ways net says a switch its reader says silent, each a concern as net tells one. */
  readonly silent: readonly Told[];
}

const kept: Kept = JSON.parse(readFileSync(new URL("net.json", import.meta.url), "utf8"));

/** Every record of the house, whatever its kind. */
const records: readonly Told[] = Object.values(kept.kinds).flat();

/** The moment the house's times are told against, in seconds since the epoch. */
const NOW = kept.now;
const QUARTER_HOUR = 900;

/** Each watch told `these` whole, each to its kind's, and the kinds told. */
function told(these: readonly Told[] = records): {
  readonly watched: Watched;
  readonly kinds: ReadonlySet<string>;
} {
  const heldOf = (kind: string): Held => {
    const held = new Held();
    held.took({ records: these.filter((record) => record.kind === kind) });
    return held;
  };
  const watched: Watched = {
    device: heldOf("device"),
    link: heldOf("link"),
    source: heldOf("source"),
    internet: heldOf("internet"),
    concern: heldOf("concern"),
    away: heldOf("away"),
  };
  return { watched, kinds: new Set(these.map((record) => record.kind)) };
}

/**
 * The network `these` records make once every kind has been told, a kind
 * they hold none of told as empty, which every case expects to be drawn.
 */
function networkFrom(these: readonly Told[] = records): Network {
  const network = networkOf(told(these).watched, new Set(KINDS));
  if (network === undefined) {
    throw new Error("every kind was told, so the page draws the house");
  }
  return network;
}

/**
 * The house as the page reads it while net's feeds are live: its network, its storeys, and no
 * mycelium beside it.
 */
function reading(these: readonly Told[] = records, mycelium: Mycelium = { machines: [] }) {
  const network = networkFrom(these);
  return { network, house: houseOf(network), mycelium, now: NOW, live: true };
}

/** `these` with the record of `key` changed by `change`, or dropped where it gives none. */
function changed(
  key: string,
  change: (record: Told) => Told | undefined,
  these: readonly Told[] = records,
): readonly Told[] {
  if (!these.some((record) => record.key === key)) {
    throw new Error(`the house holds no ${key} to change`);
  }
  return these.flatMap((record) => (record.key === key ? (change(record) ?? []) : [record]));
}

/**
 * `these` on a read where eero counted no device's speed, as on most of its reads: net tells
 * each speed all the same, both ways null, with the hour's busiest it keeps beside them.
 */
function uncounted(these: readonly Told[] = records): readonly Told[] {
  return these.map((record) =>
    record["speed"] === undefined
      ? record
      : { ...record, speed: { ...(record["speed"] as object), down_mbps: null, up_mbps: null } },
  );
}

/**
 * `these` with the source `name` told as not answering since a quarter of an hour, when it
 * last did, for net's `reason`, or as `state` where that isn't unreachable.
 */
function silent(
  name: string,
  reason: string | null,
  these: readonly Told[] = records,
  state = "unreachable",
): readonly Told[] {
  const since = NOW - QUARTER_HOUR;
  return changed(
    `source:${name}`,
    (record) => ({ ...record, state, read_at: since, since, reason }),
    these,
  );
}

/** Why net says the switch's pages didn't answer, as its reader words one such read. */
const SWITCH_STOPPED = "its System Info page didn't answer: the connection failed";

/**
 * net's own sentence for a silent switch that holds `holding`, as a concern, from the two ways
 * net says one that net.json keeps and net's own tests hold to it (serve.rs).
 */
function saidSilent(holding: string): Told {
  const said = kept.silent.find((each) => String(each["says"]).includes(holding));
  if (said === undefined) {
    throw new Error(`net.json says no silent switch in words holding ${holding}`);
  }
  return said;
}

/**
 * `these` as net tells them while the switch's pages don't answer: no device read by the
 * switch's own reader, its source unreachable, and `concern`, net's sentence for it.
 */
function switchSilent(concern: Told, these: readonly Told[] = records): readonly Told[] {
  const unread = these.filter(
    (record) => !(record.kind === "device" && record["source"] === "switch"),
  );
  return [...silent("switch", SWITCH_STOPPED, unread), concern];
}

/**
 * The house in the round before eero's daemon has written its record, as the first after a
 * login can be: net tells what else answered alone, the modem and the switch, with no link
 * and no internet, and why eero's record wasn't read. It is what net.json says that round
 * tells otherwise, which net's own tests hold to the daemon (serve.rs). Each record told
 * otherwise stands for the house's own of its key, so one the house holds none of is refused
 * rather than left out: the live test's stand-in is told it, and the two would read different
 * houses for the one minute.
 */
function beforeEero(round: Otherwise = kept.before_eero): readonly Told[] {
  const { gone } = round;
  const otherwise = new Map(round.told.map((record) => [record.key, record]));
  for (const key of otherwise.keys()) {
    if (!records.some((record) => record.key === key)) {
      throw new Error(`the house holds no ${key} for the round before eero to tell otherwise`);
    }
  }
  return records
    .filter((record) => !gone.includes(record.key))
    .map((record) => otherwise.get(record.key) ?? record);
}

/**
 * The same round away from home, where the modem's pages and the switch's reader don't answer
 * either: net tells no device at all, and each source as unread since that round, with its
 * own reason (modules/net/src/sources/modem.rs and daemon.rs).
 */
function beforeEeroAway(): readonly Told[] {
  const unread =
    (reason: string) =>
    (record: Told): Told => ({
      ...record,
      state: "unreachable",
      read_at: null,
      since: NOW,
      reason,
    });
  const modem = changed("source:modem", unread("its system page didn't answer"), beforeEero());
  return changed("source:switch", unread("its reader's report isn't there"), modem).filter(
    (record) => record.kind === "source",
  );
}

/** The first of `these`, which the case's house holds. */
function first<T>(these: readonly T[]): T {
  const [one] = these;
  if (one === undefined) {
    throw new Error("the case's house holds what it reads first");
  }
  return one;
}

// The house's own, by the ids net gives them.
const mac = (end: string): string => `mac:00:00:5e:00:53:${end}`;
const IDS = {
  upstairs: "eero:3",
  main: "eero:2",
  basement: "eero:1",
  kestrel: mac("20"),
  printer: mac("10"),
  office: mac("11"),
  tern: mac("21"),
  tv: mac("30"),
  wren: mac("22"),
  closet: mac("40"),
  gull: mac("23"),
  porch: mac("31"),
  tablet: mac("32"),
  deck: mac("50"),
} as const;

export type { Told };
export {
  beforeEero,
  beforeEeroAway,
  changed,
  first,
  IDS,
  NOW,
  networkFrom,
  reading,
  records,
  saidSilent,
  silent,
  switchSilent,
  told,
  uncounted,
};

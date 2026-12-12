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

interface Kept {
  readonly now: number;
  readonly kinds: { readonly [kind: string]: readonly Told[] };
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

/** The house as the page reads it: its network, its storeys, and no mycelium beside it. */
function reading(these: readonly Told[] = records, mycelium: Mycelium = { machines: [] }) {
  const network = networkFrom(these);
  return { network, house: houseOf(network), mycelium, now: NOW };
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
  display: mac("11"),
  tern: mac("21"),
  tv: mac("30"),
  wren: mac("22"),
  closet: mac("40"),
  gull: mac("23"),
  porch: mac("31"),
  tablet: mac("32"),
} as const;

export type { Told };
export { changed, first, IDS, NOW, networkFrom, reading, records, silent, told, uncounted };

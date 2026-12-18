// What the map draws, made from the node's records as a watch holds them, and
// the page's one reader of them.
//
// The cells are the very objects `mycelium networks -o json` prints, made by
// the node's own model (its `cell` kind), so the map and the command never
// differ and nothing here re-derives them. A record adds its `key` and
// `heard`, and drops its `kind`, which is the interface's; both are put back
// as the command says them. The machines add what their cells leave out
// (memory, disk, power, room), a basin's machines folded into the one stand
// the page says of it. The builders the machine sends its builds to are the
// node's own records too (its `builder` kind), apart from the cells, since
// nothing runs on them but builds. The ties between cells, each pair that
// talked in the last day, are the node's too (its `tie` kind): how many
// messages each end sent, never what they said, with a strength the map
// fades to now. A feeding (its `fed` kind) is which receptor fed which cell
// and when, the one record of a cell taking what a receptor hears; who made
// each cell is read off its record, else its forage (lineage.ts). A forage
// (its `forage` kind) also says what a cell of this machine is for and the
// plans it keeps, which an opened cell says (forage.ts). A network (its
// `network` kind) is read only for the one an address opens the map on:
// its name, its title, its cells and the one that leads it (network.ts).
// A question one cell put to another and still waiting (its `unanswered`
// kind) is read for who asked, who owes and since when (waits.ts). Work a
// cell landed (its `landing` kind) is counted for each cell that landed
// some on the reading's own day, with when the last landed (landed.ts).

import {
  type Fields,
  type Held,
  isObject,
  number,
  text,
  texts,
} from "../../local-sites/kit/records.ts";
import { BALANCE_FRESH_MS, type Balance, balanceOf, latestReading, sharesOf } from "./balance.ts";
import { type Forage, foragesOf } from "./forage.ts";
import { budsFallOf } from "./buds.ts";
import { dayEndOf, type Landing, landingsOf } from "./landed.ts";
import { type Made, madeOf } from "./lineage.ts";
import { type Look, looksOf } from "./looks.ts";
import { type Talk, talksOf } from "./talks.ts";
import { type Network, networksOf } from "./network.ts";
import { type Wait, waitsOf } from "./waits.ts";
import type { Builder } from "./words.ts";

/**
 * How long a tie's strength takes to halve, as the node grows it: two
 * hours, its own `HALF_LIFE`, so a tie said as it stood at its last
 * message reads as it stands now.
 */
const TIE_HALF_LIFE_MS = 2 * 3_600_000;

/**
 * How long a feeding is drawn after it was said: ten minutes, the node's own
 * `SHOWN_FOR`, so the map lets the line go when the node stops serving it,
 * and before, where the record lingers in a watch with nothing else moving.
 */
const FED_SHOWN_MS = 600_000;

/**
 * How far ahead of the page's clock a feeding may be said and still be drawn:
 * a minute, for clocks a little apart. A feeding is an event with its own ten
 * minutes, so one said further ahead would stay up past them.
 */
const FED_AHEAD_MS = 60_000;

/** What joins a tie's two ends in its key, which no cell's name holds. */
const TIE_SEPARATOR = "~";

/**
 * The node's records, a watch's for each kind the map reads. The balance is
 * the balance service's latest reading, which a node serves only where the
 * service runs, so a page without it says none; the builders are watched
 * the same way, so a node too old to serve them names none. The ties, the
 * feedings, the forages and the networks are there only once their watch
 * has answered, since a node too old to serve one would otherwise read as
 * one with none.
 */
interface Heard {
  readonly cell: Held;
  readonly machine: Held;
  readonly balance?: Held;
  readonly builder?: Held;
  readonly tie?: Held | undefined;
  readonly fed?: Held | undefined;
  readonly forage?: Held | undefined;
  readonly network?: Held | undefined;
  readonly look?: Held | undefined;
  readonly talks?: Held | undefined;
  readonly unanswered?: Held | undefined;
  readonly landing?: Held | undefined;
}

/** A receptor feeding a cell: the receptor's address, the cell's, and when it was fed. */
interface Fed {
  readonly receptor: string;
  readonly cell: string;
  readonly at: string;
}

/**
 * Two cells that talked in the last day: their names, the one that sorts
 * first first; when the last message between them was sent; how many each
 * sent in the last hour and the day, in the order of `ends`; and the tie's
 * strength as it stands now.
 */
interface Tie {
  readonly ends: readonly [string, string];
  readonly at: string;
  readonly hour: unknown;
  readonly today: unknown;
  readonly strength: number;
}

/** What the map draws of one reading. */
interface Now {
  readonly at: string;
  readonly cells: readonly Fields[];
  readonly machines: readonly Fields[];
  readonly builders: readonly Builder[];
  readonly balance: Balance | null;
  /** None while the node hasn't told them: the web is laid out once they are heard. */
  readonly ties: readonly Tie[] | null;
  /** None while the node hasn't told them, as an older node serves none. */
  readonly fed: readonly Fed[] | null;
  /** The cell that made each cell, where the node knows one did (lineage.ts). */
  readonly made: readonly Made[];
  /** What each cell of this machine is for and keeps, where its forage says either. */
  readonly forages: readonly Forage[];
  /** The realm's networks, of what an address names one by (network.ts); none until told. */
  readonly networks?: readonly Network[] | null;
  /** Each look that waits on him, under the cell that pointed him at it (looks.ts). */
  readonly looks?: readonly Look[];
  /** The newest thing he said to each session of this machine, and how it stands (talks.ts). */
  readonly talks?: readonly Talk[];
  /** Each question waiting between two cells (waits.ts); none while the node hasn't told them. */
  readonly waits?: readonly Wait[] | null;
  /** Each cell that landed work today, and how much (landed.ts); none while the node hasn't told. */
  readonly landed?: readonly Landing[] | null;
  /** Whether it is of an earlier moment of the day (past.ts), where nothing is his to act on. */
  readonly past?: boolean;
}

/**
 * `value` with every Unicode ellipsis written as three full stops: window
 * titles arrive cut with one, and the map writes a cut the same way
 * whoever made it.
 */
function plain(value: unknown): unknown {
  if (typeof value === "string") {
    return value.replace(/\u2026/gu, "...");
  }
  if (Array.isArray(value)) {
    return value.map(plain);
  }
  if (isObject(value)) {
    return Object.fromEntries(Object.entries(value).map(([field, each]) => [field, plain(each)]));
  }
  return value;
}

/** `record` as the command prints it: its own kind, and no key or heard. */
function asPrinted(record: Fields, kind: string): Fields {
  const { key: _key, heard: _heard, ...fields } = record;
  return { kind, ...fields };
}

/** The field `field` of `record` when it is an object, else an empty one. */
function within(record: Fields, field: string): Fields {
  const value = record[field];
  return isObject(value) ? value : {};
}

/**
 * A basin's name as the node reads one, a DNS label: lower-case letters,
 * digits and hyphens, at most 63, never a hyphen at either end, so a name
 * the node would refuse is never drawn either.
 */
const BASIN_NAME = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/u;

/** The basin a machine declares itself one of, or null where it names none. */
function basinOf(said: unknown): string | null {
  return typeof said === "string" && BASIN_NAME.test(said) ? said : null;
}

/** A machine record as the map draws it, its room and what it declares flattened. */
function machineOf(record: Fields): Fields {
  const room = within(record, "room");
  const declared = within(record, "declared");
  return {
    name: record["name"],
    state: record["state"],
    model_name: record["model_name"],
    os: record["os"],
    system: record["system"],
    cores: within(record, "cpu")["cores"],
    memory: record["memory"],
    disk: record["disk"],
    disk_free: record["disk_free"],
    disk_band: record["disk_band"],
    power: record["power"],
    available: room["memory_available"] ?? null,
    pressure: room["pressure"] ?? null,
    over: room["over"] ?? [],
    reach: declared["reach"] ?? [],
    leaves_at: declared["leaves_at"] ?? null,
    // The pool of cloud machines it was borrowed from, by the pool's own
    // short name; anything but a name reads as no basin at all.
    basin: basinOf(declared["basin"]),
    measured_at: record["measured_at"],
  };
}

/**
 * The word a basin's mark is named by after the basin's own name, so it
 * reads as what it is and is never a machine's name, which holds no space.
 */
const BASIN_WORD = "basin";

/** Orders names as the map lists them. */
const collate = new Intl.Collator("en-CA").compare;

/** `record`'s `field` where it is a number, else nothing. */
function count(record: Fields, field: string): number {
  const value = record[field];
  return typeof value === "number" ? value : 0;
}

/** The most each of `machines` is pressed, field by field, or null where none measured. */
/** The disk guard's bands that say a disk fills, the fullest last. */
const FILLING_BANDS = ["filling", "nearly-full", "critically-full"];

/** The fullest band of any machine's disk, or none while none fills. */
function fullest(machines: readonly Fields[]): string | null {
  const bands = machines.map((each) => FILLING_BANDS.indexOf(String(each["disk_band"])));
  return FILLING_BANDS[Math.max(-1, ...bands)] ?? null;
}

function mostPressed(machines: readonly Fields[]): Fields | null {
  const measured = machines.map((machine) => machine["pressure"]).filter(isObject);
  if (measured.length === 0) {
    return null;
  }
  const most = (field: string): number => Math.max(...measured.map((each) => count(each, field)));
  return { cpu: most("cpu"), memory: most("memory"), io: most("io") };
}

/**
 * A basin's machines as the one stand the map draws: named by the basin,
 * its machines listed in it by name, ready while any of them is, the sum of
 * their cores and memory, and the worst of how they are pressed, short and
 * how full their disks are, so a machine in trouble is never hidden by the
 * basin it is in.
 */
function basinStand(basin: string, machines: readonly Fields[]): Fields {
  const members = [...machines].sort((one, other) =>
    collate(String(one["name"]), String(other["name"])),
  );
  const sum = (field: string): number =>
    members.reduce((total, member) => total + count(member, field), 0);
  return {
    name: `${basin} ${BASIN_WORD}`,
    basin,
    members,
    state: members.some((member) => member["state"] === "ready") ? "ready" : members[0]?.["state"],
    cores: sum("cores"),
    memory: sum("memory"),
    pressure: mostPressed(members),
    over: [...new Set(members.flatMap((member) => member["over"]).filter(Boolean))],
    disk_band: fullest(members),
    leaves_at: null,
    share: null,
  };
}

/**
 * The machines as the map draws them. A basin lends machines by the hour,
 * under names it makes up, so each basin stands once, named by the basin,
 * whatever machines it has lent this minute. Each machine of no basin
 * stands as itself, in the order the node first told of it, and the basins
 * after them by name, so a basin giving a machine back moves nothing.
 */
function standsOf(machines: readonly Fields[]): Fields[] {
  const lone: Fields[] = [];
  const basins = new Map<string, Fields[]>();
  for (const machine of machines) {
    const basin = machine["basin"];
    if (typeof basin === "string") {
      basins.set(basin, [...(basins.get(basin) ?? []), machine]);
    } else {
      lone.push(machine);
    }
  }
  const stands = [...basins]
    .sort(([one], [other]) => collate(one, other))
    .map(([basin, members]) => basinStand(basin, members));
  return [...lone, ...stands];
}

/**
 * The feedings still drawn at `at`, the latest first, each said in the last
 * ten minutes; none at all when the node serves nothing of them.
 */
function fedOf(held: Held | undefined, at: number): Fed[] | null {
  if (held === undefined) {
    return null;
  }
  const fed: { readonly when: number; readonly said: Fed }[] = [];
  for (const record of held.all()) {
    const receptor = text(record, "receptor");
    const cell = text(record, "cell");
    const said = text(record, "at");
    const when = said === undefined ? Number.NaN : Date.parse(said);
    // One said a little ahead of this clock is drawn rather than held back
    // until something else moves, but never one so far ahead that it would
    // stay up past its ten minutes, or that the clocks can't both be right.
    if (receptor && cell && said && at - when < FED_SHOWN_MS && when - at < FED_AHEAD_MS) {
      fed.push({ when, said: { receptor, cell, at: new Date(when).toISOString() } });
    }
  }
  return fed.sort((one, other) => other.when - one.when).map((each) => each.said);
}

/**
 * When the first thing drawn of `now` goes out of date, if anything will: a
 * balance reading going stale, a feeding's ten minutes ending, or the day
 * its caps were drawn for. The page draws again then, so each leaves on time
 * with nothing else moving.
 */
function expiryOf(now: Now): number | undefined {
  const bud = budsFallOf(now.cells, now.at);
  const dues = [
    ...(now.balance === null ? [] : [Date.parse(now.balance.at) + BALANCE_FRESH_MS]),
    ...(now.fed ?? []).map((each) => Date.parse(each.at) + FED_SHOWN_MS),
    ...((now.landed ?? []).length > 0 ? [dayEndOf(now.at)] : []),
    ...(bud === undefined ? [] : [bud]),
  ];
  return dues.length > 0 ? Math.min(...dues) : undefined;
}

/** A tie's two ends from its key, when it is a pair's and not a cell's own. */
function endsOf(key: string): [string, string] | undefined {
  const ends = key.slice(key.indexOf(":") + 1).split(TIE_SEPARATOR);
  const [first, second] = ends;
  return ends.length === 2 && first && second ? [first, second] : undefined;
}

/**
 * The ties between cells, the strongest first, each faded from its last
 * message to `at`; none at all when the node serves nothing of them. A
 * cell's own talk, keyed by its name alone, is no tie.
 */
function tiesOf(held: Held | undefined, at: number): Tie[] | null {
  if (held === undefined) {
    return null;
  }
  const ties: Tie[] = [];
  for (const record of held.all()) {
    const ends = endsOf(record.key);
    const heard = record["heard"];
    const strength = record["strength"];
    if (ends !== undefined && typeof heard === "number" && typeof strength === "number") {
      const faded = strength * 0.5 ** (Math.max(at - heard, 0) / TIE_HALF_LIFE_MS);
      ties.push({
        ends,
        at: new Date(heard).toISOString(),
        hour: record["hour"] ?? [0, 0],
        today: record["today"] ?? [0, 0],
        strength: Math.round(faded * 1000) / 1000,
      });
    }
  }
  return ties.sort((one, other) => other.strength - one.strength);
}

/** Whether a cell is drawn as one: a session or a receptor, not a machine. */
function drawn(cell: Fields): boolean {
  return cell["type"] === "session" || cell["type"] === "receptor";
}

/**
 * A builder record as the map draws it: what is missing reads as nothing
 * said, and a state the node didn't give, or gave empty, as unknown.
 */
function builderOf(record: Fields): Builder {
  return {
    name: text(record, "name") ?? "",
    state: text(record, "state") || "unknown",
    systems: texts(record, "systems") ?? [],
    jobs: number(record, "jobs") ?? 0,
    lent: record["lent"] === true,
    said: text(record, "said") ?? null,
  };
}

/** The builders, by name, and none without one. */
function buildersOf(records: readonly Fields[]): Builder[] {
  return records
    .map(builderOf)
    .filter((builder) => builder.name !== "")
    .sort((one, other) => collate(one.name, other.name));
}

/** What the map draws from `heard`, read at `at` (milliseconds since the epoch). */
function nowOf(heard: Heard, at: number): Now {
  const reading = latestReading(heard.balance, at);
  const shares = sharesOf(reading);
  // The cells it draws, and so the only ones that may name a maker.
  const cells = heard.cell.all().filter(drawn);
  const forages = heard.forage === undefined ? undefined : foragesOf(heard.forage);
  const iso = new Date(at).toISOString();
  const now: Now = {
    at: iso,
    cells: cells.map((record) => asPrinted(record, "cell")),
    machines: standsOf(
      heard.machine.all().map((record) => ({
        ...machineOf(record),
        share: shares.get(text(record, "name") ?? "") ?? null,
      })),
    ),
    builders: buildersOf(heard.builder?.all() ?? []),
    balance: balanceOf(reading),
    ties: tiesOf(heard.tie, at),
    fed: fedOf(heard.fed, at),
    made: madeOf(cells, forages),
    forages: (forages ?? [])
      .filter((each) => each.purpose !== "" || each.documents.length > 0)
      .map(({ cell, purpose, documents }) => ({ cell, purpose, documents })),
    networks: networksOf(heard.network),
    looks: looksOf(heard.look, at),
    talks: talksOf(heard.talks),
    waits: waitsOf(heard.unanswered),
    landed: landingsOf(heard.landing, iso),
  };
  // Every field is untyped JSON from the node, and plain keeps its shape.
  return plain(now) as Now;
}

export type { Balance, Fed, Heard, Made, Now, Tie };
export { expiryOf, FED_AHEAD_MS, FED_SHOWN_MS, nowOf };

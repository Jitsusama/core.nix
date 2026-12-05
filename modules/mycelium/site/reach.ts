// Whether the map reaches every cell the node holds, judged from what the
// drawing made of a reading (view.js's model) beside the reading itself.
// Joel found cells the map drew in no network after their audit was
// reported done, so this says each such miss by name: a cell in an
// orchestration, or a receptor, drawn in no network; a network drawn
// with no name but its address, judged by the name the drawing gives it;
// a cell the map holds in no network it draws, or under one whose parents
// it doesn't, which no step-in, fold or find can then reach; a session
// named by nothing but where it runs; and a session drawn in no network
// of the node's and gathered only by its machine, which says nothing of its
// work, where one gathered by its repository is grouped by it. Every
// cell the map holds in a drawn network can be found by its address and
// opened, so holding it there is reaching it.
//
// Opened with `?reach` in its address, the page writes its answer on the
// root element as `data-reach` once it has drawn each reading, for the map's
// build test and `mycelium-map-check` to read. Otherwise it does nothing.

import { oneCopyEach } from "./lineage.ts";
import type { NamedFrom } from "./names.ts";

/**
 * Why a cell fails: of an orchestration or the edge yet in no network, in
 * an unnamed network, held nowhere, named by its place, or a session in
 * no network.
 */
type Why = "alone" | "unnamed network" | "unreachable" | "unnamed" | "ungrouped";

/**
 * One cell the map misses, with whom to tell: the lead of its
 * orchestration, else the cell itself, and nobody for a cell with no name;
 * for a session named by its place or in no network, its starter, else
 * the lead of its orchestration, else nobody, and never the session
 * itself. A machine is never one, since an owner is told on the mesh by
 * address; nor is such a session, since what names and gathers it is the
 * node's booking, so the hour asks its own owner once for them all.
 */
type Failure = {
  readonly cell: string;
  readonly orchestration: string | null;
  readonly owner?: string;
  readonly why: Why;
};

/** The map's answer for one reading. */
type Reach = {
  readonly at: string;
  readonly cells: number;
  readonly count: number;
  readonly failures: readonly Failure[];
};

/** A network as the node prints it, of what this reads. */
type Network = {
  readonly name: string;
  readonly shape: string;
};

/** A cell as the node prints it, of what this reads. */
type Cell = {
  readonly name?: unknown;
  readonly machine?: unknown;
  readonly type?: string;
  readonly networks?: readonly string[];
  readonly since?: unknown;
  readonly started_by?: unknown;
};

/** A reading as site.ts hands it to the drawing. */
type Reading = {
  readonly at: string;
  readonly networks: readonly Network[];
  readonly cells: readonly Cell[];
};

/** A network as the drawing holds it, of what this reads. */
type Hub = {
  readonly key: string;
  readonly name: string;
  readonly within: string | null;
  readonly gathered?: boolean;
  readonly lead?: { readonly address: string } | null;
};

/** A cell as the drawing holds it, of what this reads. */
type Drawn = {
  readonly address: string;
  readonly hub: Hub | null;
  readonly loose?: Hub;
  /** The rung of names.ts's ladder its name came from. */
  readonly named?: NamedFrom;
};

/** What the drawing made of a reading, of what this reads. */
type Model = {
  readonly hubs: ReadonlyMap<string, Hub>;
  readonly byAddress: ReadonlyMap<string, Drawn>;
  /** Who started each cell, by address, where the node says. */
  readonly startedBy?: ReadonlyMap<string, string>;
};

const ORCHESTRATION = "orchestration.";

/** What the key of a group of cells gathered by their machine begins with (names.ts). */
const BY_MACHINE = "#machine";
/** The key of the cells standing alone where the map is laid out by its cells (view.js). */
const ALONE = "#alone";

/** The address an orchestration's network is named for. */
function addressOf(network: string): string {
  return network.slice(ORCHESTRATION.length);
}

/**
 * The orchestration `cell` belongs to, among `orchestrations`: one whose
 * network it hears, else the one its quest's network sits under, as
 * `quest.wcjqsg.85pkb2` sits under wcjqsg's.
 */
function belongsTo(cell: Cell, orchestrations: ReadonlySet<string>): string | null {
  const networks = cell.networks ?? [];
  const heard = networks.find((name) => orchestrations.has(name));
  const above = networks
    .filter((name) => name.startsWith("quest."))
    .flatMap((name) => name.split(".").slice(1))
    .map((address) => `${ORCHESTRATION}${address}`)
    .find((each) => orchestrations.has(each));
  return heard ?? above ?? null;
}

/** Whether the drawing names `hub` by nothing but its network's address. */
function unnamed(hub: Hub): boolean {
  const name = hub.name.trim().toLowerCase();
  return ["", hub.key.toLowerCase(), addressOf(hub.key).toLowerCase()].includes(name);
}

/** Whether `hub` is one `model` draws, under parents it draws too. */
function drawnIn(hub: Hub | undefined, model: Model): boolean {
  const seen = new Set<string>();
  for (let at = hub; at !== undefined; at = at.within ? model.hubs.get(at.within) : undefined) {
    if (seen.has(at.key) || model.hubs.get(at.key) !== at) {
      return false;
    }
    if (!at.within) {
      return true;
    }
    seen.add(at.key);
  }
  return false;
}

/** Why `model` misses `cell`, of an orchestration or none, drawn as `drawn`; null when it doesn't. */
function missed(
  cell: Cell,
  orchestration: string | null,
  drawn: Drawn | undefined,
  model: Model,
): Why | null {
  if (!(drawn && drawnIn(drawn.hub ?? drawn.loose, model))) {
    return "unreachable";
  }
  // Standing alone on a map laid out by its cells is what the cell is,
  // not a place the map failed to find for it.
  const apart = drawn.loose?.key === ALONE;
  const alone = drawn.hub === null && drawn.loose?.gathered === true && !apart;
  if (alone && (orchestration !== null || cell.type === "receptor")) {
    return "alone";
  }
  if (drawn.hub && unnamed(drawn.hub)) {
    return "unnamed network";
  }
  if (cell.type === "session" && drawn.named === "place") {
    return "unnamed";
  }
  // A session gathered with its repository's cells is grouped by its work;
  // only one gathered by the machine it runs on says nothing of it.
  const byMachine = drawn.loose?.key.startsWith(BY_MACHINE) === true;
  return cell.type === "session" && alone && byMachine ? "ungrouped" : null;
}

/** Words of `value`, or nothing where it is blank or not words. */
function words(value: unknown): string | undefined {
  return typeof value === "string" && value !== "" ? value : undefined;
}

/**
 * Whom to tell of `cell` failing for `why`. For a session the map can't
 * name or group: its starter, as the page holds it and else as its record
 * says, else the lead of `orchestration`, and nobody where that is the
 * session itself. For any other: the lead of `orchestration`, else the cell
 * itself.
 */
function ownerOf(
  cell: Cell,
  why: Why,
  orchestration: string | null,
  model: Model,
): string | undefined {
  const address = addressOfCell(cell);
  const lead = orchestration ? model.hubs.get(orchestration)?.lead?.address : undefined;
  if (why === "unnamed" || why === "ungrouped") {
    const held = address === undefined ? undefined : model.startedBy?.get(address);
    return [held, cell.started_by, lead]
      .map(words)
      .find((each) => each !== undefined && each !== address);
  }
  return lead || address;
}

/** The orchestration `drawn` sits in on the map, else the one `cell` belongs to. */
function orchestrationOf(
  cell: Cell,
  drawn: Drawn | undefined,
  orchestrations: ReadonlySet<string>,
): string | null {
  const key = drawn?.hub?.key;
  return key && orchestrations.has(key) ? key : belongsTo(cell, orchestrations);
}

/** The address `cell` is drawn and found by, none when it has no name as words. */
function addressOfCell(cell: Cell): string | undefined {
  return typeof cell.name === "string" && cell.name !== "" ? cell.name : undefined;
}

/** Whether `cell` has no name to be drawn or found by. */
function nameless(cell: Cell): boolean {
  return addressOfCell(cell) === undefined;
}

/**
 * What a failure calls a cell with no name, as words every reader of the
 * answer takes, with the machine that listed it, where it says one.
 */
function namelessOn(cell: Cell): string {
  return typeof cell.machine === "string" && cell.machine !== ""
    ? `a cell with no name on ${cell.machine}`
    : "a cell with no name";
}

/** Each cell of `reading` that `model`, the map drawn of it, misses. */
function reachOf(reading: Reading, model: Model): Reach {
  const orchestrations = new Set(
    reading.networks
      .filter((network) => network.shape === "orchestration")
      .map((network) => network.name),
  );
  // A cell moving between machines can come from both for a while; the
  // drawing holds it once, under its one address, so it's judged once, by
  // the copy the drawing keeps. A cell with no name is one the drawing
  // drops, so it's judged here on its own, and found unreachable, rather
  // than left out by the same rule that lost it.
  const cells = [...oneCopyEach(reading.cells), ...reading.cells.filter(nameless)];
  const failures: Failure[] = [];
  for (const cell of cells) {
    const address = addressOfCell(cell);
    const drawn = address === undefined ? undefined : model.byAddress.get(address);
    const orchestration = orchestrationOf(cell, drawn, orchestrations);
    const why = missed(cell, orchestration, drawn, model);
    if (why !== null) {
      const owner = ownerOf(cell, why, orchestration, model);
      failures.push({
        cell: address ?? namelessOn(cell),
        orchestration: orchestration ? addressOf(orchestration) : null,
        ...(owner ? { owner } : {}),
        why,
      });
    }
  }
  return { at: reading.at, cells: cells.length, count: failures.length, failures };
}

/** Whether the page was opened to say its reach. */
function asked(search: string): boolean {
  return new URLSearchParams(search).has("reach");
}

/** Says each reading's reach on `root`, as the drawing models it. */
function sayReach(root: HTMLElement, events: EventTarget): void {
  events.addEventListener("mycelium:modelled", (event) => {
    const { now, model } = (event as CustomEvent<{ now: Reading; model: Model }>).detail;
    root.dataset["reach"] = JSON.stringify(reachOf(now, model));
  });
}

export type { Failure, Model, Reach, Reading };
export { asked, reachOf, sayReach };

// The shape of a reading: everything the map's whole draw builds its
// shapes and marks from, as one string, so two readings of one shape draw
// the same map and the second is only restyled. Inks and words are left
// out, since a restyle reads those afresh; most readings, one every two
// seconds, move only a few cells' turns and spend.

import type { Point } from "./layout.ts";

/**
 * The steps a waits ring's growth is taken in, in map units: the map is
 * drawn again each time the growth passes the middle of one, so once a
 * step, the first at half a step.
 */
export const SWELL_STEP = 0.5;

/** A network's hub, as far as its shape goes. */
export interface ShapedHub {
  readonly key: string;
  readonly edge?: boolean;
  readonly gathered?: boolean;
  readonly within?: string | null;
  readonly machine?: string | null;
  readonly cells: readonly unknown[];
  readonly shape?: string;
  readonly feeds?: Iterable<unknown>;
  /** How its head stands by the head of the hub it is within: made by it, or talking with it. */
  readonly by?: string | null;
}

/** A cell, as far as its shape goes. */
export interface ShapedCell {
  readonly id: string;
  readonly address: string;
  readonly standing?: string;
  readonly also?: readonly { readonly key: string }[];
  /** What it stands by, as far as how: made by it, split from it, or talking with it. */
  readonly stem?: { readonly by: string } | null;
}

/**
 * A network several cells share, drawn as a knot, and for a network of
 * ties the ties its lines draw, each a pair of addresses.
 */
export interface ShapedKnot {
  readonly key: string;
  readonly shape?: string;
  readonly cells: readonly { readonly id: string }[];
  readonly ties?: readonly (readonly [string, string])[] | null;
}

/** A reading, as far as its shape goes. */
export interface ShapedReading {
  readonly hubs: Iterable<ShapedHub>;
  readonly cells: readonly ShapedCell[];
  readonly shared: readonly ShapedKnot[];
}

/** What the page knows of a reading beyond its records: places, liveness and homes. */
export interface ShapeReads {
  /** Whether a hub is live. */
  readonly live: (hub: ShapedHub) => boolean;
  /** How far a hub's waits ring has swollen, in map units. */
  readonly swollen: (hub: ShapedHub) => number;
  /** The seeds a hub keeps, an ended cell's as null. */
  readonly sown: (key: string) => readonly (string | null)[] | undefined;
  /** Where a cell stands, if it is placed. */
  readonly at: (id: string) => Point | undefined;
  /** The network a cell's mark sits in. */
  readonly home: (cell: ShapedCell) => string;
  /** The network a cell is drawn as belonging to, if any. */
  readonly net: (cell: ShapedCell) => string | undefined;
  /** The cell a cell's node found asking for it, if it names one. */
  readonly found: (cell: ShapedCell) => string | undefined;
  /** The machines drawn, by name. */
  readonly machines: readonly string[];
}

const flag = (on: boolean | undefined): number => (on ? 1 : 0);

/** Two addresses in a fixed order, one for every reading. */
const byText = (one: string, other: string): number => (one < other ? -1 : Number(one > other));

/**
 * The shape of `reading`: each hub's place in the tree and how its head
 * stands by the one above, its cells, liveness, feeds, seeds and how far
 * its waits ring has grown; each cell's home, network, how it stands by
 * another, extra networks and place; each knot's cells and ties; and the
 * machines drawn. Each record is a JSON list, so a name holding a separator can't
 * make two shapes read as one.
 */
export const shapeOf = (reading: ShapedReading, reads: ShapeReads): string => {
  const parts: string[] = [];
  for (const h of reading.hubs) {
    const flags = `${flag(h.edge)}${flag(h.gathered)}${flag(reads.live(h))}`;
    const grown = Math.round(reads.swollen(h) / SWELL_STEP);
    const tree = [h.within || "", h.machine || ""];
    const fed = [...(h.feeds || [])];
    const sown = reads.sown(h.key) || [];
    // How a head stands by another is a line drawn or not: a made line
    // where one made the other, and their talk's own where they talk.
    const by = h.by || "";
    const hub = ["h", h.key, ...tree, by, h.cells.length, flags, h.shape, fed, grown, sown];
    parts.push(JSON.stringify(hub));
  }
  for (const s of reading.cells) {
    const at = reads.at(s.id);
    const where = at ? `${at[0].toFixed(1)},${at[1].toFixed(1)}` : "-";
    const also = (s.also || []).map((h) => h.key);
    const asks = flag(s.standing === "asks");
    const net = reads.net(s) || "";
    const by = s.stem?.by || "";
    // Who its node found asking is a line drawn or not, and moves no
    // cell: a reading that changes that alone still draws whole.
    const found = reads.found(s) || "";
    const cell = ["c", s.id, s.address, reads.home(s), net, by, asks, also, where, found];
    parts.push(JSON.stringify(cell));
  }
  for (const n of reading.shared) {
    // Ties in their own order, never by strength, so a tie growing past
    // another redraws nothing.
    const ties = n.ties?.map((ends) => [...ends].sort(byText).join(" ")).sort(byText) ?? null;
    parts.push(JSON.stringify(["n", n.key, n.shape, n.cells.map((s) => s.id), ties]));
  }
  parts.push(JSON.stringify(["m", reads.machines]));
  return parts.join("\n");
};

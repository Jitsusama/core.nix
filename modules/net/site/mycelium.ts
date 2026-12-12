// What the network page says of the machines mycelium runs on, from the
// mycelium node's cells and machines as its feed tells them, so a
// machine's facts say how many cells run there and link to its place on
// the mycelium map. Nothing here touches the page, so each case is proven
// in node.

import { type Fields, text } from "../../local-sites/kit/records.ts";

/** A machine as mycelium sees it. */
interface Machine {
  readonly name: string;
  /** How many of its cells stand each way, by mycelium's word. */
  readonly cells: ReadonlyMap<string, number>;
}

/** Everything the page reads of mycelium. */
interface Mycelium {
  readonly machines: readonly Machine[];
}

/**
 * Whether a cell runs on a machine: a session or a receptor. A machine is
 * a cell of its own too, and isn't one of those running on it.
 */
const runs = (cell: Fields): boolean => cell["type"] === "session" || cell["type"] === "receptor";

/** How many of `running` stand each way on the machine `name`. */
function standingOn(running: readonly Fields[], name: string): Map<string, number> {
  const standing = new Map<string, number>();
  for (const cell of running) {
    const stands = text(cell, "standing");
    if (text(cell, "machine") === name && stands !== undefined) {
      standing.set(stands, (standing.get(stands) ?? 0) + 1);
    }
  }
  return standing;
}

/** mycelium as the node's `cell` and `machine` records say it, a machine with no name left out. */
function myceliumOf(cells: readonly Fields[], machines: readonly Fields[]): Mycelium {
  const running = cells.filter(runs);
  return {
    machines: machines.flatMap((machine) => {
      const name = text(machine, "name");
      return name === undefined ? [] : [{ name, cells: standingOn(running, name) }];
    }),
  };
}

/** The machine's place on the mycelium map, from the sites' root. */
function homeOf(machine: string): string {
  return `mycelium/#machine=${encodeURIComponent(machine)}`;
}

export type { Machine, Mycelium };
export { homeOf, myceliumOf };

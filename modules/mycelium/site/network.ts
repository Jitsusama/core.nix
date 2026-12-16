// The one network the map is opened on. The launcher opens the page at
// #network=NAME, a network's name as `mycelium networks -o json` gives it,
// and the map is then that network's: fitted to its cells, every other
// cell and tie stepped back, the keys on the cell that stands for it, and
// the outline led by its cells. Here is what the page reads of a network's
// record, the one reader of it, so the node's feed passes those fields and
// no other (network-feed-passes-only-what-the-map-reads); which of a
// network's cells the map draws; and the few words the foot says of it.
// Decided from the reading alone, apart from the page that holds the
// network (site.ts) and the view fitted to it (follow.ts).

import { type Held, text, texts } from "../../local-sites/kit/records.ts";
import { brief, SAID } from "./names.ts";
import type { Web } from "./web.ts";
import { NUMBER } from "./words.ts";

/** A network of the realm, of what the map reads of one. */
interface Network {
  /** Its name, as the mesh names its group: what an address names it by. */
  readonly name: string;
  /** What it is about, on one line, as the node says of every network. */
  readonly title: string;
  /** Its cells by name: a session's address, a machine's or a receptor's name. */
  readonly cells: readonly string[];
  /** The cell that stands for it, where it holds a session. */
  readonly lead: string | null;
}

/** A network as the map holds it: the cells of it the map draws, and where the keys stand. */
interface Holding {
  readonly network: Network;
  /** Its cells that are marks on the map, in the order the node lists them. */
  readonly own: ReadonlySet<string>;
  /** Its lead, where that is one of those; else no cell. */
  readonly lead: string | null;
}

/** The networks a watch holds, or none at all until the node has said them. */
function networksOf(held: Held | undefined): Network[] | null {
  if (held === undefined) {
    return null;
  }
  return held.all().flatMap((record) => {
    const name = text(record, "name");
    const network = {
      title: text(record, "title") ?? "",
      cells: texts(record, "cells") ?? [],
      lead: text(record, "lead") ?? null,
    };
    return name === undefined ? [] : [{ name, ...network }];
  });
}

/**
 * What the map holds of the network named `name`, or nothing where the
 * node tells of none by that name. A network's cells are sessions,
 * machines and receptors; the map draws no machine, so only those of them
 * that are a cell's mark are its own here, and its lead is where the keys
 * stand only if it is one of them.
 */
function holdingOf(
  networks: readonly Network[] | null | undefined,
  name: string | null,
  web: Pick<Web, "marks">,
): Holding | undefined {
  const network = networks?.find((each) => each.name === name);
  if (network === undefined) {
    return undefined;
  }
  const drawn = (cell: string): boolean => (web.marks.get(cell)?.cell ?? null) !== null;
  const own = new Set(network.cells.filter(drawn));
  const { lead } = network;
  return { network, own, lead: lead !== null && own.has(lead) ? lead : null };
}

/**
 * The cells every other steps back from while `holding` is held: its own,
 * and none where no network is held or the map draws none of its cells, as
 * of the machines' own network, since a map all stepped back shows nothing.
 */
function ownOf(holding: Holding | undefined): ReadonlySet<string> | null {
  return holding === undefined || holding.own.size === 0 ? null : holding.own;
}

/**
 * What the foot says of a network held, in the place of how many pairs
 * talk: how many of the cells drawn are on it, and its title, cut at a
 * word's end as a name at rest is, or its name where it says no title.
 * Nothing with none held.
 */
function networkWords(holding: Holding | undefined): string {
  if (holding === undefined) {
    return "";
  }
  const { title, name } = holding.network;
  return `${NUMBER.format(holding.own.size)} on ${brief(title || name, SAID.rest)}`;
}

/** What the foot says of a name the node tells no network by. */
function unknownWords(name: string): string {
  return `No network is named ${brief(name, SAID.rest)}.`;
}

/**
 * What the foot says while the page waits on the network `name` and the
 * node, having said its networks, tells none by it. Nothing while it tells
 * of one, with none named, or before it has said them, when one may yet
 * be told.
 */
function untoldWords(
  networks: readonly Network[] | null | undefined,
  name: string | null,
): string | undefined {
  const told = networks ?? null;
  const stands = told === null || name === null || told.some((each) => each.name === name);
  return stands ? undefined : unknownWords(name);
}

/** What the foot says as the network is let go, which a screen reader hears. */
const NETWORK_LET_GO = "Every network shown.";

export type { Holding, Network };
export { holdingOf, NETWORK_LET_GO, networksOf, networkWords, ownOf, unknownWords, untoldWords };

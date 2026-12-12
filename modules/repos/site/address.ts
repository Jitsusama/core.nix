// Where Code's address points, both ways: what a link or a reload opens, and
// what the address says once something is opened or shut, so the two always
// agree. A repository is home at #repo=<owner/name> and a tree at
// #tree=<its path>, as the sites' homes say; with nothing open the address is
// bare, and the page is at rest. Where another site is home to a thing is
// homes.ts's.

import { type Grove, treeAddress } from "./model.ts";
import { AT_REST, idOf, listedOf, partsOf } from "./outline.ts";

/** Where an address lands: a repository, or a tree inside one. */
type Landing =
  | { readonly kind: "repository"; readonly key: string }
  | { readonly kind: "tree"; readonly key: string; readonly path: string };

// Only the first = parts the kind from its value, since a folder may hold one too.
const SAID = /^#(?<kind>[^=]*)=(?<raw>.*)$/su;

/** Where `hash` lands in `grove`, or nowhere when it names nothing there. */
function landing(hash: string, grove: Grove): Landing | undefined {
  const [, kind, raw] = SAID.exec(hash) ?? [];
  const said = decoded(raw);
  if (said === undefined) {
    return undefined;
  }
  if (kind === "repo") {
    // Said again as the page says it, so an address typed with a bare slash lands too.
    const address = `#repo=${encodeURIComponent(said)}`;
    const found = grove.repositories.find((each) => each.address === address);
    return found === undefined ? undefined : { kind: "repository", key: found.key };
  }
  if (kind !== "tree") {
    return undefined;
  }
  const holder = grove.repositories.find((each) => each.trees.some((tree) => tree.path === said));
  return holder === undefined ? undefined : { kind: "tree", key: holder.key, path: said };
}

/** `raw` decoded, or nothing for an escape that's broken, which names nowhere. */
function decoded(raw: string | undefined): string | undefined {
  try {
    return raw === undefined ? undefined : decodeURIComponent(raw);
  } catch {
    return undefined;
  }
}

/** What the outline holds open: the rows opened in place, and the folds opened. */
interface Opened {
  /** The rows opened, the outermost first, each holding the next. */
  readonly path: readonly string[];
  readonly unfolded: ReadonlySet<string>;
}

/** Nothing opened: the page at rest. */
const SHUT: Opened = { path: [], unfolded: new Set() };

/**
 * What landing `at` opens in `grove` at `now`: the repository, and the tree in it when one is
 * named, with the fold of those at rest opened when the repository is among them, so what the
 * address names is seen. A tree on the open path is listed whatever its season folds.
 */
function opening(at: Landing, grove: Grove, now: number): Opened {
  const repository = idOf("repository", at.key);
  const rests = listedOf(grove, now).resting.some((each) => each.key === at.key);
  return {
    path: at.kind === "tree" ? [repository, idOf("tree", at.path)] : [repository],
    unfolded: new Set(rests ? [AT_REST] : []),
  };
}

/**
 * The address of what's open along `path` in `grove`: the innermost tree on it, else the
 * repository, since those are what an address can name; bare when nothing is open.
 */
function addressed(path: readonly string[], grove: Grove): string {
  for (const id of path.toReversed()) {
    const [kind, named] = partsOf(id);
    if (kind === "tree" && named !== undefined) {
      return treeAddress(named);
    }
    const repository =
      kind === "repository" ? grove.repositories.find((each) => each.key === named) : undefined;
    if (repository !== undefined) {
      return repository.address;
    }
  }
  return "";
}

/** What the page draws now that a reload's room depends on. */
interface Drawn extends Opened {
  readonly query: string;
}

/**
 * Whether a reload at `hash` won't draw the outline as it's drawn now, so it keeps no room: a
 * name is being found, or what's open isn't just what the address opens again, as a cell
 * opened inside a tree, a fold opened by hand or a repository opened under an address that
 * names another.
 */
function forgotten(hash: string, grove: Grove | undefined, drawn: Drawn, now: number): boolean {
  if (drawn.query.trim() !== "") {
    return true;
  }
  const said = grove === undefined ? undefined : landing(hash, grove);
  const again = said === undefined || grove === undefined ? SHUT : opening(said, grove, now);
  const samePath =
    again.path.length === drawn.path.length &&
    again.path.every((each, at) => each === drawn.path[at]);
  const sameFolds =
    again.unfolded.size === drawn.unfolded.size &&
    [...again.unfolded].every((each) => drawn.unfolded.has(each));
  return !(samePath && sameFolds);
}

export { addressed, type Drawn, forgotten, type Landing, landing, type Opened, opening };

// Where the map's address points, both ways: what a link or a reload opens,
// and what the address says once a cell is opened or shut, so the two
// always agree. A cell is home at #cell=<its address>, as the sites' homes
// say, and a cell's whole link, mycelium:cell/<ADDRESS>@<machine>, lands as
// its address alone. The map draws no machine and no builder, so
// #machine=<name> and #builder=<name>, which other pages link, land on that
// one's row in the outline, as #balance and #spend land on those rows. A
// network is no place on the page: #network=<its name>, which the launcher
// opens the map at, lands as that network held (network.ts), and stays in
// the address while it is, a cell opened taking its place until it is
// shut. And what the page has said or landed of its address so far
// (`Address`), so a reading that changes nothing lands nowhere twice.

import { addressIn } from "../../local-sites/kit/cell.ts";
import type { Now } from "./model.ts";
import { cellAddress } from "./opened.ts";
import { BALANCE, SPEND } from "./outline.ts";

/** Where an address lands: a cell on the map, a row of the outline, or a network held. */
type Landing =
  | { readonly kind: "cell"; readonly id: string }
  | { readonly kind: "row"; readonly id: string }
  | { readonly kind: "network"; readonly name: string };

// Only the first = parts the kind from its value, since a name may hold one too.
const SAID = /^#(?<kind>[^=]*)=(?<raw>.*)$/su;

/** `raw` decoded, or nothing for an escape that's broken, which names nowhere. */
function decoded(raw: string | undefined): string | undefined {
  try {
    return raw === undefined ? undefined : decodeURIComponent(raw);
  } catch {
    return undefined;
  }
}

/** Where `hash` lands, or nowhere when it names nothing the page is home to. */
function landing(hash: string): Landing | undefined {
  if (hash === `#${BALANCE}` || hash === `#${SPEND}`) {
    return { kind: "row", id: hash.slice(1) };
  }
  const [, kind, raw] = SAID.exec(hash) ?? [];
  const said = decoded(raw);
  if (said === undefined || said === "") {
    return undefined;
  }
  if (kind === "cell") {
    // A receptor's name is no session's address, and lands as it is written.
    return { kind: "cell", id: addressIn(said) ?? said };
  }
  if (kind === "network") {
    return { kind: "network", name: said };
  }
  if (kind === "machine") {
    return { kind: "row", id: `m:${said}` };
  }
  return kind === "builder" ? { kind: "row", id: `b:${said}` } : undefined;
}

/** What a landing is held against: the marks the web holds, and the reading it was made of. */
interface Told {
  readonly marks: { has: (id: string) => boolean };
  readonly now: Pick<Now, "machines" | "builders" | "networks">;
}

/**
 * Whether the node has told of what `at` lands on, so the page can open
 * it: a cell once the web holds its mark, and a machine's or a builder's
 * row once the reading names it. The builders are watched apart from the
 * cells and answer a reading later, so a link followed as the page loads
 * waits for its row as it does for its cell. The balance and what was
 * spent have a row whatever the node says. A network lands once the node
 * has said its networks, whether or not one is named so: one that names
 * none is said to, and waits for nothing.
 */
function told(at: Landing, { marks, now }: Told): boolean {
  if (at.kind === "cell") {
    return marks.has(at.id);
  }
  if (at.kind === "network") {
    return (now.networks ?? null) !== null;
  }
  const name = at.id.slice(2);
  if (at.id.startsWith("m:")) {
    return now.machines.some((machine) => machine["name"] === name);
  }
  return !at.id.startsWith("b:") || now.builders.some((builder) => builder.name === name);
}

/**
 * The address of the cell `open`; with none open, of the `network` held;
 * and the bare page with neither.
 */
function addressed(open: string | null, network: string | null = null): string {
  if (open !== null) {
    return cellAddress(open);
  }
  return network === null ? "" : `#network=${encodeURIComponent(network)}`;
}

/** The page's address as it stands: what was last said in it, or landed from it. */
class Address {
  #landed = "";

  /**
   * Says what is `open` in the address, or else the `network` held, so a link or a reload
   * opens it again; bare at rest.
   */
  says(open: string | null, network: string | null = null): void {
    const address = addressed(open, network);
    if (location.hash !== address) {
      history.replaceState(
        null,
        "",
        address === "" ? location.pathname + location.search : address,
      );
    }
    this.#landed = address;
  }

  /**
   * Where the address lands that it hasn't landed yet, or nowhere. A cell,
   * a machine or a builder the node hasn't told of yet, by what is `held`
   * of it, is landed on once it comes, so a link followed as the page
   * loads still lands.
   */
  lands(held: Told): Landing | undefined {
    if (location.hash === this.#landed) {
      return undefined;
    }
    const at = landing(location.hash);
    if (at !== undefined && !told(at, held)) {
      return undefined;
    }
    this.#landed = location.hash;
    return at;
  }
}

export type { Landing, Told };
export { Address, addressed, landing, told };

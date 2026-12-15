// How the reader arrives, and what waits for the house: the address landed
// on, once, its device opened or what the foot says of it; the address
// following what is open; and, while net tells no house, the cursor's row
// and an address not yet landed on, each kept until the house is told or
// the reader's own act says they have moved on. What an address names and
// what landing on it opens are where.ts's, proven in node; this is the
// part that touches the page.

import { acted } from "../../local-sites/kit/pressed.ts";
import type { Walk } from "../../local-sites/kit/walk.ts";
import type { Network } from "./model.ts";
import type { House } from "./storeys.ts";
import { addressed, type Landing, landingOn } from "./where.ts";

/** What the page hands its arrival: its walk, and what only the page knows. */
interface Arriving {
  readonly walk: Walk;
  /** The network and its house as last read, or neither until net has told every kind. */
  readonly read: () => { readonly network: Network; readonly house: House } | undefined;
  /** Lets go of a name being found, where one is, so what an address opens is seen. */
  readonly leaveFind: () => void;
  /** Says the foot again, which says what the last landing had to say. */
  readonly say: () => void;
}

/** One page's arrival: where its address landed, and what waits for the house. */
class Arrival {
  readonly #page: Arriving;
  // The address last landed on, whether or not it named a device that was there: each is
  // tried once, so a device that turns up later never opens under a reader who didn't ask.
  #landed = "";
  // What the last landing had to say, for the foot, until the reader moves.
  #note = "";
  // The row the reader put the cursor on, kept while no house is told and the walk has no such
  // row to stand on: it goes back there with the house, unless the reader moved on meanwhile.
  #waits: string | null = null;

  /** The arrival of `page`, which hears its address change and the reader's own act. */
  constructor(page: Arriving) {
    this.#page = page;
    // A link followed while the page is open, as the launcher's and the map's are, lands too,
    // and is the reader asking, so an address tried before is tried again.
    globalThis.addEventListener("hashchange", () => {
      this.#landed = "";
      this.land();
    });
    acted(() => this.#moveOn());
  }

  /** Whether the mesh has told the house: a storey, which only a Wi-Fi point of eero's makes. */
  get housed(): boolean {
    return (this.#page.read()?.house.storeys.length ?? 0) > 0;
  }

  /**
   * What the last landing has to say at the foot. Nothing while no house is told: no device
   * is known to be there or not then, so none is said not to be, until the house is told and
   * it is so still.
   */
  get says(): string {
    return this.housed ? this.#note : "";
  }

  /** Keeps the cursor's row while no house is told, and puts the cursor back on it after. */
  keepCursor(): void {
    const { walk } = this.#page;
    if (!this.housed) {
      this.#waits ??= walk.put ? walk.cursor : null;
    } else if (this.#waits !== null) {
      walk.putOn(this.#waits);
      this.#waits = null;
    }
  }

  /** Gives up the row the cursor waits to go back to: the reader has put it elsewhere. */
  cursorMoved(): void {
    this.#waits = null;
  }

  /**
   * The reader's own key or press: they have moved on. The row their cursor waits to go back
   * to is theirs no more, an address still waiting for the house is spent, so the house, told,
   * opens nothing under them, and what the last landing said is put away: it answered where
   * they came from, not where they are going.
   */
  #moveOn(): void {
    this.#waits = null;
    if (this.#page.read() !== undefined && this.#lands() === undefined) {
      this.#landed = location.hash;
    }
    this.#say("");
  }

  /** What landing on the address does as the house stands, or nothing while that can't be known. */
  #lands(): Landing | undefined {
    const read = this.#page.read();
    return read === undefined ? undefined : landingOn(location.hash, read.network, read.house);
  }

  /** Says `words` at the foot as what the last landing had to say, or takes them away. */
  #say(words: string): void {
    if (words !== this.#note) {
      this.#note = words;
      this.#page.say();
    }
  }

  /**
   * Opens the rows `opens`, the cursor on the innermost of them, where it stays: asked for,
   * as a link followed is, it is where the reader is, so no other row waits for the cursor.
   */
  openTo(opens: readonly string[] | undefined): void {
    const named = opens?.at(-1);
    if (opens === undefined || named === undefined) {
      return;
    }
    const { walk } = this.#page;
    this.#waits = null;
    walk.path = opens;
    walk.putOn(named);
    walk.redraw({ arriving: false, scroll: true });
  }

  /**
   * Opens the device the address names: its storey, and the device inside it, a name being
   * found let go of so it is seen. An address naming a device that isn't there now says so at
   * the foot and is not tried again: net tells only the devices heard now, so a link to one
   * that is off is the ordinary case. What it said is weighed again at each drawing, and goes
   * once it isn't so, the device still not opened. Nothing is landed on while that can't be
   * known, before the mesh has told the house (where.ts): the address waits, for the house or
   * for the reader's own act, whichever is first.
   */
  land(): void {
    const lands = this.#lands();
    if (lands === undefined) {
      return;
    }
    if (location.hash === this.#landed) {
      if (this.#note !== "") {
        this.#say(lands.says);
      }
      return;
    }
    this.#landed = location.hash;
    this.#say(lands.says);
    if (lands.opens !== undefined) {
      this.#page.leaveFind();
      this.openTo(lands.opens);
    }
  }

  /** Says the device that's open in the address, so a reload or a link opens it again. */
  follows(): void {
    const read = this.#page.read();
    if (read === undefined) {
      return;
    }
    const address = addressed(this.#page.walk.path, read.network);
    if (location.hash !== address) {
      history.replaceState(
        null,
        "",
        address === "" ? location.pathname + location.search : address,
      );
      this.#landed = address;
    }
  }
}

export { Arrival };

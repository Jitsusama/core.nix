// What a press on a value does: where the sites' server lets this page
// act, it asks net's daemon for the act its row keeps, as the launcher's
// row asks it (../../local-sites/src/house.rs); elsewhere it copies the
// line, as the page always did. The page finds where it may act as every
// live page does (the kit's acting.ts), so one opened under another name
// goes to the acting name once and one whose browser isn't proven has it
// proven.
//
// An unlock opens the door, so it is asked only at a second press of the
// same value within ARMED_MS, as the launcher asks it of a person first;
// the first press says so. The server refuses an unlock a page didn't mark
// sure, and net refuses one any program but the person's own asks, so a
// slip here opens nothing. What became of an act is said at the foot in
// net's own words where it refused. Nothing here touches the page, so
// every case is proven in node.

import type { House as Act, Outcome } from "../../local-sites/kit/act.ts";
import { isObject } from "../../local-sites/kit/records.ts";

/** The act a feed's server names for one on the house. */
const HOME = "home";

/** How long a first press of an act asked twice waits for its second. */
const ARMED_MS = 5000;

/** What the page says while its browser is being proven, once it is, and where it wasn't. */
const PROVING =
  "Proving this browser is yours, so the page can act: allow the link it asks to open.";
const PROVEN = "This browser is proven as yours. A press on a value asks net to set it now.";
const UNPROVEN =
  "This browser isn't proven as yours, so a press copies its line. Open the page again to prove it.";

/** A press on a value as the page drew it: its row, its ask, and whether it's asked twice. */
interface Press {
  readonly id: string;
  readonly ask: Act | undefined;
  readonly twice: boolean;
}

/** What a press comes to: an ask of net, a first press waiting on its second, or a line copied. */
type Pressed = "ask" | "armed" | "copy";

/** What a press asks, read back from the `data-ask` its row was drawn with, or none. */
function askOf(written: string | undefined): Act | undefined {
  if (written === undefined) {
    return undefined;
  }
  let read: unknown;
  try {
    read = JSON.parse(written);
  } catch {
    return undefined;
  }
  if (!isObject(read) || typeof read["device"] !== "string") {
    return undefined;
  }
  const words = (...fields: readonly string[]) =>
    fields.every((field) => typeof read[field] === "string");
  switch (read["do"]) {
    case "set":
      return words("control", "to") ? (read as unknown as Act) : undefined;
    case "press":
      return words("key") ? (read as unknown as Act) : undefined;
    case "open":
    case "close":
      return words("app") ? (read as unknown as Act) : undefined;
    default:
      return undefined;
  }
}

/** Whether this page may act, and which press of an act asked twice waits on its second. */
class Acting {
  #acts: ReadonlySet<string> = new Set();
  #waits: { readonly id: string; readonly until: number } | null = null;

  /** The acts the server says this page may ask now. */
  heard(acts: ReadonlySet<string>): void {
    this.#acts = acts;
  }

  /** Whether a press on a value asks net, rather than copying its line. */
  get may(): boolean {
    return this.#acts.has(HOME);
  }

  /**
   * What `press` at `now` comes to: a value with no ask, or any press while the page may not
   * act, copies its line; one asked twice asks only as the second press of the same value
   * inside ARMED_MS of the first, a first waiting; any other press lets a waiting one go.
   */
  pressed(press: Press, now: number): Pressed {
    const waits = this.#waits;
    this.#waits = null;
    if (!this.may || press.ask === undefined) {
      return "copy";
    }
    if (!press.twice) {
      return "ask";
    }
    if (waits !== null && waits.id === press.id && now <= waits.until) {
      return "ask";
    }
    this.#waits = { id: press.id, until: now + ARMED_MS };
    return "armed";
  }
}

/**
 * `ask` marked sure, as an act asked twice is sent at its second press: the server refuses an
 * unlock unmarked, so the mark is the page's word that the person pressed it twice.
 */
function sureOf(ask: Act): Act {
  return ask.do === "set" ? { ...ask, sure: true } : ask;
}

/**
 * What an act does, in a few words for the foot: a lock locked or unlocked, a control set to a
 * value, a key pressed, or an app opened or closed, on the device named `device`, the value as
 * its row names it, `value`.
 */
function doing(ask: Act, device: string, value: string): string {
  switch (ask.do) {
    case "set":
      if (ask.control === "bolt") {
        return `${ask.to === "unlocked" ? "unlock" : "lock"} ${device}`;
      }
      return `set ${device}'s ${ask.control} to ${value}`;
    case "press":
      return `press ${value} on ${device}`;
    default:
      return `${ask.do} ${value} on ${device}`;
  }
}

/** What the foot says while net is asked, which may take many seconds. */
function askingWords(ask: Act, device: string, value: string): string {
  return `Asking net to ${doing(ask, device, value)}.`;
}

/** What a first press of an act asked twice says: what the second does, and why it's asked. */
function armedWords(ask: Act, device: string, value: string): string {
  return `Press it again to ${doing(ask, device, value)}; that opens the door.`;
}

/**
 * What the foot says of an act done, or, of one refused, net's or the server's own words; or, of
 * an unlock refused until the browser is proven anew, what to do, since the page proves it.
 */
function doneWords(outcome: Outcome, ask: Act, device: string, value: string): string {
  if (!outcome.acted && outcome.reprove === true) {
    return (
      `To ${doing(ask, device, value)}, this browser is proven again first: once the tab that ` +
      `opens says so, press ${value} twice more.`
    );
  }
  if (!outcome.acted) {
    return outcome.why;
  }
  const done = doing(ask, device, value);
  return `${done.charAt(0).toUpperCase()}${done.slice(1)}: done.`;
}

export type { Press, Pressed };
export {
  ARMED_MS,
  Acting,
  armedWords,
  askingWords,
  askOf,
  doing,
  doneWords,
  HOME,
  PROVEN,
  PROVING,
  sureOf,
  UNPROVEN,
};

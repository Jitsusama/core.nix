// What he does to a session from the map: a press on one of an opened
// cell's acts (rows.ts draws them, opened.ts says which) asked of the node's
// feed through the sites' server, which writes the steer itself, as from
// him (modules/local-sites/src/act.rs), and what became of it said at the
// foot, where the page answers every key.
//
// The server lets only a page it served under its acting name act, so one
// opened under another name is told where that is at its hello and goes
// there once, the same path and the same cell: every older link to the map
// still acts. It goes once a load. The address it goes to says it moved,
// and a page that moved follows no second word to move, so no two servers
// can pass it back and forth; it stays, and draws no act it would be
// refused.
//
// What ends a session's turn, or the session, is asked at a second press
// of its key, as the launcher asks it; the first says so. What refuses an
// act is said in the refuser's own words, whole.

import { act, type Offered, type Outcome, offered } from "../../local-sites/kit/act.ts";
import type { Reaching } from "../../local-sites/kit/feed.ts";
import { type ActName, allow } from "./acts.ts";

/** The feed whose daemon steers a session: the node's. */
const FEED = "node";

/** How long a first press of an act asked twice waits for its second. */
const ARMED_MS = 5000;

/** What the address of a page that moved to the acting name says, so it moves no more. */
const MOVED = "moved";

/** What the page says of each act done. */
const DONE: Readonly<Record<ActName, string>> = {
  pause: "Paused",
  resume: "Resumed",
  park: "Parked",
  wake: "Woken",
  stop: "Stopped",
  close: "Closed",
};

/** A press on an act as the page drew it: the act, whom it is for, its key and word. */
interface Press {
  readonly act: ActName;
  readonly address: string;
  readonly key: string;
  readonly words: string;
  readonly twice: boolean;
}

/**
 * Where the page at `here` goes to act, told the origin `acting` that may:
 * the same path, query and fragment there, marked as moved; or null where
 * it stays, which is where it was told none, is there already, has moved
 * once this load, or was told something that is no web origin.
 */
function movedTo(here: string, acting: string | null): string | null {
  if (acting === null || !URL.canParse(acting)) {
    return null;
  }
  const to = new URL(acting);
  const at = new URL(here);
  const web = to.protocol === "http:" || to.protocol === "https:";
  if (!web || to.origin === at.origin || at.searchParams.has(MOVED)) {
    return null;
  }
  at.searchParams.set(MOVED, "");
  return `${to.origin}${at.pathname}${at.search}${at.hash}`;
}

/** What the page says of an act done, or, of one refused, the refuser's own words. */
function saidOf(name: ActName, outcome: Outcome): string {
  if (!outcome.acted) {
    return outcome.why;
  }
  return outcome.machine === null ? `${DONE[name]}.` : `${DONE[name]} on ${outcome.machine}.`;
}

/** What a first press of an act asked twice says. */
function armedWords(press: Press): string {
  return `Press ${press.key} again to ${press.words.toLowerCase()} it.`;
}

/** The presses of acts asked twice: which one waits on its second, and until when. */
class Armed {
  #waits: { readonly act: ActName; readonly address: string; readonly until: number } | null = null;

  /**
   * Whether `press` at `now` is asked of the node: at once where it is
   * asked once, and where it is asked twice only as the second press of
   * the same act for the same session inside ARMED_MS of the first. Any
   * other press lets a waiting one go.
   */
  asks(press: Press, now: number): boolean {
    const waits = this.#waits;
    this.#waits = null;
    if (!press.twice) {
      return true;
    }
    const second =
      waits !== null &&
      waits.act === press.act &&
      waits.address === press.address &&
      now <= waits.until;
    if (!second) {
      this.#waits = { act: press.act, address: press.address, until: now + ARMED_MS };
    }
    return second;
  }
}

/** Whether `name` is an act the page knows. */
function isAct(name: string | undefined): name is ActName {
  return name !== undefined && Object.hasOwn(DONE, name);
}

/** The press `button` is, where the page drew it as one of an opened cell's acts. */
function pressOf(button: HTMLElement): Press | null {
  const { act: name, for: address, way: key } = button.dataset;
  if (!isAct(name) || address === undefined) {
    return null;
  }
  return {
    act: name,
    address,
    key: key ?? "",
    words: (button.firstChild?.textContent ?? name).trim(),
    twice: button.dataset["twice"] !== undefined,
  };
}

/** What the page lends its acts: where they are pressed, where it says, and how it goes. */
interface Parts {
  /** The page's root, where every press on an act is heard. */
  readonly root: HTMLElement;
  /** Draws the page again, once what it may ask is known. */
  readonly redraw: () => void;
  /** Says `words` at the foot. */
  readonly say: (words: string) => void;
  /** The page's address, and a way to go to another in its place. */
  readonly here: () => string;
  readonly go: (to: string) => void;
  /** The time now, in milliseconds. */
  readonly now: () => number;
}

/**
 * Hears the presses on an opened cell's acts anywhere in the page, having
 * asked the server what this page may ask: it goes where it may act, once,
 * or stays and draws the acts it may ask, or none.
 */
function hearActs(parts: Parts, reaching: Reaching = {}): void {
  let may: ReadonlySet<string> = new Set();
  const armed = new Armed();
  offered(
    FEED,
    (heard: Offered) => {
      const to = movedTo(parts.here(), heard.acting);
      if (to !== null) {
        parts.go(to);
        return;
      }
      may = new Set(heard.acts);
      allow(may);
      parts.redraw();
    },
    reaching,
  );
  parts.root.addEventListener("click", (event) => {
    const button =
      event.target instanceof Element
        ? event.target.closest<HTMLElement>("button[data-act]")
        : null;
    const press = button === null ? null : pressOf(button);
    if (press === null || !may.has(press.act)) {
      return;
    }
    if (!armed.asks(press, parts.now())) {
      parts.say(armedWords(press));
      return;
    }
    parts.say("");
    act(
      FEED,
      { act: press.act, address: press.address },
      (outcome) => parts.say(saidOf(press.act, outcome)),
      reaching,
    );
  });
}

export type { Parts, Press };
export { ARMED_MS, Armed, armedWords, hearActs, movedTo, saidOf };

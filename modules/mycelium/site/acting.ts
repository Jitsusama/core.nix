// What he does to a session from the map: a press on one of an opened
// cell's acts (rows.ts draws them, opened.ts says which) asked of the node's
// feed through the sites' server, which writes the steer itself, as from
// him (modules/local-sites/src/act.rs), and what became of it said at the
// foot, where the page answers every key.
//
// The server lets only a page it served under its acting name act, in a
// browser proven as his, so the map finds where it may act as every live
// page does (modules/local-sites/kit/acting.ts): one opened under another
// name goes there once, to the same cell, and one whose browser isn't
// proven has it proven and draws the acts once it is told them.
//
// What ends a session's turn, or the session, is asked at a second press
// of its key, as the launcher asks it; the first says so. A press on Talk
// asks nothing yet: it opens the line his words are typed on (talking.ts),
// whose Return says them here. What refuses an act is said in the
// refuser's own words, whole.
//
// A cell that asks him is answered here too, by a pick of a choice it
// offers, pressed twice: the first press says which choice it is, and
// where the question says more than the line the map shows, that the
// launcher has it whole. The server hands a talk and a pick to the
// launcher's daemon (modules/agents), which says a talk as a page's,
// finds an answer's want and refuses a pick that bids on a change. His
// own words are no pick: an answer in them is given in the launcher.

import { act, type Outcome, type Picked } from "../../local-sites/kit/act.ts";
import { seekActs } from "../../local-sites/kit/acting.ts";
import type { Reaching } from "../../local-sites/kit/feed.ts";
import { type ActName, allow, type Pick } from "./acts.ts";

/** The feed whose daemon steers a session: the node's. */
const FEED = "node";

/** How long a first press of an act asked twice waits for its second. */
const ARMED_MS = 5000;

/** What the page says while its browser is being proven, once it is, and where it wasn't. */
const PROVING =
  "Proving this browser is yours, so the map can act: allow the link it asks to open.";
const PROVEN = "This browser is proven as yours. The map acts from here now.";
const UNPROVEN =
  "This browser isn't proven as yours, so the map only shows. Open the map again to prove it.";

/** What the page says of each act done. */
const DONE: Readonly<Record<ActName, string>> = {
  talk: "Said",
  pause: "Paused",
  resume: "Resumed",
  park: "Parked",
  wake: "Woken",
  stop: "Stopped",
  close: "Closed",
  answer: "Answered",
};

/** What the page says of an answer no session heard yet: it is kept, and given when one asks. */
const KEPT = "Answer kept: nothing hears its session now, and it is given it when it asks again.";

/** A choice's label that ends its own sentence, so the page adds no stop to it. */
const STOP = /[.!?]$/u;

/** What a first press of an answer adds where the question says more than the map's line. */
const MORE = " The launcher has its question whole.";

/** A press on an act as the page drew it: the act, whom it is for, its key and word. */
interface Press {
  readonly act: ActName;
  readonly address: string;
  readonly key: string;
  readonly words: string;
  readonly twice: boolean;
  /** Of an answer: the choice it picks, by what the cell calls it, whole. */
  readonly picks?: Pick;
}

/** What the page says of an act done, or, of one refused, the refuser's own words. */
function saidOf(name: ActName, outcome: Outcome): string {
  if (!outcome.acted) {
    return outcome.why;
  }
  if (outcome.kept === true) {
    return KEPT;
  }
  return outcome.machine === null ? `${DONE[name]}.` : `${DONE[name]} on ${outcome.machine}.`;
}

/** What a first press of an act asked twice says: of an answer, the choice it would pick. */
function armedWords(press: Press): string {
  if (press.picks === undefined) {
    return `Press ${press.key} again to ${press.words.toLowerCase()} it.`;
  }
  const { label, more } = press.picks;
  return `Press ${press.key} again to answer: ${label}${STOP.test(label) ? "" : "."}${more ? MORE : ""}`;
}

/** The presses of acts asked twice: which one waits on its second, and until when. */
class Armed {
  #waits: { readonly press: Press; readonly until: number } | null = null;

  /**
   * Whether `press` at `now` is asked of the node: at once where it is
   * asked once, and where it is asked twice only as the second press of
   * the same act for the same session, and of an answer the same choice
   * of the same want, inside ARMED_MS of the first. Any other press lets
   * a waiting one go.
   */
  asks(press: Press, now: number): boolean {
    const waits = this.#waits;
    this.#waits = null;
    if (!press.twice) {
      return true;
    }
    const second = waits !== null && same(waits.press, press) && now <= waits.until;
    if (!second) {
      this.#waits = { press, until: now + ARMED_MS };
    }
    return second;
  }
}

/** Whether `one` and `other` ask the same thing: an answer, the same choice of the same want. */
function same(one: Press, other: Press): boolean {
  return (
    one.act === other.act &&
    one.address === other.address &&
    one.picks?.want === other.picks?.want &&
    one.picks?.value === other.picks?.value
  );
}

/** What the answer `button` is picks, where the page drew it whole. */
function picksOf(button: HTMLElement): Pick | null {
  const { want, value, raised, more } = button.dataset;
  if (want === undefined || value === undefined) {
    return null;
  }
  return {
    want,
    value,
    label: button.title,
    raised: raised === undefined ? null : Number(raised),
    more: more !== undefined,
  };
}

/** Whether `name` is an act the page knows. */
function isAct(name: string | undefined): name is ActName {
  return name !== undefined && Object.hasOwn(DONE, name);
}

/** The press `button` is, where the page drew it as one of an opened cell's acts. */
function pressOf(button: HTMLElement): Press | null {
  const { act: name, for: address, way: key } = button.dataset;
  const picks = name === "answer" ? picksOf(button) : undefined;
  if (!isAct(name) || address === undefined || picks === null) {
    return null;
  }
  return {
    act: name,
    address,
    key: key ?? "",
    words: (button.firstChild?.textContent ?? name).trim(),
    twice: button.dataset["twice"] !== undefined,
    ...(picks === undefined ? {} : { picks }),
  };
}

/** What an ask says of the choice `press` picks, where it is an answer. */
function asked(press: Press): { readonly picks?: Picked } {
  if (press.picks === undefined) {
    return {};
  }
  const { want, raised, value } = press.picks;
  return { picks: { want, raised, value } };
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
  /** Follows `link` as a press on it would, the page staying where it is. */
  readonly follow: (link: string) => void;
  /** Opens the line his words to the session at `address` are typed on. */
  readonly talk: (address: string) => void;
  /** The time now, in milliseconds. */
  readonly now: () => number;
}

/**
 * Hears the presses on an opened cell's acts anywhere in the page, having
 * asked the server what this page may ask: it goes where it may act, once,
 * or stays and draws the acts it may ask, or none; and where only its
 * browser bars it, has that proven, once, and asks again.
 */
function hearActs(parts: Parts, reaching: Reaching = {}): void {
  let may: ReadonlySet<string> = new Set();
  const armed = new Armed();
  const heard = (acts: ReadonlySet<string>): void => {
    may = acts;
    allow(may);
    parts.redraw();
  };
  const words = { proving: PROVING, proven: PROVEN, unproven: UNPROVEN };
  seekActs(FEED, { ...parts, heard }, words, reaching);
  parts.root.addEventListener("click", (event) => {
    const button =
      event.target instanceof Element
        ? event.target.closest<HTMLElement>("button[data-act]")
        : null;
    const press = button === null ? null : pressOf(button);
    if (press === null || !may.has(press.act)) {
      return;
    }
    if (press.act === "talk") {
      parts.talk(press.address);
      return;
    }
    if (!armed.asks(press, parts.now())) {
      parts.say(armedWords(press));
      return;
    }
    parts.say("");
    act(
      FEED,
      { act: press.act, address: press.address, ...asked(press) },
      (outcome) => parts.say(saidOf(press.act, outcome)),
      reaching,
    );
  });
}

/** Says `words` to the session at `address`, and at the foot what became of them. */
function sayTo(
  address: string,
  words: string,
  say: (words: string) => void,
  reaching: Reaching = {},
): void {
  say("");
  act(
    FEED,
    { act: "talk", address, text: words },
    (outcome) => say(saidOf("talk", outcome)),
    reaching,
  );
}

export type { Parts, Press };
export { ARMED_MS, Armed, armedWords, hearActs, PROVEN, PROVING, saidOf, sayTo, UNPROVEN };

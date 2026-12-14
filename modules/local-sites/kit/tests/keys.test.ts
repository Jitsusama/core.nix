// Which press a page answers, and with what: its list of keys wherever focus
// is, its own keys only bare and never while Joel types; and what a key does
// while that list is up: the list is a popover, so the page's keys carry on.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test as it } from "node:test";
import { type Actions, chosen, listen, type Press } from "../keys.ts";

const down = (): void => undefined;
const actions: Actions = { j: down, ArrowDown: down };

/** `key` pressed bare, outside anywhere Joel types, but for what `but` says. */
function press(key: string, but: Partial<Press> = {}): Press {
  return { key, altKey: false, ctrlKey: false, metaKey: false, typing: false, ...but };
}

it("a page's key is answered with its action", () => {
  assert.equal(chosen(press("j"), actions), down);
  assert.equal(chosen(press("ArrowDown"), actions), down);
});

it("question mark and F1 ask for the page's keys, named or not", () => {
  assert.equal(chosen(press("?"), actions), "help");
  assert.equal(chosen(press("F1"), {}), "help");
});

it("a key held with a modifier is the browser's", () => {
  for (const held of ["altKey", "ctrlKey", "metaKey"] as const) {
    assert.equal(chosen(press("j", { [held]: true }), actions), undefined, `with ${held}`);
    assert.equal(chosen(press("?", { [held]: true }), actions), undefined, `? with ${held}`);
  }
});

it("a key pressed where Joel types is the field's", () => {
  assert.equal(chosen(press("j", { typing: true }), actions), undefined);
  assert.equal(chosen(press("?", { typing: true }), actions), undefined);
});

it("no sheet of the kit draws a list of keys as a dialog any more, but the one card", () => {
  // What a browser makes of the card's sheet is the machines' page's live
  // test's to measure; this holds the kit to one drawing of the list.
  for (const sheet of ["head.css", "quiet-head.css", "panel.css", "switch.css"]) {
    const rules = readFileSync(new URL(`../${sheet}`, import.meta.url), "utf8");
    assert.equal(rules.includes(".keypanel"), false, `${sheet} still draws a dialog's list`);
  }
  const card = readFileSync(new URL("../keylist.css", import.meta.url), "utf8");
  assert.ok(card.includes(".keylist:popover-open {"), "keylist.css draws no card shown");
});

/** Where the page's keys would not answer: a field, a control, the list's own control. */
interface Place {
  readonly typing?: boolean;
  readonly control?: boolean;
  /** The list a button here shows, as its `popovertarget` names it. */
  readonly shows?: string;
}

/** Somewhere on a page a key is pressed, standing in for a browser's element. */
class Stood {
  readonly #place: Place;
  constructor(place: Place = {}) {
    this.#place = place;
  }
  closest(selector: string): unknown {
    if (selector.startsWith("input:not(")) {
      return this.#place.typing ? this : null;
    }
    if (selector === "button") {
      return this.#place.shows === undefined ? null : { getAttribute: () => this.#place.shows };
    }
    return this.#place.control || this.#place.shows !== undefined ? this : null;
  }
}

/** A key going down, as a browser tells of it. */
interface Down {
  readonly shiftKey?: boolean;
  readonly repeat?: boolean;
  readonly at?: Stood;
}

/**
 * A page listening with a list of keys the kit has drawn, away, and the
 * keys `j` and Escape its own. The list is a popover as a browser keeps
 * one: shown and put away by its own two methods, and it says which. What
 * stands in it is the look worn, which takes focus and counts each time.
 * Where `popovers` is false the browser is one from before them: the list
 * has no way to be shown, and asking whether it is up throws.
 */
function listening(popovers = true) {
  let heard: ((event: unknown) => void) | undefined;
  Object.assign(globalThis, {
    Element: Stood,
    addEventListener: (_: string, listener: (event: unknown) => void) => {
      heard = listener;
    },
    removeEventListener: () => {
      heard = undefined;
    },
  });
  const worn = {
    focused: 0,
    focus(): void {
      this.focused += 1;
    },
  };
  const inside = new Stood();
  const list = {
    id: "keys",
    up: false,
    // Asked whether it is shown, and whether it is drawn already, which it is.
    matches(selector: string): boolean {
      return selector === ":popover-open" ? this.up : true;
    },
    togglePopover(): void {
      this.up = !this.up;
    },
    hidePopover(): void {
      this.up = false;
    },
    contains: (target: unknown) => target === inside,
    querySelector: () => worn,
  };
  if (!popovers) {
    Reflect.deleteProperty(list, "togglePopover");
    list.matches = (selector: string): boolean => {
      throw new SyntaxError(`'${selector}' is not a valid selector`);
    };
  }
  const did: string[] = [];
  const does = (key: string) => (): number => did.push(key);
  const own: Actions = { j: does("j"), Escape: does("Escape") };
  const end = listen({ help: list as never, actions: own });
  /** Strikes `key`, and says whether the page kept the browser from answering it. */
  const strike = (key: string, how: Down = {}): boolean => {
    let kept = false;
    heard?.({
      key,
      altKey: false,
      ctrlKey: false,
      metaKey: false,
      shiftKey: how.shiftKey ?? false,
      repeat: how.repeat ?? false,
      target: how.at ?? new Stood(),
      preventDefault: () => {
        kept = true;
      },
    });
    return kept;
  };
  return { list, worn, inside, did, strike, end, hears: () => heard !== undefined };
}

it("question mark and F1 show the list and put it away, and the browser is kept from them", () => {
  const { list, strike } = listening();
  assert.equal(strike("?"), true, "the browser was left to answer ?");
  assert.equal(list.up, true, "? showed nothing");
  strike("F1");
  assert.equal(list.up, false, "F1 left the list up");
});

it("a key held down is one press, so the list it showed stays shown", () => {
  const { list, strike } = listening();
  strike("?");
  for (let again = 0; again < 5; again += 1) {
    assert.equal(strike("?", { repeat: true }), true, "a repeat of ? was left to the browser");
  }
  assert.equal(list.up, true, "a held ? put the list away again");
});

it("a page's key pressed with the list up puts it away and acts", () => {
  const { list, did, strike } = listening();
  strike("?");
  assert.equal(strike("j"), true, "the browser was left to answer j");
  assert.deepEqual(did, ["j"], "the key he looked up did nothing");
  assert.equal(list.up, false, "the list stayed up over what the key did");
});

it("a key the page doesn't answer leaves the list up", () => {
  const { list, strike } = listening();
  strike("?");
  assert.equal(strike("x"), false, "the page took a key it has no use for");
  assert.equal(list.up, true, "a key the page doesn't answer put the list away");
});

it("Escape with the list up is the list's alone, and the page's own once it is away", () => {
  const { list, did, strike } = listening();
  strike("?");
  assert.equal(strike("Escape"), true, "Escape under the list was left for the browser too");
  assert.equal(list.up, false, "Escape left the list up");
  assert.deepEqual(did, [], "the page did its own Escape under the list");
  strike("Escape");
  assert.deepEqual(did, ["Escape"], "the page's Escape is dead once the list is away");
});

it("a key pressed in the list is its look's own", () => {
  const { list, inside, did, strike } = listening();
  strike("?");
  assert.equal(strike("j", { at: inside }), false, "the page took a key pressed on the look");
  assert.deepEqual(did, [], "a key pressed on the look stepped the page");
  assert.equal(list.up, true, "a key pressed on the look put the list away");
});

it("Tab goes from the page to the look worn, and from there puts the list away", () => {
  const { list, worn, inside, strike } = listening();
  strike("?");
  assert.equal(strike("Tab"), true, "Tab walked on through the page under the list");
  assert.equal(worn.focused, 1, "Tab didn't reach the look worn");
  assert.equal(list.up, true, "Tab to the look put the list away");
  assert.equal(strike("Tab", { at: inside }), true, "Tab walked out of the page by the list");
  assert.equal(list.up, false, "Tab from the look left the list up");
  strike("?");
  strike("Tab", { at: inside, shiftKey: true });
  assert.equal(list.up, false, "Shift+Tab from the look left the list up");
  assert.equal(worn.focused, 1, "putting the list away moved focus itself");
});

it("Tab is the browser's with the list away, and so is Shift+Tab from the page with it up", () => {
  const { list, worn, strike } = listening();
  assert.equal(strike("Tab"), false, "the page took Tab with no list shown");
  strike("?");
  assert.equal(strike("Tab", { shiftKey: true }), false, "the page took Shift+Tab from the page");
  assert.equal(worn.focused, 0, "Shift+Tab went to the look");
  assert.equal(list.up, true, "Shift+Tab from the page put the list away");
});

it("a key pressed on the list's control acts, and Return and Space stay the button's", () => {
  const { list, did, strike } = listening();
  const control = new Stood({ shows: "keys" });
  strike("?", { at: control });
  assert.equal(list.up, true, "? on the list's control showed nothing");
  strike("j", { at: control });
  assert.deepEqual(did, ["j"], "the key he read did nothing while its control held focus");
  assert.equal(list.up, false, "the list stayed up over what the key did");
  assert.equal(strike("Enter", { at: control }), false, "the page took Return on a button");
  assert.equal(strike("j", { at: new Stood({ shows: "find" }) }), false, "another list's control");
  assert.equal(strike("j", { at: new Stood({ control: true }) }), false, "a link's key");
});

it("nothing typed in a field shows the list or puts it away", () => {
  const { list, did, strike } = listening();
  const field = new Stood({ typing: true });
  assert.equal(strike("?", { at: field }), false, "a ? typed in a field was taken");
  assert.equal(list.up, false, "a ? typed in a field showed the list");
  strike("?");
  strike("j", { at: field });
  strike("?", { at: field });
  assert.equal(list.up, true, "typing put the list away");
  assert.deepEqual(did, [], "a letter typed in a field stepped the page");
});

it("a page that has ended listens for nothing", () => {
  const { list, strike, end, hears } = listening();
  end();
  assert.equal(hears(), false, "the page still listens once it has ended");
  strike("?");
  assert.equal(list.up, false, "a page that ended showed its list");
});

it("a list its browser can't show is passed over, and the page's keys still answer", () => {
  const { list, did, strike } = listening(false);
  assert.equal(strike("?"), false, "the page took ? with no list to show");
  assert.equal(strike("j"), true, "the browser was left to answer j");
  assert.deepEqual(did, ["j"], "the page's own key did nothing");
  assert.equal(list.up, false, "a list its browser can't show was shown");
});

it("a key the page doesn't name is nothing, even one every object answers to", () => {
  assert.equal(chosen(press("x"), actions), undefined);
  assert.equal(chosen(press("constructor"), actions), undefined);
  assert.equal(chosen(press("toString"), actions), undefined);
});

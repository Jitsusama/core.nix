// Which press a page answers, and with what: its list of keys wherever focus
// is, its own keys only bare and never while Joel types; and where focus
// rests once that list is open.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test as it } from "node:test";
import { type Actions, answerControl, chosen, listen, type Press, toggle } from "../keys.ts";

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

it("head.css draws no line of keys, and a key in the list's column is a whole target on touch", () => {
  // This proves the sheet and pressable name the same marks and that the
  // rule sits inside the touch query; what a phone shows is proved by
  // checks.md's touch run in a browser.
  const sheet = readFileSync(new URL("../head.css", import.meta.url), "utf8");
  assert.equal(sheet.includes(".page-head .keys"), false, "head.css still draws a line of keys");
  assert.equal(sheet.includes(".page-head .quiet"), false, "head.css still draws a quiet row");
  assert.ok(sheet.includes(".page-head > .help {"), 'head.css draws no "?" in the head');
  // The list of keys is drawn the same under either head, so its rules are
  // the sheet both heads' sheets end with (site.nix).
  const panel = readFileSync(new URL("../panel.css", import.meta.url), "utf8");
  const touch = panel.indexOf("@media (hover: none) and (pointer: coarse)");
  // The query ends at the first brace back at the start of a line after it.
  const ends = panel.indexOf("\n}", touch);
  assert.ok(touch >= 0, "panel.css has no touch query");
  // Only in the keys' column: a key named inside a meaning is pressed as
  // one too on the map, and a target tall there would part its words' lines.
  const whole = panel.indexOf('.keypanel dt kbd:is([data-tap], [role="button"])');
  assert.ok(
    whole > touch && whole < ends,
    "a key that acts in the list's column of keys isn't a whole target on touch",
  );
  const out = panel.indexOf(".keypanel .close::before", touch);
  assert.ok(out > touch && out < ends, "the list's way out isn't a whole target on touch");
});

it("the list's sheet is the redrawn pages', and the home's own list is left as it draws it", () => {
  // panel.css ends the first head's sheet too, which the home links, and the
  // home draws its own list (home.css): a rule for the sheet there would
  // redraw it. What a browser makes of the rules is the machines' page's
  // live test's to measure.
  const panel = readFileSync(new URL("../panel.css", import.meta.url), "utf8");
  const redrawn = readFileSync(new URL("../quiet-head.css", import.meta.url), "utf8");
  const rules = [
    ".keypanel[open] {",
    ".keypanel::backdrop {",
    ".keypanel .close {",
    ".keypanel > form::after {",
  ];
  for (const rule of rules) {
    assert.ok(redrawn.includes(`\n${rule}`), `quiet-head.css has no rule ${rule}`);
    assert.equal(panel.includes(rule), false, `panel.css, the home's too, has a rule ${rule}`);
  }
});

/** A page's element standing in a browser's, inside the button `closest` finds. */
class Stood {
  readonly #button: { getAttribute: (name: string) => string | null } | null;
  constructor(names: string | null) {
    this.#button = names === null ? null : { getAttribute: () => names };
  }
  closest(): { getAttribute: (name: string) => string | null } | null {
    return this.#button;
  }
}

/** What is told of a press or of a list toggling, to whatever listens for it. */
type Heard = (told: unknown) => void;

/**
 * What listens, by the kind of thing it listens for, as a browser keeps
 * it: put on by `add`, and taken off by `remove` only where it names the
 * listener that was put on, so one taken off by another's name still
 * listens here as it would in a browser.
 */
function hearing() {
  const heard = new Map<string, Heard>();
  const add = (kind: string, listener: Heard): void => {
    heard.set(kind, listener);
  };
  const remove = (kind: string, listener: Heard): void => {
    if (heard.get(kind) === listener) {
      heard.delete(kind);
    }
  };
  return { heard, add, remove };
}

/**
 * A list of keys named `keys`, `open` or shut. It `asks` to hold focus
 * itself or doesn't, as its markup's autofocus says, and opens as a
 * browser opens one: scrolled to its first control, where the browser
 * puts focus.
 */
function aList(open: boolean, asks: boolean) {
  return {
    id: "keys",
    open,
    autofocus: asks,
    scrollTop: open ? 320 : 0,
    focused: 0,
    showModal(): void {
      this.open = true;
      this.scrollTop = 320;
    },
    close(): void {
      this.open = false;
    },
    focus(): void {
      this.focused += 1;
    },
  };
}

/**
 * A shut list of keys, which `asks` to hold focus itself or doesn't, and
 * what the page listens for once it's answered.
 */
function answered(commanded: boolean, asks = false) {
  const { heard, add, remove } = hearing();
  Object.assign(globalThis, {
    Element: Stood,
    addEventListener: add,
    removeEventListener: remove,
  });
  const list = aList(false, asks);
  const end = answerControl(list as unknown as HTMLDialogElement, commanded);
  const tap = (names: string | null, defaultPrevented = false): void =>
    heard.get("click")?.({ target: new Stood(names), defaultPrevented });
  return { list, heard, tap, end };
}

it("a press of the list's control opens and closes it where the browser has no commands", () => {
  const { list, heard, tap, end } = answered(false);
  tap("keys");
  assert.equal(list.open, true, 'a press of the "?" opened nothing');
  tap("keys");
  assert.equal(list.open, false, 'a second press of the "?" left the list open');
  tap("find");
  assert.equal(list.open, false, "a control naming another list opened this one");
  tap(null);
  assert.equal(list.open, false, "a press off any control opened the list");
  tap("keys", true);
  assert.equal(list.open, false, "a press the page cancelled opened the list");
  end();
  assert.equal(heard.size, 0, "the page still listens once it's ended");
});

it("nothing answers the control where the browser does, or the list would open and close", () => {
  const { list, heard, tap } = answered(true);
  tap("keys");
  assert.equal(heard.size, 0, "the page listens for a press the browser answers");
  assert.equal(list.open, false, "the script opened a list the browser opens");
});

it("a list that asks for focus holds it once the page opens it, at its top", () => {
  const { list, tap } = answered(false, true);
  tap("keys");
  assert.equal(list.focused, 1, "a list asking for focus was left with it on its first control");
  assert.equal(list.scrollTop, 0, "the list stayed scrolled to where the browser put focus first");
  tap("keys");
  assert.equal(list.focused, 1, "closing the list put focus on it again");
});

it("a list that doesn't ask keeps the focus the browser gave it, as the home's does", () => {
  const { list, tap } = answered(false);
  tap("keys");
  assert.equal(list.focused, 0, "the page took focus for a list that never asked");
  assert.equal(list.scrollTop, 320, "the page scrolled a list that never asked");
});

/** Where a press lands in the window, and on what. */
type Landing = readonly [across: number, down: number, on?: unknown];

/**
 * A page listening with an open list of keys whose sheet stands from 100 to
 * 500 across and 50 to 450 down, and a press told to the list as a browser
 * tells one: where a pointer went down, then the click it ends as. The list
 * asks to hold focus itself, and stands as a browser opens one, scrolled to
 * its first control.
 */
function listening() {
  const { heard, add, remove } = hearing();
  Object.assign(globalThis, {
    // A browser with the invoker commands, so nothing here answers the "?".
    HTMLButtonElement: { prototype: { commandForElement: null } },
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  });
  const list = {
    ...aList(true, true),
    getBoundingClientRect: () => ({ left: 100, right: 500, top: 50, bottom: 450 }),
    addEventListener: add,
    removeEventListener: remove,
  };
  const end = listen({ help: list as unknown as HTMLDialogElement, actions: {} });
  const tell = (kind: string, [clientX, clientY, target = list]: Landing): void =>
    heard.get(kind)?.({ target, clientX, clientY, defaultPrevented: false });
  const land = (began: Landing, ended: Landing = began): void => {
    tell("pointerdown", began);
    tell("click", ended);
  };
  return { list, heard, tell, land, end };
}

it("a press outside the list's sheet closes it, as Escape does", () => {
  for (const [where, at] of [
    ["left of", [20, 200]],
    ["right of", [520, 200]],
    ["above", [300, 10]],
    ["below", [300, 470]],
  ] as const) {
    const { list, land } = listening();
    land(at);
    assert.equal(list.open, false, `a press ${where} the sheet left the list open`);
  }
});

it("a press on the list's sheet leaves it open, on its edge, on a row, or dragged off one", () => {
  const { list, tell, land, heard, end } = listening();
  const row = { name: "a row of the list" };
  assert.equal(heard.has("click"), true, "the page hears no press on its list to tell apart");
  land([110, 60]);
  assert.equal(list.open, true, "a press on the sheet's own edge closed the list");
  land([300, 200, row]);
  assert.equal(list.open, true, "a press on a row closed the list");
  land([300, 200, row], [20, 200]);
  assert.equal(list.open, true, "a drag from a row's words to off the sheet closed the list");
  // A press outside closes the list, and the next click, which no pointer
  // began, as a key makes one, must not be read by where that press began.
  land([20, 200]);
  list.open = true;
  tell("click", [20, 200]);
  assert.equal(list.open, true, "a click no pointer began, as a key makes one, closed the list");
  end();
  assert.equal(heard.size, 0, "the list is still listened on once the page has ended");
});

it("a press that began off the sheet and was let go on it leaves the list open", () => {
  // A browser tells the click of a press that crossed the sheet's edge to
  // the dialog itself, as it tells one on the page dimmed beside it.
  for (const [where, at] of [
    ["on a row", [300, 200]],
    ["on the sheet's own edge", [110, 60]],
  ] as const) {
    const { list, land } = listening();
    land([20, 200], at);
    assert.equal(list.open, true, `a press begun off the sheet and let go ${where} closed it`);
  }
});

it("a list the page opened is rested once, so what moved before the browser says so stays", () => {
  const { list, tell } = listening();
  list.open = false;
  toggle(list as unknown as HTMLDialogElement);
  assert.deepEqual([list.focused, list.scrollTop], [1, 0], "the list wasn't rested as it opened");
  // A Tab into the list, or a scroll of it, lands before the browser's own
  // word that it opened, which comes a task later.
  list.scrollTop = 40;
  tell("toggle", [0, 0]);
  assert.equal(list.focused, 1, "the browser's word took focus back from where Tab had put it");
  assert.equal(list.scrollTop, 40, "the browser's word scrolled the list back to its top");
  // The next opening is the browser's own, which nothing rested at once.
  list.open = false;
  tell("toggle", [0, 0]);
  list.showModal();
  tell("toggle", [0, 0]);
  assert.deepEqual([list.focused, list.scrollTop], [2, 0], "the browser's opening wasn't rested");
});

it("a list the browser opens itself holds focus too, once the browser says it opened", () => {
  // The head's control opens the list by the browser's own command, with none
  // of the page's script run, and the browser tells the list it toggled.
  const { list, tell, heard, end } = listening();
  tell("toggle", [0, 0]);
  assert.equal(list.focused, 1, "a list the browser opened was left with focus on a control");
  assert.equal(list.scrollTop, 0, "a list the browser opened stayed scrolled to that control");
  list.open = false;
  tell("toggle", [0, 0]);
  assert.equal(list.focused, 1, "a list the browser closed was given focus");
  end();
  assert.equal(heard.size, 0, "the list is still listened on once the page has ended");
});

it("a key the page doesn't name is nothing, even one every object answers to", () => {
  assert.equal(chosen(press("x"), actions), undefined);
  assert.equal(chosen(press("constructor"), actions), undefined);
  assert.equal(chosen(press("toString"), actions), undefined);
});

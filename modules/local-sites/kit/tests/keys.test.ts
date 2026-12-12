// Which press a page answers, and with what: its list of keys wherever focus
// is, its own keys only bare and never while Joel types.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test as it } from "node:test";
import { type Actions, answerControl, chosen, type Press } from "../keys.ts";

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

it("head.css draws no line of keys, and makes a key in the list a whole target on touch", () => {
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
  const whole = panel.indexOf('.keypanel kbd:is([data-tap], [role="button"])');
  assert.ok(
    whole > touch && whole < ends,
    "a key that acts in the list of keys isn't a whole target on touch",
  );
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

/** A list of keys named `keys`, and what the page listens for once it's answered. */
function answered(commanded: boolean) {
  const heard = new Map<string, (tap: unknown) => void>();
  Object.assign(globalThis, {
    Element: Stood,
    addEventListener: (kind: string, listener: (tap: unknown) => void) => {
      heard.set(kind, listener);
    },
    removeEventListener: (kind: string) => heard.delete(kind),
  });
  const list = {
    id: "keys",
    open: false,
    showModal(): void {
      this.open = true;
    },
    close(): void {
      this.open = false;
    },
  };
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

it("a key the page doesn't name is nothing, even one every object answers to", () => {
  assert.equal(chosen(press("x"), actions), undefined);
  assert.equal(chosen(press("constructor"), actions), undefined);
  assert.equal(chosen(press("toString"), actions), undefined);
});

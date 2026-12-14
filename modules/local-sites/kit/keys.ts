// The keys a live page answers, said once for every page. None answer while
// a modifier is held, since those are the browser's and the desktop's, or
// where Joel types, whose keys are the field's. `?` and F1 show the page's
// list of its keys and put it away wherever focus is, once for each press
// however long the key is held. The list is a popover (keylist.ts draws
// it), so the browser itself puts it away at a press beside it, focus
// stays where it was and the page's keys carry on: one pressed with the
// list up is the key he looked up, so the list goes and the key acts, as
// Vim's list of keys does. Escape with the list up puts it away and does
// nothing else, Tab goes to the look the list ends with, and Tab from
// there puts it away. The rest are the page's
// own, looked up in its table, and give way on a control with keys of its
// own. No line on the page says them: the head's one "?" shows the same
// list by the browser's own doing (`popovertarget`), with no script.

import { drawn, known } from "./keylist.ts";

/** A key going down, as far as what it does may care: whether it is a key held, repeating. */
interface Pressed {
  readonly repeat: boolean;
}

/**
 * What a page does for a key, by its `KeyboardEvent.key`. Returning `false`
 * declines, leaving the key to the browser: Return on a link the page's
 * cursor is on follows it. It is told the key as it went down, where a
 * key did: a tap on a key in an older page's line of keys tells it nothing.
 */
type Action = (pressed?: Pressed) => unknown;

/** Where Joel types: any field taking words, but not a radio or a checkbox. */
const TYPED = 'input:not([type="radio"], [type="checkbox"]), textarea, [contenteditable]';

/** What a page does for each key it answers. */
type Actions = { readonly [key: string]: Action };

/** A key pressed, as far as choosing what it does goes. */
interface Press {
  readonly key: string;
  readonly altKey: boolean;
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  /** Whether it was pressed where Joel types. */
  readonly typing: boolean;
}

/** What a press asks for: the page's keys, one of its actions, or nothing. */
type Chosen = "help" | Action | undefined;

/** The keys that open the page's list of its keys, as `less` and a desktop do. */
const HELP_KEYS: ReadonlySet<string> = new Set(["?", "F1"]);

/**
 * What `press` asks of a page whose keys are `actions`. A key the page
 * doesn't name is nothing, even one an object answers to, such as
 * `constructor`.
 */
function chosen(press: Press, actions: Actions): Chosen {
  if (press.altKey || press.ctrlKey || press.metaKey || press.typing) {
    return undefined;
  }
  if (HELP_KEYS.has(press.key)) {
    return "help";
  }
  return Object.hasOwn(actions, press.key) ? actions[press.key] : undefined;
}

/**
 * Whether `target` is somewhere Joel types. A radio or a checkbox takes no
 * letters, so the page's keys still answer there.
 */
function typing(target: Element): boolean {
  return target.closest(TYPED) !== null;
}

/** The element `event` was pressed at, or the page's body when it names none. */
function pressedAt(event: KeyboardEvent): Element {
  return event.target instanceof Element ? event.target : document.body;
}

/** Whether `target` is a control whose own keys come before the page's. */
function hasOwnKeys(target: Element): boolean {
  return target.closest("a, button, select, summary") !== null;
}

/** What a page hands `listen`. */
interface Listening {
  /**
   * The list of the page's keys, which `?` and F1 show and put away, and
   * which is drawn as the kit's card where it isn't yet (keylist.ts). A
   * page without one still answers its own keys.
   */
  readonly help?: HTMLElement;
  /** What the page's own keys do. */
  readonly actions: Actions;
  /**
   * Whether the page's own keys answer at `target`: by default anywhere but
   * on a control with keys of its own.
   */
  readonly answersAt?: (target: Element) => boolean;
  /** What follows any of the page's own keys it took, such as focus moving back. */
  readonly afterwards?: () => void;
}

/** The keys a button answers itself, which stay its own on the list's control. */
const BUTTONS_OWN: ReadonlySet<string> = new Set(["Enter", " "]);

/** Whether `list` is up. */
function shown(list: HTMLElement): boolean {
  return list.matches(":popover-open");
}

/**
 * Shows `list` when it's away, and puts it away when it's up; one its
 * browser can't show stays away.
 */
function toggle(list: HTMLElement): void {
  if (known(list)) {
    list.togglePopover();
  }
}

/** Whether `target` is the control that shows `list`, or inside it. */
function onControlOf(target: Element, list: HTMLElement): boolean {
  const button = target.closest("button");
  return list.id !== "" && button?.getAttribute("popovertarget") === list.id;
}

/**
 * Answers Tab while `list` is up: from the page it goes to the look the
 * list ends with, the one worn, which is all in the list that takes
 * focus; from there, either way, it puts the list away, and the browser
 * puts focus back where it was. So a look is two keys from anywhere, and
 * Tab never walks out of the page by way of the list.
 */
function tabbed(list: HTMLElement, target: Element, event: KeyboardEvent): void {
  if (list.contains(target)) {
    list.hidePopover();
    event.preventDefault();
  } else if (!event.shiftKey) {
    const worn = list.querySelector<HTMLElement>(".switch input:checked");
    if (worn) {
      worn.focus();
      event.preventDefault();
    }
  }
}

/**
 * Answers the keys that are `list`'s own while it is up, and says whether
 * `event` was one. Escape puts it away and is told to nothing else: a
 * page whose own Escape lets go of something never hears the one that
 * only put its list away. It is answered here and not left to the
 * browser, which answers Escape only once the page has heard it. Tab is
 * the list's too.
 */
function ownKey(list: HTMLElement, target: Element, event: KeyboardEvent): boolean {
  if (event.altKey || event.ctrlKey || event.metaKey) {
    return false;
  }
  if (event.key === "Escape") {
    list.hidePopover();
    event.preventDefault();
    return true;
  }
  if (event.key === "Tab") {
    tabbed(list, target, event);
    return true;
  }
  return false;
}

/**
 * Whether the page's key `key` answers at `target` while its list of keys,
 * `help`, is up or away. In the list the keys are its look's own. On the
 * list's control only a button's own keys are the button's: he pressed
 * it to read the keys, and the next key is one he read.
 */
function answers(
  listening: Listening,
  help: HTMLElement | undefined,
  target: Element,
  key: string,
): boolean {
  if (help && shown(help) && help.contains(target)) {
    return false;
  }
  if (help && onControlOf(target, help)) {
    return !BUTTONS_OWN.has(key);
  }
  return (listening.answersAt ?? ((at: Element) => !hasOwnKeys(at)))(target);
}

/** Answers the page's keys as `listening` says, until the function returned is called. */
function listen(listening: Listening): () => void {
  // A browser from before popovers has no list to show or to ask after, so
  // there the page's own keys answer as on a page with none.
  const help = listening.help && known(listening.help) ? drawn(listening.help) : undefined;
  const pressed = (event: KeyboardEvent): void => {
    const target = pressedAt(event);
    const { key, altKey, ctrlKey, metaKey } = event;
    if (help && shown(help) && ownKey(help, target, event)) {
      return;
    }
    const choice = chosen(
      { key, altKey, ctrlKey, metaKey, typing: typing(target) },
      listening.actions,
    );
    if (choice === "help") {
      // A key held down repeats, and only its first press is a press:
      // answered each time, the list would flicker for as long as it's held.
      if (help && !event.repeat) {
        toggle(help);
      }
      if (help) {
        event.preventDefault();
      }
      return;
    }
    if (choice === undefined || !answers(listening, help, target, key)) {
      return;
    }
    // A key pressed with the list up is the key he looked up: the list
    // goes and the key acts, as it would have with no list shown.
    if (help && shown(help)) {
      help.hidePopover();
    }
    if (choice(event) === false) {
      return;
    }
    event.preventDefault();
    listening.afterwards?.();
  };
  addEventListener("keydown", pressed);
  return () => removeEventListener("keydown", pressed);
}

export type { Action, Actions, Chosen, Listening, Press, Pressed };
export { chosen, HELP_KEYS, hasOwnKeys, listen, shown, toggle };

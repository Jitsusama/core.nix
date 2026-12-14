// The keys a live page answers, said once for every page. None answer while
// a modifier is held, since those are the browser's and the desktop's, or
// where Joel types, whose keys are the field's. `?` and F1 open and close the
// page's list of its keys wherever focus is, and a press outside its sheet
// closes it, which is a finger's Escape. Open, a list that asks for it
// holds focus itself, so nothing in it is ringed until Tab goes in, and
// is given it once for each opening. The rest are the page's own, looked
// up in its table, and give way on a control with keys of its own.
// No line on the page says them: the head's one "?" opens the same list by
// the browser's own command (head.css), which is a finger's way in, and by
// this script in a browser from before those commands.

/** A key going down, as far as what it does may care: whether it is a key held, repeating. */
interface Pressed {
  readonly repeat: boolean;
}

/**
 * What a page does for a key, by its `KeyboardEvent.key`. Returning `false`
 * declines, leaving the key to the browser: Return on a link the page's
 * cursor is on follows it. It is told the key as it went down, where a
 * key did: a tap on a key in the list of keys tells it nothing.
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
   * The dialog listing the page's keys, which `?` and F1 open and close. A
   * page without one still answers its own keys.
   */
  readonly help?: HTMLDialogElement;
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

/**
 * Puts focus on `dialog` itself once it's open, and its rows back at their
 * top, where its markup asks for that with `autofocus`. A list of keys is
 * opened to be read, and a browser that gives focus to the list's first
 * control instead, as Chromium does whatever the list asks, rings a key or
 * a look nobody chose and scrolls the list to it. A list that doesn't ask,
 * as the home's, keeps the browser's choice.
 */
function rest(dialog: HTMLDialogElement): void {
  if (dialog.open && dialog.autofocus) {
    dialog.focus();
    dialog.scrollTop = 0;
  }
}

/**
 * The lists this script opened and rested at once, each until the browser
 * next says it toggled. The browser says so a task later, and a Tab or a
 * scroll made in between is the reader's: resting the list again there
 * would take it back.
 */
const restedAtOnce = new WeakSet<HTMLDialogElement>();

/** Opens `dialog` as a modal when it's shut, and shuts it when it's open. */
function toggle(dialog: HTMLDialogElement): void {
  if (dialog.open) {
    dialog.close();
  } else {
    dialog.showModal();
    rest(dialog);
    restedAtOnce.add(dialog);
  }
}

/**
 * Rests focus on `dialog` when the browser opens it itself, at a press of
 * the control that names it: none of the page's script runs then, and the
 * browser says the list opened once it has. It says the same of a list
 * this script opened, which was rested as it opened and is left as it now
 * stands. Ends when the function returned is called.
 */
function answerOpened(dialog: HTMLDialogElement): () => void {
  const opened = (): void => {
    if (!restedAtOnce.delete(dialog)) {
      rest(dialog);
    }
  };
  dialog.addEventListener("toggle", opened);
  return () => dialog.removeEventListener("toggle", opened);
}

/** A press, as far as answering it for a list's control goes. */
interface Tap {
  readonly target: EventTarget | null;
  readonly defaultPrevented: boolean;
}

/**
 * Whether the browser opens a dialog from a button's `commandfor` itself.
 * One from before the invoker commands does nothing with that press.
 */
function commands(): boolean {
  return "commandForElement" in HTMLButtonElement.prototype;
}

/** Whether `tap` landed in a button whose `commandfor` names `dialog`. */
function onControlOf(tap: Tap, dialog: HTMLDialogElement): boolean {
  const button = tap.target instanceof Element ? tap.target.closest("button[commandfor]") : null;
  return dialog.id !== "" && button?.getAttribute("commandfor") === dialog.id;
}

/**
 * Opens and closes `dialog` on a press of the control that names it, where
 * the browser doesn't: there a phone, with no ? to type, would have no way
 * to the list or to the switch it holds. A press the page cancelled, as one
 * that only shows a page still waiting, opens nothing here either. Nothing
 * is wired where the browser answers, or the press would open the list
 * and close it again. Ends when the function returned is called.
 */
function answerControl(dialog: HTMLDialogElement, commanded: boolean = commands()): () => void {
  if (commanded) {
    return () => undefined;
  }
  const pressed = (tap: Tap): void => {
    if (!tap.defaultPrevented && onControlOf(tap, dialog)) {
      toggle(dialog);
    }
  };
  addEventListener("click", pressed);
  return () => removeEventListener("click", pressed);
}

/** A press, as far as telling one on a list's sheet from one outside it goes. */
interface Landed extends Tap {
  readonly clientX: number;
  readonly clientY: number;
}

/**
 * Closes `dialog` on a press outside its sheet, as Escape and ? do: the list
 * holds no work, and a finger has no Escape. The page under an open list
 * takes no press, so one outside the sheet is told as a press on the dialog
 * itself, as one on the sheet's own edge round its rows is, and so is the
 * click of a press that began on one side of that edge and ended on the
 * other. Only where it stood against the sheet's box tells them apart, so
 * a press closes the list where it both began and ended off the sheet: a
 * drag off its words closes nothing, and neither does a press let go on
 * it. Ends when the function returned is called.
 */
function answerOutside(dialog: HTMLDialogElement): () => void {
  let outside = false;
  const off = ({ target, clientX, clientY }: Landed): boolean => {
    const { left, right, top, bottom } = dialog.getBoundingClientRect();
    const across = clientX < left || clientX > right;
    return target === dialog && (across || clientY < top || clientY > bottom);
  };
  const began = (press: Landed): void => {
    outside = off(press);
  };
  const pressed = (press: Landed): void => {
    if (outside && off(press)) {
      dialog.close();
    }
    outside = false;
  };
  dialog.addEventListener("pointerdown", began);
  dialog.addEventListener("click", pressed);
  return () => {
    dialog.removeEventListener("pointerdown", began);
    dialog.removeEventListener("click", pressed);
  };
}

/** Answers the page's keys as `listening` says, until the function returned is called. */
function listen(listening: Listening): () => void {
  const { help } = listening;
  const ends = help ? [answerControl(help), answerOutside(help), answerOpened(help)] : [];
  const answersAt = listening.answersAt ?? ((target: Element) => !hasOwnKeys(target));
  const pressed = (event: KeyboardEvent): void => {
    const target = pressedAt(event);
    const { key, altKey, ctrlKey, metaKey } = event;
    const choice = chosen(
      { key, altKey, ctrlKey, metaKey, typing: typing(target) },
      listening.actions,
    );
    if (choice === undefined) {
      return;
    }
    if (choice === "help") {
      if (listening.help) {
        toggle(listening.help);
        event.preventDefault();
      }
      return;
    }
    if (listening.help?.open === true || !answersAt(target) || choice(event) === false) {
      return;
    }
    event.preventDefault();
    listening.afterwards?.();
  };
  addEventListener("keydown", pressed);
  return () => {
    removeEventListener("keydown", pressed);
    for (const end of ends) {
      end();
    }
  };
}

export type { Action, Actions, Chosen, Listening, Press, Pressed };
export { answerControl, chosen, HELP_KEYS, hasOwnKeys, listen, toggle };

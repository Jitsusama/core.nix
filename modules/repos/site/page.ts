// The page's own parts, acted on with only what each is given: finding an
// element the markup holds, writing into one, making the list of keys
// pressable and copying a folder. What the page does through time stays
// with timing.ts. What any outline does with its rows, and where the cursor
// is and what is open, are the kit's: its outline.ts and its walk.ts.

import { closing, pressable } from "../../local-sites/kit/steps.ts";
/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which Code draws into`);
  }
  return found;
}

const written = new WeakMap<Element, string>();

// What names a thing the page draws again, in the order that names it most surely.
const NAMING = ["data-way", "data-path", "data-key", "href", "id"] as const;

/** The attribute naming `thing` and its value, by which it's found once drawn again. */
function namingOf(thing: Element): [string, string] | undefined {
  for (const name of NAMING) {
    const value = thing.getAttribute(name);
    if (value !== null) {
      return [name, value];
    }
  }
  return undefined;
}

/**
 * Writes `html` into `into` only when it differs from what was last written there, so a record
 * that changes nothing on this part of the page leaves focus where it stood. When it does, and
 * focus was on something inside, focus goes to the same thing drawn again, so a redraw never
 * drops the reader back to the top of the page.
 */
function write(into: Element, html: string): void {
  if (written.get(into) === html) {
    return;
  }
  written.set(into, html);
  const focused = document.activeElement;
  const naming =
    focused !== null && focused !== into && into.contains(focused) ? namingOf(focused) : undefined;
  // Two drawn things may share a name, as one cell's home links each folder it's at, so focus
  // comes back to the same one of them, by its place among them.
  const named = (): HTMLElement[] =>
    naming === undefined
      ? []
      : [...into.querySelectorAll<HTMLElement>(`[${naming[0]}]`)].filter(
          (each) => each.getAttribute(naming[0]) === naming[1],
        );
  const at = named().findIndex((each) => each === focused);
  into.innerHTML = html;
  if (naming !== undefined) {
    const again = named();
    (again[at] ?? again[0])?.focus({ preventScroll: true });
  }
}

/**
 * Makes `keys` one stop for Tab: the arrows, Home and End move between them, and Tab comes back
 * to the one last left, so a row of buttons is passed in one press rather than six.
 */
function roving(keys: readonly HTMLElement[]): void {
  const choose = (chosen: HTMLElement): void => {
    for (const each of keys) {
      each.tabIndex = each === chosen ? 0 : -1;
    }
  };
  keys.forEach((key, at) => {
    key.addEventListener("focus", () => choose(key));
    key.addEventListener("keydown", (event) => {
      const moves: Readonly<Record<string, number>> = {
        ArrowRight: at + 1,
        ArrowDown: at + 1,
        ArrowLeft: at - 1,
        ArrowUp: at - 1,
        Home: 0,
        End: keys.length - 1,
      };
      const to = moves[event.key];
      const next = to === undefined ? undefined : keys[(to + keys.length) % keys.length];
      if (
        next !== undefined &&
        (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      ) {
        // A chord is the browser's or the reader's, as Alt with an arrow goes back a page, and
        // never the page's, whose arrows would step the grove from a key.
        event.stopPropagation();
      } else if (next !== undefined) {
        // The page's own arrows step the list; on a key they step the keys alone.
        event.preventDefault();
        event.stopPropagation();
        next.focus();
      }
    });
  });
  const [first] = keys;
  if (first !== undefined) {
    choose(first);
  }
}

/**
 * Makes the keys `help`, the list of keys, names press as `taps` name them, the list closing
 * first, with one stop for Tab among them.
 */
function pressListed(
  help: HTMLDialogElement,
  taps: Readonly<Record<string, () => void>>,
  afterwards: () => void,
): void {
  pressable("#keys dt kbd", closing(help, taps), afterwards);
  roving([...help.querySelectorAll<HTMLElement>("dt [role=button]")]);
}

/** Copies `path` and says so on `note`, or says it whole when it can't be copied. */
function copyFolder(path: string, note: HTMLElement): void {
  navigator.clipboard.writeText(path).then(
    () => {
      note.textContent = `Copied ${path}.`;
    },
    (error: unknown) => {
      note.textContent = `Couldn't copy (${String(error)}); the folder is ${path}.`;
    },
  );
}

export { copyFolder, element, pressListed, write };

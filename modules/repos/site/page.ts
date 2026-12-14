// The page's own parts, acted on with only what each is given: finding an
// element the markup holds, writing into one and copying a folder. What the page does through time stays
// with timing.ts. What any outline does with its rows, and where the cursor
// is and what is open, are the kit's: its outline.ts and its walk.ts.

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

export { copyFolder, element, write };

// A press or the pointer on an outline row's own line, heard and handed
// the row's name, for a page whose rows a press and the pointer act on,
// and the reader's own key or press anywhere, for what it spends.
// It stands apart from outline.ts, which every page drawn as an outline
// loads, so a page that hears neither sends none of it.

/**
 * The row whose own line `target` is on or in, by its name, and none for what a row holds: a
 * row's line is its first child, drawn as `.line` at the top level and `.kid` below it.
 */
function rowAt(target: EventTarget | null): string | undefined {
  const line = target instanceof Element ? target.closest(".line, .kid") : null;
  return line?.parentElement?.dataset["id"];
}

/** Hears a press on a row's own line in `tree`, and hands `press` the row's name. */
function pressed(tree: HTMLElement, press: (id: string) => void): void {
  tree.addEventListener("click", (event) => {
    const id = rowAt(event.target);
    // A press with a key held is the browser's own, which opens a link's address in a tab.
    if (id === undefined || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) {
      return;
    }
    event.preventDefault();
    // The line pressed is drawn again, so the outline takes focus and the keys stay with it.
    tree.focus({ preventScroll: true });
    press(id);
  });
}

/**
 * Hears the pointer go onto a row of `tree`, and hands `onto` the row's name. Where the
 * pointer last was, anywhere on the page, is kept: a page scrolling under a still pointer
 * tells of a move too, and that gives no row the cursor: only a pointer that went somewhere
 * does, as a key would. The first move told has nowhere to have come from, as one parked over
 * the outline since the page loaded has none, so it only says where the pointer is.
 */
function pointed(tree: HTMLElement, onto: (id: string) => void): void {
  let pointer: string | undefined;
  document.addEventListener("pointermove", (event) => {
    const at = `${event.clientX},${event.clientY}`;
    const moved = pointer !== undefined && at !== pointer;
    pointer = at;
    const id = tree.contains(event.target as Node | null) ? rowAt(event.target) : undefined;
    if (moved && id !== undefined) {
      onto(id);
    }
  });
}

/** The keys that are held and not pressed: alone they say nothing of the reader's. */
const HELD: ReadonlySet<string> = new Set(["Shift", "Control", "Alt", "AltGraph", "Meta"]);

/**
 * Whether `event` is the reader's own act on the page: a press, or a key that isn't one held
 * and isn't pressed with one the desktop or the browser takes, as the key that switches
 * windows is. The kit's keys leave those alone too.
 */
function own(event: Event): boolean {
  return !(
    event instanceof KeyboardEvent &&
    (HELD.has(event.key) || event.altKey || event.ctrlKey || event.metaKey)
  );
}

/**
 * Hears the reader's own key or press, before anything else does, and tells `heard`: they have
 * moved on, so an address still waiting for what it names is theirs no more.
 */
function acted(heard: () => void): void {
  for (const act of ["keydown", "pointerdown"]) {
    document.addEventListener(act, (event) => event.isTrusted && own(event) && heard(), {
      capture: true,
    });
  }
}

export { acted, pointed, pressed };

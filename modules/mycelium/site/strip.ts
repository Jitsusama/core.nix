// A group's cells as marks on its line, as the page carries them out. The
// marks themselves are rows.ts's markup and outline.css's drawing; here is
// what only a laid out page can do with them. How many a line has room
// for: the rest are hidden and counted at the strip's end. The name of
// the mark the pointer or the keys are on, said beside it and only while
// they are, as the map says the name of the mark he is on. The keys kept
// on a mark through a reading that writes the outline again. A press, or
// Return, on a mark, which opens its cell. And the keys' way among them:
// Tab on a group's line goes to its marks, the arrows and h and l step
// from mark to mark, Home and End go to the first and the last, and
// Escape or Shift and Tab give the keys back to the outline.

/** What the page does for a strip: a cell's name, and opening the cell a mark stands for. */
interface Marked {
  readonly nameOf: (cell: string) => string | undefined;
  readonly open: (cell: string) => void;
}

/** The marks of a group's line. */
const STRIP = ".cells";

/** How far a name's ground starts past its mark, in px: clear of the ring round it. */
const OFF = 1;

/** The mark `target` is on or in, where it is one. */
function markAt(target: EventTarget | null): HTMLAnchorElement | undefined {
  const mark = target instanceof Element ? target.closest(`${STRIP} a`) : null;
  return mark instanceof HTMLAnchorElement ? mark : undefined;
}

/** The marks in `held`, a strip or the outline whole, that their lines show, in their order. */
function shownIn(held: Element | null | undefined): HTMLAnchorElement[] {
  return [...(held?.querySelectorAll<HTMLAnchorElement>(`${STRIP} a:not([hidden])`) ?? [])];
}

/**
 * Shows as many of `strip`'s marks as its line has room for, and counts
 * the rest at its end: every mark where all fit, else those that leave
 * room for the count.
 */
function fitOne(strip: HTMLElement): void {
  const marks = [...strip.querySelectorAll<HTMLAnchorElement>("a")];
  const rest = strip.querySelector<HTMLElement>(".rest");
  const [first] = marks;
  if (first === undefined || rest === null) {
    return;
  }
  for (const mark of marks) {
    mark.hidden = false;
  }
  rest.hidden = true;
  const pitch = first.getBoundingClientRect().width;
  const room = strip.clientWidth;
  if (pitch <= 0 || marks.length * pitch <= room) {
    return;
  }
  // The count is measured at its widest, so the marks kept leave room for whatever it says.
  rest.textContent = `+${marks.length}`;
  rest.hidden = false;
  const kept = Math.max(0, Math.floor((room - rest.getBoundingClientRect().width) / pitch));
  marks.forEach((mark, at) => {
    mark.hidden = at >= kept;
  });
  rest.textContent = `+${marks.length - kept}`;
}

/** The strips of one outline: fitted to their lines, named where he is, opened and walked. */
class Strips {
  readonly #tree: HTMLElement;
  readonly #page: Marked;
  #name: HTMLElement | undefined;

  /** Hears the marks of `tree`, and says the name of the one he is on beside it. */
  constructor(tree: HTMLElement, page: Marked) {
    this.#tree = tree;
    this.#page = page;
    tree.addEventListener("pointerover", (event) => {
      // A finger points at nothing: its tap is a press.
      if (event.pointerType !== "touch") {
        this.#say(markAt(event.target));
      }
    });
    tree.addEventListener("pointerout", () => this.#say(markAt(document.activeElement)));
    tree.addEventListener("focusin", (event) => this.#say(markAt(event.target)));
    tree.addEventListener("focusout", () => this.#say(undefined));
    tree.addEventListener("click", (event) => {
      const cell = markAt(event.target)?.dataset["cell"];
      if (cell !== undefined) {
        // A mark's link is its cell's own address, which lands on the map: here it opens in place.
        event.preventDefault();
        this.#say(undefined);
        page.open(cell);
      }
    });
    tree.addEventListener("keydown", (event) => this.#pressed(event));
    new ResizeObserver(() => this.fit()).observe(tree);
  }

  /** The cell whose mark holds the keys, where a mark of this outline does. */
  get held(): string | undefined {
    const mark = markAt(document.activeElement);
    return mark !== undefined && this.#tree.contains(mark) ? mark.dataset["cell"] : undefined;
  }

  /**
   * Fits every strip to its line as it is laid out now. The keys stay on the mark of the
   * cell `held`, which had them before the outline was written again or its room changed:
   * on that cell's mark as it now stands, or back in the outline where its line shows it
   * no more.
   */
  fit(held = this.held): void {
    this.#say(undefined);
    for (const strip of this.#tree.querySelectorAll<HTMLElement>(STRIP)) {
      fitOne(strip);
    }
    if (held !== undefined) {
      const marks = shownIn(this.#tree).filter((each) => each.dataset["cell"] === held);
      const [mark = this.#tree] = marks;
      if (mark !== document.activeElement) {
        mark.focus({ preventScroll: true });
      }
    }
  }

  /**
   * Where a mark's name is said: after the outline, on the page's ground, made when a mark
   * is first named. It is the mark's own label drawn, so a screen reader hears that label
   * and not this.
   */
  #named(): HTMLElement {
    if (this.#name === undefined) {
      this.#name = document.createElement("p");
      this.#name.className = "beside";
      this.#name.setAttribute("aria-hidden", "true");
      this.#tree.after(this.#name);
    }
    return this.#name;
  }

  /** Says the name of `mark` beside it, or nothing for none. */
  #say(mark: HTMLAnchorElement | undefined): void {
    const name = mark === undefined ? undefined : this.#page.nameOf(mark.dataset["cell"] ?? "");
    if (mark === undefined || name === undefined) {
      if (this.#name !== undefined) {
        this.#name.hidden = true;
      }
      return;
    }
    const said = this.#named();
    said.hidden = false;
    said.textContent = name;
    const ground = said.offsetParent?.getBoundingClientRect() ?? new DOMRect();
    const at = mark.getBoundingClientRect();
    const box = said.getBoundingClientRect();
    const inset = this.#tree.getBoundingClientRect().left;
    // After its mark where the window has room, else before it, and never past the page's edge.
    const after = at.right + OFF;
    const fits = after + box.width <= document.documentElement.clientWidth - inset;
    const left = fits ? after : Math.max(inset, at.left - OFF - box.width);
    said.style.left = `${left - ground.left}px`;
    said.style.top = `${at.top + (at.height - box.height) / 2 - ground.top}px`;
  }

  /** What a key does on a mark, or Tab on the line of a group that has marks. */
  #pressed(event: KeyboardEvent): void {
    if (event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }
    const mark = markAt(event.target);
    if (mark === undefined) {
      this.#entered(event);
      return;
    }
    const marks = shownIn(mark.closest(".node"));
    const at = marks.indexOf(mark);
    const to: Readonly<Record<string, HTMLElement | undefined>> = {
      ArrowRight: marks[at + 1] ?? mark,
      l: marks[at + 1] ?? mark,
      ArrowLeft: marks[at - 1] ?? mark,
      h: marks[at - 1] ?? mark,
      Home: marks[0],
      End: marks.at(-1),
      Escape: this.#tree,
    };
    const back = event.key === "Tab" && event.shiftKey;
    const next = back ? this.#tree : to[event.key];
    if (next !== undefined) {
      next.focus({ preventScroll: true });
      event.preventDefault();
    }
    // Return follows the mark's link, which the press above opens. Any other key of the
    // page's answers on a mark as on its line, the keys going back to the outline with it.
    if (next !== undefined || event.key === "Enter") {
      event.stopPropagation();
    } else if (event.key.length === 1 || event.key.startsWith("Arrow")) {
      this.#tree.focus({ preventScroll: true });
    }
  }

  /** Tab on the outline goes to the marks of the group the cursor is on, where it has any. */
  #entered(event: KeyboardEvent): void {
    if (event.key !== "Tab" || event.shiftKey || event.target !== this.#tree) {
      return;
    }
    const [first] = shownIn(this.#tree.querySelector(".here"));
    if (first !== undefined) {
      first.focus({ preventScroll: true });
      event.preventDefault();
    }
  }
}

export type { Marked };
export { Strips };

// An outline's rows and the window round them, standing in for a page's:
// what outline.test.ts and walk.test.ts try the kit's outline against,
// each row holding what was said of it and each drawn thing how it was
// asked to move, so a case reads back what a browser would have shown.

import assert from "node:assert/strict";

/** Something drawn at a strength, keeping each way it was asked to change over time. */
class Drawn {
  opacity = "1";
  top = 0;
  bottom = 0;
  scrolled = 0;
  clicked = 0;
  readonly moved: unknown[] = [];
  readonly heard = new Map<string, () => void>();

  animate(frames: unknown, timing: unknown): this {
    this.moved.push({ frames, timing });
    return this;
  }

  addEventListener(kind: string, listener: () => void): void {
    this.heard.set(kind, listener);
  }

  getBoundingClientRect(): { top: number; bottom: number; height: number } {
    return { top: this.top, bottom: this.bottom, height: this.bottom - this.top };
  }

  scrollIntoView(): void {
    this.scrolled += 1;
  }

  click(): void {
    this.clicked += 1;
  }

  querySelector(): null {
    return null;
  }
}

/** A row as an outline draws one: named, marked, its line first and a block under it if open. */
class Row {
  id = "";
  block: Drawn | null = null;
  /** The row this one is drawn inside, as a tree in a repository is. */
  holder: Row | null = null;
  readonly dataset: Record<string, string>;
  readonly firstElementChild = new Drawn();
  readonly drawing = new Drawn();
  readonly marks = new Set<string>();
  readonly said = new Map<string, string>();
  readonly classList = {
    contains: (mark: string): boolean => this.marks.has(mark),
    toggle: (mark: string, on: boolean): void => {
      if (on) {
        this.marks.add(mark);
      } else {
        this.marks.delete(mark);
      }
    },
  };

  constructor(id: string) {
    this.dataset = { id };
  }

  get parentElement(): { closest: () => Row | null } {
    return { closest: () => this.holder };
  }

  setAttribute(name: string, value: string): void {
    this.said.set(name, value);
  }

  getAttribute(name: string): string | null {
    return this.said.get(name) ?? null;
  }

  querySelector(): Drawn | null {
    return this.block;
  }
}

/**
 * An outline of rows named `ids`, one named `a/b` drawn inside the row named `a`; what it tells
 * a screen reader, the marks on it, and the links a selector finds in it, which a case sets.
 */
function outlineOf(...ids: string[]) {
  const rows = ids.map((id) => new Row(id));
  ids.forEach((id, at) => {
    const within = id.split("/").slice(0, -1).join("/");
    nth(rows, at).holder = rows.find((each) => each.dataset["id"] === within) ?? null;
  });
  const said = new Map<string, string>();
  const marks = new Set<string>();
  const found = new Map<string, Drawn>();
  const outline = {
    querySelectorAll: () => rows,
    querySelector: (selector: string) => found.get(selector) ?? null,
    setAttribute: (name: string, value: string) => said.set(name, value),
    removeAttribute: (name: string) => said.delete(name),
    classList: {
      toggle: (mark: string, on: boolean) => (on ? marks.add(mark) : marks.delete(mark)),
    },
  };
  return { rows, said, marks, found, outline: outline as unknown as HTMLElement };
}

/** The row at `at` of `rows`, which the case drew. */
function nth(rows: readonly Row[], at: number): Row {
  const row = rows[at];
  assert.ok(row !== undefined, `the case drew no row ${at}`);
  return row;
}

/** Each scroll the window was asked for since it was last stood in. */
const scrolled: unknown[] = [];

/** Stands a window in: the theme's `arrive` and `ease`, and whether less motion is asked for. */
function windowed(theme: Readonly<Record<string, string>>, quiet: boolean): void {
  const root = { getPropertyValue: (name: string) => theme[name] ?? "" };
  scrolled.length = 0;
  Object.assign(globalThis, {
    document: { documentElement: root },
    getComputedStyle: (drawn: unknown) => (drawn instanceof Drawn ? drawn : root),
    matchMedia: () => ({ matches: quiet }),
    innerHeight: 800,
    scrollBy: (to: unknown) => scrolled.push(to),
  });
}

/** A theme's time and curve as its sheet says them, and as an animation is handed them. */
const THEME = { "--arrive": "180ms", "--ease": " ease-out " };
const TIMING = { duration: 180, easing: "ease-out" };

export { Drawn, nth, outlineOf, Row, scrolled, THEME, TIMING, windowed };

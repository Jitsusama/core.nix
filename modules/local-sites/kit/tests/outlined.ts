// An outline's rows and the window round them, standing in for a page's:
// what outline.test.ts and walk.test.ts try the kit's outline against.
// Each thing drawn keeps what was said of it and each way it was asked to
// move, so a case reads back what a browser would have shown, and each
// answers a selector as a browser does, for the few forms the kit asks,
// and refuses any other. So a case fails when the kit asks for the wrong
// element, or in words a browser would not take.

import assert from "node:assert/strict";

/** One step of a selector: what an element must be, and how it hangs from the step before. */
interface Step {
  /** Whether it must be a child of what the step before found, and not just inside it. */
  readonly child: boolean;
  /** Whether it must be the very element that was asked. */
  readonly scope: boolean;
  /** Whether it must be the last thing its parent holds. */
  readonly last: boolean;
  readonly tag: string | undefined;
  readonly marks: readonly string[];
  /** Each attribute it must carry, and the value where the selector says one. */
  readonly says: readonly (readonly [name: string, value: string | undefined])[];
}

// The forms the kit asks in: a tag, a class, an attribute bare or with a value, :scope and
// :last-child, tied by a space or a `>`. A value holding a quote or a backslash ends its string early, as
// it does in a browser, so a selector built from one is refused here too. A class, an
// attribute's name and a value in no quotes are each a name as a browser takes one bare: it
// opens with no digit and is no lone hyphen, so `[data-id=1]` is refused as it is there.
const NAME = String.raw`-?[A-Za-z_][\w-]*`;
const SAYS = String.raw`\[(${NAME})(?:=(?:"([^"\\]*)"|(${NAME})))?\]`;
const SIMPLE = new RegExp(String.raw`(:scope)|(:last-child)|([a-z]+)|\.(${NAME})|${SAYS}`, "gu");
const STEP = new RegExp(String.raw`\s*(>)?\s*((?:${SIMPLE.source})+)`, "uy");

/** The steps `selector` asks for, the outermost first; refused as a browser refuses a bad one. */
function stepsOf(selector: string): Step[] {
  const steps: Step[] = [];
  let at = 0;
  while (at < selector.length) {
    STEP.lastIndex = at;
    const [, child, simples] = STEP.exec(selector) ?? [];
    if (simples === undefined || (steps.length === 0 && child !== undefined)) {
      throw new SyntaxError(`'${selector}' is not a valid selector`);
    }
    at = STEP.lastIndex;
    const step = { scope: false, last: false, tag: undefined as string | undefined };
    const marks: string[] = [];
    const says: [string, string | undefined][] = [];
    for (const [, scope, last, tag, mark, name, quoted, bare] of simples.matchAll(SIMPLE)) {
      step.scope ||= scope !== undefined;
      step.last ||= last !== undefined;
      step.tag ??= tag;
      if (mark !== undefined) {
        marks.push(mark);
      }
      if (name !== undefined) {
        says.push([name, quoted ?? bare]);
      }
    }
    steps.push({ child: child !== undefined, ...step, marks, says });
  }
  return steps;
}

/** How a move was asked to go, of which the stand-in reads only whether it keeps its end. */
interface Timing {
  readonly fill?: string;
}

/** Something drawn: what it is, what it holds, what was said of it and each way it was moved. */
class Drawn {
  id = "";
  opacity = "1";
  top = 0;
  bottom = 0;
  scrolled = 0;
  clicked = 0;
  parent: Drawn | null = null;
  readonly tag: string;
  readonly kids: Drawn[] = [];
  readonly marks = new Set<string>();
  readonly said = new Map<string, string>();
  readonly moved: unknown[] = [];
  readonly heard = new Map<string, () => void>();
  /** How many of the ways it was asked to move were called off since. */
  stopped = 0;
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

  constructor(tag = "div", marks: readonly string[] = []) {
    this.tag = tag;
    for (const mark of marks) {
      this.marks.add(mark);
    }
  }

  get parentElement(): Drawn | null {
    return this.parent;
  }

  get firstElementChild(): Drawn | null {
    return this.kids[0] ?? null;
  }

  /** What its data- attributes say, by the names a script reads them by. */
  get dataset(): Record<string, string> {
    const data = [...this.said].filter(([name]) => name.startsWith("data-"));
    return Object.fromEntries(data.map(([name, value]) => [name.slice("data-".length), value]));
  }

  /** The last frame it's held at: that of a move that keeps its end and wasn't called off. */
  get held(): unknown {
    const moves = this.moved.slice(this.stopped) as { frames: unknown[]; timing: Timing }[];
    return moves.findLast((each) => each.timing.fill === "forwards")?.frames.at(-1);
  }

  /** Draws `kids` inside this, after what it holds, each taken from wherever it was drawn. */
  append(...kids: Drawn[]): void {
    for (const kid of kids) {
      kid.remove();
      kid.parent = this;
      this.kids.push(kid);
    }
  }

  /** Draws this no more, with all it holds. */
  remove(): void {
    this.parent?.kids.splice(this.parent.kids.indexOf(this), 1);
    this.parent = null;
  }

  /** Draws nothing inside this any more. */
  empty(): void {
    for (const kid of [...this.kids]) {
      kid.remove();
    }
  }

  setAttribute(name: string, value: string): void {
    this.said.set(name, value);
  }

  getAttribute(name: string): string | null {
    return this.said.get(name) ?? null;
  }

  removeAttribute(name: string): void {
    this.said.delete(name);
  }

  /** Whether this is what the step at `at` of `steps` asks for, hung as the steps before say. */
  #fits(steps: readonly Step[], at: number, asked: Drawn): boolean {
    const step = steps[at];
    const is =
      step !== undefined &&
      (!step.scope || this === asked) &&
      (!step.last || this.parent?.kids.at(-1) === this) &&
      (step.tag === undefined || step.tag === this.tag) &&
      step.marks.every((mark) => this.marks.has(mark)) &&
      step.says.every(([name, value]) =>
        value === undefined ? this.said.has(name) : this.said.get(name) === value,
      );
    if (!is || at === 0) {
      return is;
    }
    for (let up = this.parent; up !== null; up = step.child ? null : up.parent) {
      if (up.#fits(steps, at - 1, asked)) {
        return true;
      }
    }
    return false;
  }

  /** Everything drawn inside this, in the order a reader meets it. */
  #inside(): Drawn[] {
    return this.kids.flatMap((kid) => [kid, ...kid.#inside()]);
  }

  querySelectorAll(selector: string): Drawn[] {
    const steps = stepsOf(selector);
    return this.#inside().filter((each) => each.#fits(steps, steps.length - 1, this));
  }

  querySelector(selector: string): Drawn | null {
    return this.querySelectorAll(selector)[0] ?? null;
  }

  closest(selector: string): Drawn | null {
    const steps = stepsOf(selector);
    for (let at: Drawn | null = this; at !== null; at = at.parent) {
      if (at.#fits(steps, steps.length - 1, this)) {
        return at;
      }
    }
    return null;
  }

  animate(frames: unknown, timing: unknown): this {
    this.moved.push({ frames, timing });
    return this;
  }

  /** Calls off every way it was asked to move, and tells whoever listens, as a browser does. */
  cancel(): void {
    this.stopped = this.moved.length;
    this.heard.get("cancel")?.();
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
}

/** A row as an outline draws one: a treeitem named by its data-id, its own line first in it. */
class Row extends Drawn {
  readonly line = new Drawn("a", ["line"]);
  /** The drawing on its line, which a page may say is the part of it that steps back. */
  readonly drawing = new Drawn("span");

  constructor(id: string) {
    super("div");
    this.said.set("role", "treeitem");
    this.said.set("data-id", id);
    this.line.append(this.drawing);
    this.append(this.line);
  }

  /** The block under its line, which holds what it's opened to; none while it's shut. */
  get block(): Drawn | null {
    return this.kids.find((each) => each.said.get("role") === "group") ?? null;
  }

  set block(block: Drawn | null) {
    if (block !== this.block) {
      this.block?.remove();
    }
    if (block !== null && block.parent !== this) {
      block.said.set("role", "group");
      this.append(block);
    }
  }
}

/** The id of the row that holds the one named `id`, as `a` holds `a/b`; none at the top. */
function holderOf(id: string): string | undefined {
  return id.includes("/") ? id.slice(0, id.lastIndexOf("/")) : undefined;
}

/**
 * An outline of rows named `ids`, one named `a/b` drawn in the block under the row named `a`,
 * which that gives it; what it tells a screen reader and the marks on it.
 */
function outlineOf(...ids: string[]) {
  const drawn = new Drawn();
  const rows = ids.map((id) => new Row(id));
  ids.forEach((id, at) => {
    const holder = rows[ids.indexOf(holderOf(id) ?? "")];
    if (holder === undefined) {
      drawn.append(nth(rows, at));
    } else {
      holder.block ??= new Drawn();
      holder.block.append(nth(rows, at));
    }
  });
  return { rows, said: drawn.said, marks: drawn.marks, outline: drawn as unknown as HTMLElement };
}

/** The ways out of `row`, drawn last in the block under it: a link wearing each of `keys`. */
function waysOf(row: Row, ...keys: string[]): Drawn[] {
  const ways = new Drawn("p", ["ways"]);
  const links = keys.map((key) => {
    const link = new Drawn("a");
    link.said.set("data-way", key);
    return link;
  });
  ways.append(...links);
  assert.ok(row.block !== null, "the case drew ways out of a row with no block under it");
  row.block.append(ways);
  return links;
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

export { Drawn, holderOf, nth, outlineOf, Row, scrolled, THEME, TIMING, waysOf, windowed };

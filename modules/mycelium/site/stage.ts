// The map as the page draws it: each cell a mark in the drawing, the lines
// between them on the canvas under it, the names beside the few marks that
// are named, and an opened cell's outline hung beside it with a thread to
// its name. A reading touches only the marks that changed, each keyed by
// its cell, so nothing under the reader moves unless something of it did.
// What is drawn where is scene.ts's; this writes it.

import { SQUARE_SIDE, wornOf } from "./buds.ts";
import type { Box, Frame } from "./layout.ts";
import type { Box as Plate } from "./lines.ts";
import { openedOf } from "./opened.ts";
import { type Inks, type Painting, paint, said } from "./paint.ts";
import { hung } from "./rows.ts";
import type { Named } from "./said.ts";
import {
  type Asked,
  type Came,
  type Lines,
  linesOf,
  type Scene,
  type Shown,
  saidOf,
  shownOf,
  walkedOf,
} from "./scene.ts";
import { clearings, type Hung, hangOf, leaderOf, roomOf, stacked } from "./view.ts";
import type { Reached } from "./walk.ts";
import { RING_LENGTH } from "./web.ts";
import { described } from "./words.ts";
import { clearedAt } from "./zoom.ts";

const SVG = "http://www.w3.org/2000/svg";

/** The sprig that marks where the keys are, as the home draws it, 22 by 14. */
const SPRIG =
  '<path d="M1 7h12" stroke-width="1.6" stroke-linecap="round" fill="none"/>' +
  '<path d="M13 7c2-4 5-6 8-6-1 4-4 6-8 6zM13 7c2 4 5 6 8 6-1-4-4-6-8-6z" stroke="none"/>';

/** How far over the foot's line an opened cell's outline ends at the lowest, in px. */
const FOOT_GAP = 12;

/**
 * How wide the hair from a mark to a name stood off it is drawn, in px, and how wide the
 * ground's colour is drawn under it, so a hair is told from the web's lines it crosses.
 */
const HAIR = 0.75;
const HAIR_GROUND = 4.75;

/** What the map is called, to a screen reader, once it holds a mark. */
const MAP_NAME = "Your cells, each set where its talk puts it";

/** The parts of the page the map is drawn in. */
interface Parts {
  readonly map: HTMLElement;
  readonly canvas: HTMLCanvasElement;
  readonly cells: SVGGElement;
  readonly names: SVGGElement;
  readonly measure: SVGGElement;
  readonly mask: SVGMaskElement;
  readonly hung: HTMLElement;
  /** An element set in each of the lines' inks, which the canvas reads its colours off. */
  readonly inks: Readonly<Record<keyof Inks, HTMLElement>>;
}

/** A canvas that says where its lines run, as the web-design skill's map probe asks one to. */
type SaysLines = HTMLCanvasElement & { lines?: () => { x: number; y: number }[][] };

/** An element of the drawing, made with `attributes`. */
function made(tag: string, attributes: Readonly<Record<string, string | number>>): SVGElement {
  const element = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, String(value));
  }
  return element;
}

/** The id a mark's element goes by, which the map names as where the keys are. */
function elementId(id: string): string {
  return `mark-${encodeURIComponent(id)}`;
}

/** How far a ring stands off its mark: one for needing him or being stuck, one for the keys. */
function ringsOf(phone: boolean): { readonly state: number; readonly here: number } {
  return phone ? { state: 2.6, here: 5.6 } : { state: 3.6, here: 7.6 };
}

/** The map, drawn. */
class Stage {
  readonly #parts: Parts;
  readonly #marks = new Map<string, SVGGElement>();
  readonly #widths = new Map<string, number>();
  /** The spot each standing name took, so it keeps it from one drawing to the next. */
  #kept = new Map<string, number>();
  /** The quiet names of a closer view as last drawn, which come closer with him. */
  #came: Came | undefined;
  #order = "";
  #painting: Painting = {
    strokes: [],
    plates: [],
    clearings: [],
    inks: { talk: "", tint: "", gold: "", wait: "" },
  };
  #shown = new Map<string, Shown>();
  #walked: readonly Reached[] = [];
  /** The ground as last cleared under the marks, so its mask is written only as it changes. */
  #cleared = "";

  /** Draws in `parts`, and has the canvas say its lines to whoever asks. */
  constructor(parts: Parts) {
    this.#parts = parts;
    const canvas: SaysLines = parts.canvas;
    canvas.lines = () => said(parts.canvas, this.#painting);
  }

  /** The marks as last drawn, by id: where each falls on screen. */
  get shown(): ReadonlyMap<string, Shown> {
    return this.#shown;
  }

  /**
   * The marks the keys walk as last drawn, each said unseen where a person can't see it:
   * the arrows land on none of those.
   */
  get walked(): readonly Reached[] {
    return this.#walked;
  }

  /** Forgets how wide each name draws, as when the faces arrive and words change width. */
  forgetWidths(): void {
    this.#widths.clear();
  }

  /** Draws `scene` whole: its marks, its lines, its names and what is open. */
  draw(scene: Scene): void {
    const shown = shownOf(scene);
    this.#shown = shown;
    // Where the outline hangs comes first, since a mark under it is one the keys pass by.
    const hang = this.#hang(scene);
    // The ground clears under an opened cell's outline and the head, and in a closer view
    // under the head alone, where the web would else run behind its words.
    const { frame } = scene;
    const cleared = hang === null ? clearedAt(frame, scene.view) : clearings(frame, hang);
    this.#walked = walkedOf(scene, shown, cleared);
    this.#drawMarks(scene, shown);
    const lines = linesOf(scene, shown);
    const named = scene.settled ? this.#drawNames(scene, { shown, lines, hang }) : [];
    if (!scene.settled) {
      this.#parts.names.replaceChildren();
    }
    this.#painting = {
      strokes: lines.strokes,
      rings: lines.rings,
      plates: named.map(({ box }): Plate => [box.x0, box.y0, box.x1 - box.x0, box.y1 - box.y0]),
      clearings: cleared,
      inks: this.#inks(),
    };
    const took = paint(this.#parts.canvas, this.#painting);
    this.#parts.canvas.dataset["strokes"] = String(lines.strokes.length);
    this.#parts.canvas.dataset["rings"] = String(lines.rings.length);
    this.#parts.canvas.dataset["paintMs"] = took.toFixed(1);
    this.#clear(frame, cleared);
    this.#drawOpened(scene, shown, hang);
  }

  /**
   * Writes the opened cell's outline and answers where it hangs, which
   * depends on how tall its words stand; none while nothing is open or the
   * view still glides.
   */
  #hang(scene: Scene): Hung | null {
    const { hung: panel } = this.#parts;
    const opened = scene.open === null ? undefined : openedOf(scene.web, scene.open);
    if (opened === undefined || !scene.settled || !this.#shown.has(scene.open ?? "")) {
      panel.hidden = true;
      return null;
    }
    const markup = hung(opened);
    if (panel.dataset["drawn"] !== markup) {
      panel.dataset["drawn"] = markup;
      panel.innerHTML = markup;
    }
    // Measuring lifts the cap, which throws a scrolled outline back to its top: the same
    // cell drawn again is put back where its reader had scrolled to.
    const named = `${opened.name}, opened`;
    const again = !panel.hidden && panel.getAttribute("aria-label") === named;
    const scrolled = again ? panel.scrollTop : 0;
    panel.setAttribute("aria-label", named);
    panel.hidden = false;
    panel.style.maxBlockSize = "";
    // It is as wide as its window gives it, set before it is measured, since how tall its
    // words stand depends on it; and it keeps clear of the foot's line as that stands now.
    const foot = this.#footRoom(scene.frame.height);
    panel.style.inlineSize = `${hangOf(scene.frame).wide}px`;
    const hang = hangOf(scene.frame, panel.offsetHeight, foot);
    panel.style.left = `${hang.x}px`;
    panel.style.top = `${hang.y}px`;
    // One taller than the window has room for scrolls inside itself.
    panel.style.maxBlockSize = `${scene.frame.height - hang.foot - hang.y}px`;
    panel.scrollTop = scrolled;
    return hang;
  }

  /**
   * How much of a window `height` tall the foot's line takes as it stands, with the gap an
   * outline keeps over it: a narrow window wraps the line to a second and a third, so its
   * room is measured where an outline is hung, never taken as one line's.
   */
  #footRoom(height: number): number {
    const foot = this.#parts.hung.ownerDocument.querySelector(".foot");
    return foot === null ? 0 : height - foot.getBoundingClientRect().top + FOOT_GAP;
  }

  /**
   * The inks the stylesheet gives the lines, each read as the colour an
   * element set in it resolves to, so the canvas follows the look.
   */
  #inks(): Inks {
    const { talk, tint, gold, wait } = this.#parts.inks;
    return {
      talk: getComputedStyle(talk).color,
      tint: getComputedStyle(tint).color,
      gold: getComputedStyle(gold).color,
      wait: getComputedStyle(wait).color,
    };
  }

  /** Writes each mark where it falls, making those that came and dropping those that went. */
  #drawMarks(scene: Scene, shown: ReadonlyMap<string, Shown>): void {
    const { cells, map } = this.#parts;
    for (const [id, element] of this.#marks) {
      if (!shown.has(id)) {
        element.remove();
        this.#marks.delete(id);
      }
    }
    const rings = ringsOf(scene.frame.phone);
    // What holds a mark, to the web-design skill's walk: an opened cell holds those of its
    // own the arrows reach, the ones in sight.
    const reached = new Set(
      this.#walked.filter((each) => each.unseen !== true).map((each) => each.id),
    );
    for (const [id, each] of shown) {
      let element = this.#marks.get(id);
      if (element === undefined) {
        element = made("g", {
          id: elementId(id),
          role: "option",
          "data-level": "cell",
        }) as SVGGElement;
        element.dataset["key"] = `c:${id}`;
        this.#marks.set(id, element);
      }
      this.#drawMark(element, each, {
        here: id === scene.cursor,
        within: scene.open !== null && reached.has(id) ? `c:${scene.open}` : null,
        rings,
      });
    }
    // The smallest first, so a busy mark is never hidden under a small one.
    const sorted = [...shown.values()].sort((one, other) => one.own - other.own);
    const order = sorted.map((each) => each.mark.id).join(" ");
    if (order !== this.#order) {
      this.#order = order;
      cells.replaceChildren(...sorted.flatMap((each) => this.#marks.get(each.mark.id) ?? []));
    }
    // A list with nothing in it is read out as a broken control, so the map is one,
    // and takes the keys, only once it holds a mark.
    if (shown.size > 0) {
      map.setAttribute("role", "listbox");
      map.setAttribute("aria-label", MAP_NAME);
      map.tabIndex = 0;
    } else {
      map.removeAttribute("role");
      map.removeAttribute("aria-label");
      map.removeAttribute("tabindex");
    }
    const here = scene.cursor === null ? undefined : this.#marks.get(scene.cursor);
    if (here === undefined) {
      map.removeAttribute("aria-activedescendant");
    } else {
      map.setAttribute("aria-activedescendant", here.id);
    }
    if (scene.open === null) {
      map.removeAttribute("data-within");
    } else {
      map.dataset["within"] = `c:${scene.open}`;
    }
  }

  /** Writes one mark: where it is, how large, how it stands, and whether the keys are on it. */
  #drawMark(
    element: SVGGElement,
    { mark, x, y, r, recedes }: Shown,
    at: {
      readonly here: boolean;
      readonly within: string | null;
      readonly rings: { state: number; here: number };
    },
  ): void {
    const standing = mark.cell?.standing;
    const asks = standing === "asks" && mark.cell?.receptor === false;
    const stuck = standing === "stuck";
    // A receptor's square is made at its size, which no view changes: only a window that
    // becomes a phone's, or a desk's again, where it is made anew.
    const square = mark.drawn === "receptor" ? r : "";
    const capped = mark.landed !== undefined;
    const key = [mark.drawn, square, asks, stuck, at.here, capped, mark.budded].join(" ");
    // A cap and a bud stand clear of every ring a mark may wear.
    const worn = wornOf(mark, r, Math.max(at.rings.state, at.rings.here));
    // How far out each part of a mark stands, by the class it is drawn in.
    const out: Readonly<Record<string, number>> = {
      hit: Math.max(r + 4, 9),
      cell: r,
      "asks-ring": r + at.rings.state,
      "stuck-ring": r + at.rings.state,
      "on-ring": r + at.rings.here,
    };
    element.setAttribute("transform", `translate(${x.toFixed(1)} ${y.toFixed(1)})`);
    element.setAttribute("class", `mark${recedes ? " recedes" : ""}`);
    element.setAttribute("aria-label", described(mark));
    if (at.here) {
      element.dataset["here"] = "";
    } else {
      element.removeAttribute("data-here");
    }
    if (at.within === null) {
      element.removeAttribute("data-within");
    } else {
      element.dataset["within"] = at.within;
    }
    const size = r.toFixed(2);
    if (element.dataset["drawn"] === key) {
      // The same mark at another size, as while the view goes closer: a wheel's turn resizes
      // every mark in sight, so each circle is resized where it is, and none is made again.
      for (const part of element.dataset["size"] === size
        ? []
        : element.querySelectorAll("circle")) {
        part.setAttribute("r", String(out[part.classList[0] ?? ""] ?? r));
      }
      for (const { name, d } of element.dataset["size"] === size ? [] : worn) {
        element.querySelector(`.${name}`)?.setAttribute("d", d);
      }
      element.dataset["size"] = size;
      return;
    }
    element.dataset["drawn"] = key;
    element.dataset["size"] = size;
    const side = r * SQUARE_SIDE;
    // The ring of a mark out of reach is cut in two by shares of its length (marks.css).
    const cut = mark.drawn === "unreached" ? { pathLength: RING_LENGTH } : {};
    const shape =
      mark.drawn === "receptor"
        ? made("rect", {
            class: "cell receptor",
            x: -side / 2,
            y: -side / 2,
            width: side,
            height: side,
            rx: 1.2,
          })
        : made("circle", { class: `cell ${mark.drawn}`, r, ...cut });
    const ring = (name: string): SVGElement => made("circle", { class: name, r: out[name] ?? r });
    const parts = [ring("hit"), shape];
    if (asks) {
      parts.push(ring("asks-ring"));
    }
    if (stuck) {
      parts.push(ring("stuck-ring"));
    }
    if (at.here) {
      parts.push(ring("on-ring"));
    }
    parts.push(...worn.map(({ name, d }) => made("path", { class: name, d })));
    element.replaceChildren(...parts);
  }

  /** How wide `asked` draws, its note with it, measured once for each. */
  #widthOf(asked: Asked, classes: string): number {
    const key = `${classes}|${asked.words}|${asked.note}`;
    let width = this.#widths.get(key);
    if (width === undefined) {
      const text = this.#text(asked, classes);
      this.#parts.measure.replaceChildren(text);
      // The box of its ink, which the room before a note is part of and its advance is not.
      width = (text as SVGTextElement).getBBox().width;
      this.#parts.measure.replaceChildren();
      this.#widths.set(key, width);
    }
    return width;
  }

  /** The words of a name as the drawing sets them: its name, then its note in its own colour. */
  #text(asked: Asked, classes: string): SVGElement {
    const text = made("text", { class: classes });
    text.textContent = asked.words;
    if (asked.note !== "") {
      const note = made("tspan", { class: asked.note === "stuck" ? "stuck" : "asks", dx: 8 });
      note.textContent = asked.note;
      text.append(note);
    }
    return text;
  }

  /**
   * Places and writes the names of `scene` (scene.ts's saidOf), answering each with the box
   * it takes: its words, the hair from its mark where it stands off it, and for the
   * cursor's own the sprig before it and the line of facts under it.
   */
  #drawNames(
    scene: Scene,
    { shown, lines, hang }: { shown: ReadonlyMap<string, Shown>; lines: Lines; hang: Hung | null },
  ): Named[] {
    const {
      said: names,
      kept,
      came,
    } = saidOf(scene, {
      shown,
      lines,
      room: hang === null ? null : roomOf(scene.frame, hang),
      kept: this.#kept,
      came: this.#came,
      wide: (asked, classes) => this.#widthOf(asked, classes),
    });
    [this.#kept, this.#came] = [kept, came];
    const hairs: SVGElement[] = [];
    const drawn: SVGElement[] = [];
    for (const { asked, named, classes, here, sub } of names) {
      const [x, y] = [named.x.toFixed(1), named.y.toFixed(1)];
      const text = this.#text(asked, classes);
      text.setAttribute("x", x);
      text.setAttribute("y", y);
      text.dataset["name"] = named.id;
      drawn.push(text);
      if (named.lead !== undefined) {
        const [[x1, y1], [x2, y2]] = named.lead;
        hairs.push(
          made("line", { class: "hair-ground", x1, y1, x2, y2, "stroke-width": HAIR_GROUND }),
          made("line", { class: "hair", x1, y1, x2, y2, "stroke-width": HAIR }),
        );
      }
      if (here) {
        const sprig = made("g", {
          class: "sprig",
          transform: `translate(${named.x - 24} ${named.y - 11}) scale(0.9)`,
        });
        sprig.innerHTML = SPRIG;
        drawn.push(sprig);
      }
      if (sub !== "") {
        const under = made("text", { class: "sub", x, y: (named.y + 17).toFixed(1) });
        under.textContent = sub;
        drawn.push(under);
      }
    }
    // A hair lies under every name, so the ground round a name's letters ends it cleanly.
    this.#parts.names.replaceChildren(...hairs, ...drawn);
    return names.map((each) => each.named);
  }

  /** Clears the ground of marks softly under each of `cleared`, as the lines' is cleared. */
  #clear(frame: Frame, cleared: readonly Box[]): void {
    const { mask, cells } = this.#parts;
    const key = JSON.stringify([frame.width, frame.height, cleared]);
    if (key === this.#cleared) {
      return;
    }
    this.#cleared = key;
    if (cleared.length === 0) {
      cells.removeAttribute("mask");
      return;
    }
    const whole = { x: 0, y: 0, width: frame.width, height: frame.height };
    mask.replaceChildren(
      made("rect", { ...whole, fill: "white" }),
      ...cleared.map((box) =>
        made("rect", {
          x: box.x0,
          y: box.y0,
          width: box.x1 - box.x0,
          height: box.y1 - box.y0,
          rx: 50,
          fill: "black",
          filter: "url(#soft)",
        }),
      ),
    );
    for (const [name, value] of Object.entries(whole)) {
      mask.setAttribute(name, String(value));
    }
    cells.setAttribute("mask", "url(#clear)");
  }

  /** Draws the thread from the opened cell to its outline's name, hung at `hang`. */
  #drawOpened(scene: Scene, shown: ReadonlyMap<string, Shown>, hang: Hung | null): void {
    const { names } = this.#parts;
    const { frame, open } = scene;
    const at = open === null ? undefined : shown.get(open);
    if (at === undefined || hang === null) {
      return;
    }
    const { path, end } = leaderOf(frame, hang, { x: at.x, y: at.y, off: at.r + 9 });
    const thread = [made("path", { class: "leader", d: path })];
    if (!stacked(frame)) {
      const sprig = made("g", { class: "sprig", transform: `translate(${end.x} ${end.y - 7})` });
      sprig.innerHTML = SPRIG;
      thread.push(sprig);
    }
    names.append(...thread);
  }
}

export type { Parts };
export { Stage };

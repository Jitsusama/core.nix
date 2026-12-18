// The map as the page draws it: each cell a mark in the drawing, the lines
// between them on the canvas under it, the names beside the few marks that
// are named, and an opened cell's outline hung beside it with a thread to
// its name. A reading touches only the marks that changed, each keyed by
// its cell, so nothing under the reader moves unless something of it did.
// A web of more marks than the page can keep an element each for is
// painted on the canvas instead, its marks with its lines (painted.ts),
// and only the mark the keys hold is an element. What is drawn where is
// scene.ts's; this writes it.

import { SQUARE_SIDE, wornOf } from "./buds.ts";
import { type DotInks, ringOf } from "./dots.ts";
import { Labels } from "./labels.ts";
import type { Box, Frame } from "./layout.ts";
import type { Box as Plate } from "./lines.ts";
import { made } from "./made.ts";
import { openedOf } from "./opened.ts";
import { markAt } from "./page.ts";
import { type Inks, type Painting, paint, said } from "./paint.ts";
import { Painted } from "./painted.ts";
import { hitOf, pointedAt } from "./pointed.ts";
import { hung } from "./rows.ts";
import { linesOf, type Scene, type Shown, shownOf, walkedOf } from "./scene.ts";
import { clearings, type Hung, hangOf, type View } from "./view.ts";
import type { Reached } from "./walk.ts";
import { RING_LENGTH } from "./web.ts";
import { described } from "./words.ts";
import { clearedAt } from "./zoom.ts";

/** How far over the foot's line an opened cell's outline ends at the lowest, in px. */
const FOOT_GAP = 12;

/** What the map is called, to a screen reader, once it holds a mark. */
const MAP_NAME = "Your cells, each set where its talk puts it";

/**
 * How many marks the map keeps an element each for: past it they are
 * painted (painted.ts). A day's 250 marks and a fleet's 131 are elements,
 * as they were drawn when Joel said yes to the map; at a thousand, which
 * he plans to keep, a key already took twice the 50 ms it may, most of it
 * the browser's own work on the elements.
 */
const ELEMENTS = 400;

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
  /** And one in each of the marks', for a web whose marks are painted. */
  readonly dotInks: Readonly<Record<keyof DotInks, HTMLElement>>;
}

/** A canvas that says where its lines run, as the web-design skill's map probe asks one to. */
type SaysLines = HTMLCanvasElement & { lines?: () => { x: number; y: number }[][] };

/**
 * The inks the stylesheet gives, each read as the colour an element set in
 * it resolves to, so the canvas follows the look.
 */
function inksOf<Ink extends string>(set: Readonly<Record<Ink, HTMLElement>>): Record<Ink, string> {
  const read = Object.entries<HTMLElement>(set).map(
    ([ink, element]) => [ink, getComputedStyle(element).color] as const,
  );
  return Object.fromEntries(read) as Record<Ink, string>;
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
  readonly #labels: Labels;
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
  /** The web as it is painted where its marks are too many to be elements, and whether they are. */
  readonly #painted: Painted;
  #paints: boolean;
  /** Where the glide under way goes, once its first drawing was asked for. */
  #toward: View | undefined;
  /** What is told once a drawing left unfinished is whole. */
  #whole: () => void = () => undefined;
  /** What answers which mark a point is on, made the first time a drawing is asked. */
  #pointed: ((x: number, y: number) => string | undefined) | undefined;

  /** Draws in `parts`, and has the canvas say its lines to whoever asks. */
  constructor(parts: Parts) {
    this.#parts = parts;
    const canvas: SaysLines = parts.canvas;
    canvas.lines = () => said(parts.canvas, this.#painting);
    this.#painted = new Painted(parts.canvas, () => this.#whole());
    this.#paints = false;
    this.#labels = new Labels(parts.names, parts.measure);
  }

  /** Tells `whole` each time a drawing that `draw` answered was unfinished has been finished. */
  whenWhole(whole: () => void): void {
    this.#whole = whole;
  }

  /**
   * The cell whose mark `event` is on: the element it landed on, and where
   * the marks are painted the mark under the pointer, the topmost of them.
   */
  markAt(event: Event): string | undefined {
    const on = markAt(event.target);
    if (on !== undefined || !this.#paints || !(event instanceof MouseEvent)) {
      return on;
    }
    const box = this.#parts.canvas.getBoundingClientRect();
    this.#pointed ??= pointedAt(this.#shown.values());
    return this.#pointed(event.clientX - box.left, event.clientY - box.top);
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
    this.#labels.forgetWidths();
  }

  /**
   * Draws `scene`: its marks, its lines, its names and what is open.
   * Answers whether it is drawn whole; a painted web may not be, and is
   * then finished a slice a frame (painted.ts), which `whenWhole` is told of.
   */
  draw(scene: Scene): boolean {
    const toward = scene.settled ? undefined : scene.glide?.to;
    const begins = toward !== undefined && toward !== this.#toward;
    this.#toward = toward;
    // A glide draws its first frame as it is asked for, in the key's own turn, and its
    // second before the screen is next painted. Only that one is seen, and of a painted
    // web a drawing is a walk of every mark, so the first is left undrawn.
    if (begins && this.#paints) {
      return false;
    }
    const shown = shownOf(scene);
    this.#shown = shown;
    this.#pointed = undefined;
    const paints = shown.size > ELEMENTS;
    if (this.#paints && !paints) {
      this.#painted.forget();
    }
    this.#paints = paints;
    // Where the outline hangs comes first, since a mark under it is one the keys pass by.
    const hang = this.#hang(scene);
    // The ground clears under an opened cell's outline and the head, and in a closer view
    // under the head alone, where the web would else run behind its words.
    const { frame } = scene;
    const cleared = hang === null ? clearedAt(frame, scene.view) : clearings(frame, hang);
    this.#walked = walkedOf(scene, shown, cleared);
    this.#drawMarks(scene, shown);
    // A painted web mid-glide asks for its lit lines alone, never for every line weighed.
    const lines = scene.settled || !paints ? linesOf(scene, shown) : undefined;
    const named =
      scene.settled && lines !== undefined ? this.#labels.draw(scene, { shown, lines, hang }) : [];
    if (!scene.settled) {
      this.#labels.clear();
    }
    const plates = named.map(
      ({ box }): Plate => [box.x0, box.y0, box.x1 - box.x0, box.y1 - box.y0],
    );
    const inks: Inks = inksOf(this.#parts.inks);
    if (lines !== undefined) {
      const { strokes, rings, barbs } = lines;
      this.#painting = { strokes, rings, barbs, plates, clearings: cleared, inks };
      this.#parts.canvas.dataset["strokes"] = String(strokes.length);
      this.#parts.canvas.dataset["rings"] = String(rings.length);
      this.#parts.canvas.dataset["barbs"] = String(barbs.length);
      // Painted, a cap or a bud is no element to count, so the canvas says how many wear one.
      const marks = [...shown.values()].map((each) => each.mark);
      this.#parts.canvas.dataset["caps"] = String(
        marks.filter((m) => m.landed !== undefined).length,
      );
      this.#parts.canvas.dataset["buds"] = String(marks.filter((m) => m.budded === true).length);
    }
    const began = performance.now();
    let whole = true;
    if (paints) {
      const dotInks: DotInks = inksOf(this.#parts.dotInks);
      const rings = ringsOf(frame.phone);
      const [out, furthest] = [rings.state, Math.max(rings.state, rings.here)];
      const marks = { dotInks, out, furthest };
      whole = this.#painted.draw({ scene, shown, plates, clearings: cleared, inks, ...marks });
    } else {
      paint(this.#parts.canvas, this.#painting);
    }
    this.#parts.canvas.dataset["paintMs"] = (performance.now() - began).toFixed(1);
    // Painted, the marks are cleared on the canvas with the lines: the one element left is
    // the mark the keys hold, and a soft mask over it is a blur the browser makes again in
    // each frame it moves.
    this.#clear(frame, paints ? [] : cleared);
    this.#labels.thread(scene, shown, hang);
    return whole;
  }

  /**
   * Writes the opened cell's outline and answers where it hangs, which
   * depends on how tall its words stand; none while nothing is open or the
   * view still glides.
   */
  #hang(scene: Scene): Hung | null {
    const { hung: panel } = this.#parts;
    // Read only at rest: a glide's frames hang nothing, and reading it is a walk of the web.
    const shut = scene.open === null || !scene.settled || !this.#shown.has(scene.open);
    const opened = shut || scene.open === null ? undefined : openedOf(scene.web, scene.open);
    if (opened === undefined) {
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
   * Writes each mark where it falls, making those that came and dropping
   * those that went. Of a painted web only the mark the keys hold is
   * written, and only its rings: it is what a screen reader is told the
   * keys are on, and its ring is the map's focus.
   */
  #drawMarks(scene: Scene, every: ReadonlyMap<string, Shown>): void {
    const { cells, map } = this.#parts;
    const held = scene.cursor === null ? undefined : every.get(scene.cursor);
    const kept = held === undefined ? [] : [[held.mark.id, held] as const];
    const shown: ReadonlyMap<string, Shown> = this.#paints ? new Map(kept) : every;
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
      this.#walked
        .filter((each) => each.unseen !== true && shown.has(each.id))
        .map((each) => each.id),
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
        of: this.#paints ? every.size : null,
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
    // and takes the keys, only once it holds a mark; painted, with no mark held, it is
    // a group that takes them.
    if (every.size > 0) {
      map.setAttribute("role", shown.size > 0 ? "listbox" : "group");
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
      /** Of a painted web: how many marks it holds, of which this is the one written. */
      readonly of: number | null;
    },
  ): void {
    const painted = at.of !== null;
    const state = painted ? "" : ringOf(mark);
    const [asks, stuck] = [state === "asks", state === "stuck"];
    // A receptor's square is made at its size, which no view changes: only a window that
    // becomes a phone's, or a desk's again, where it is made anew.
    const square = mark.drawn === "receptor" ? r : "";
    const capped = mark.landed !== undefined;
    const key = [mark.drawn, square, asks, stuck, at.here, capped, mark.budded, painted].join(" ");
    // A cap and a bud stand clear of every ring a mark may wear; painted, they are on the
    // canvas with the mark's shape.
    const worn = painted ? [] : wornOf(mark, r, Math.max(at.rings.state, at.rings.here));
    // How far out each part of a mark stands, by the class it is drawn in.
    const out: Readonly<Record<string, number>> = {
      hit: hitOf(r),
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
    if (at.of === null) {
      element.removeAttribute("aria-setsize");
    } else {
      element.setAttribute("aria-setsize", String(at.of));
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
    // Painted, its shape is on the canvas with its ring for needing him or being stuck.
    const parts = painted ? [ring("hit")] : [ring("hit"), shape];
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
}

export type { Parts };
export { Stage };

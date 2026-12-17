// The names as the page writes them: the few marks that are named, each
// with the hair from its mark where it stands off it, the sprig before the
// one the keys are on and the line of facts under it, and the thread from
// an opened cell to its outline. Which names are said and where is
// scene.ts's; this measures how wide each draws, once, and writes them.

import { made } from "./made.ts";
import type { Named } from "./said.ts";
import { type Asked, type Came, type Lines, type Scene, type Shown, saidOf } from "./scene.ts";
import { type Hung, leaderOf, roomOf, stacked } from "./view.ts";

/** The sprig that marks where the keys are, as the home draws it, 22 by 14. */
const SPRIG =
  '<path d="M1 7h12" stroke-width="1.6" stroke-linecap="round" fill="none"/>' +
  '<path d="M13 7c2-4 5-6 8-6-1 4-4 6-8 6zM13 7c2 4 5 6 8 6-1-4-4-6-8-6z" stroke="none"/>';

/**
 * How wide the hair from a mark to a name stood off it is drawn, in px, and how wide the
 * ground's colour is drawn under it, so a hair is told from the web's lines it crosses.
 */
const HAIR = 0.75;
const HAIR_GROUND = 4.75;

/** What the names of a drawing are placed among. */
interface Among {
  readonly shown: ReadonlyMap<string, Shown>;
  readonly lines: Lines;
  readonly hang: Hung | null;
}

/** The names of the map, written in `names` and measured in `measure`. */
class Labels {
  readonly #names: SVGGElement;
  readonly #measure: SVGGElement;
  readonly #widths = new Map<string, number>();
  /** The spot each standing name took, so it keeps it from one drawing to the next. */
  #kept = new Map<string, number>();
  /** The quiet names of a closer view as last drawn, which come closer with him. */
  #came: Came | undefined;

  /** Writes in `names`, and measures in `measure`, which nothing shows. */
  constructor(names: SVGGElement, measure: SVGGElement) {
    this.#names = names;
    this.#measure = measure;
  }

  /** Forgets how wide each name draws, as when the faces arrive and words change width. */
  forgetWidths(): void {
    this.#widths.clear();
  }

  /** Takes every name down, as while the view is on the move. */
  clear(): void {
    if (this.#names.childElementCount > 0) {
      this.#names.replaceChildren();
    }
  }

  /** How wide `asked` draws, its note with it, measured once for each. */
  #widthOf(asked: Asked, classes: string): number {
    const key = `${classes}|${asked.words}|${asked.note}`;
    let width = this.#widths.get(key);
    if (width === undefined) {
      const text = this.#text(asked, classes);
      this.#measure.replaceChildren(text);
      // The box of its ink, which the room before a note is part of and its advance is not.
      width = (text as SVGTextElement).getBBox().width;
      this.#measure.replaceChildren();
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
  draw(scene: Scene, { shown, lines, hang }: Among): Named[] {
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
    this.#names.replaceChildren(...hairs, ...drawn);
    return names.map((each) => each.named);
  }

  /** Draws the thread from the opened cell to its outline's name, hung at `hang`. */
  thread(scene: Scene, shown: ReadonlyMap<string, Shown>, hang: Hung | null): void {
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
    this.#names.append(...thread);
  }
}

export { Labels };

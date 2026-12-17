// What the page's script reads of the page itself: each part it is written
// with, found once and held to its kind, the window as the web is laid out
// in it, and each change to that window.

import type { Frame } from "./layout.ts";
import type { Parts } from "./stage.ts";
import type { TalkParts } from "./talking.ts";
import type { WorkParts } from "./work.ts";

/** A window narrower than this is a phone's: its marks smaller, its names fewer. */
const PHONE_UNDER = 640;

/** The element matching `selector`, of the kind the page is written with. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the map is drawn in`);
  }
  return found;
}

/** The parts of the page the map is drawn in: `map` itself, and `hung` from it what is open. */
function mapParts(map: HTMLElement, hung: HTMLElement): Parts {
  return {
    map,
    canvas: element("#lines", HTMLCanvasElement),
    cells: element("#cells", SVGGElement),
    names: element("#names", SVGGElement),
    measure: element("#measure", SVGGElement),
    mask: element("#clear", SVGMaskElement),
    hung,
    inks: {
      talk: element(".ink-talk", HTMLElement),
      tint: element(".ink-tint", HTMLElement),
      gold: element(".ink-gold", HTMLElement),
      wait: element(".ink-wait", HTMLElement),
    },
    dotInks: {
      strong: element(".ink-strong", HTMLElement),
      ground: element(".ink-ground", HTMLElement),
      muted: element(".ink-muted", HTMLElement),
      gold: element(".ink-gold", HTMLElement),
      person: element(".ink-person", HTMLElement),
      alert: element(".ink-alert", HTMLElement),
    },
  };
}

/** The cell whose mark `target` is on, by its id. */
function markAt(target: EventTarget | null): string | undefined {
  const mark = target instanceof Element ? target.closest<SVGElement>("[data-key]") : null;
  return mark?.dataset["key"]?.slice(2);
}

/**
 * The window as the web is laid out in it: the page's own width, which a
 * scrollbar's kept gutter makes narrower than the window's, its height,
 * where the head's words start and end, and how far right their ink
 * reaches.
 */
function frameOf(): Frame {
  const [heading, sentence] = [
    element("#title", HTMLHeadingElement),
    element(".purpose", HTMLParagraphElement),
  ];
  const [title, purpose] = [heading.getBoundingClientRect(), sentence.getBoundingClientRect()];
  const width = element(".page", HTMLDivElement).clientWidth;
  /** How far right the ink of `words` reaches, short of the line it is set in. */
  const inked = (words: Element): number => {
    const ink = document.createRange();
    ink.selectNodeContents(words);
    return ink.getBoundingClientRect().right;
  };
  return {
    width,
    height: document.documentElement.clientHeight,
    phone: width < PHONE_UNDER,
    words: {
      left: title.left,
      right: Math.max(title.right, purpose.right),
      bottom: purpose.bottom,
      inked: Math.max(inked(heading), inked(sentence)),
    },
  };
}

/** What the page does as its window changes. */
interface Changes {
  /** The window was resized: told once a frame. */
  readonly resized: () => void;
  /** Faces of the page's arrived, so words draw at other widths: told for each that come. */
  readonly faces: () => void;
  /** The look changed, by the system or by the switch in `keys`, so the inks did. */
  readonly look: () => void;
  readonly keys: HTMLElement;
}

/** Tells the page of each change to its window: its size, its faces and its look. */
function windowChanges({ resized, faces, look, keys }: Changes): void {
  let asked: number | undefined;
  globalThis.addEventListener("resize", () => {
    if (asked === undefined) {
      asked = requestAnimationFrame(() => {
        asked = undefined;
        resized();
      });
    }
  });
  document.fonts.ready.then(faces).catch(() => undefined);
  // A face first asked for by words drawn later, as a name's italic note is, arrives later.
  document.fonts.addEventListener("loadingdone", faces);
  globalThis.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", look);
  // Once the switch has set the look, which it does as this is heard.
  keys.addEventListener("change", () => globalThis.setTimeout(look, 0));
}

/**
 * Says in the sheet how tall `foot` stands, as `--foot-stands`, so the list of keys
 * stands clear of it: this page alone pins its foot to the window's bottom (site.css).
 */
function footStands(foot: HTMLElement): void {
  new ResizeObserver(() => {
    document.documentElement.style.setProperty("--foot-stands", `${foot.offsetHeight}px`);
  }).observe(foot);
}

/** Whether the reader asks for less motion, so nothing glides. */
function still(): boolean {
  return globalThis.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/**
 * Every part of the page its script holds by name: the map and what hangs from it, the
 * outline in its place, the foot's line and its words, the list of keys, and what each
 * line and scale of the page is written with.
 */
function pageParts() {
  const [map, hung] = [element("#web", HTMLDivElement), element("#opened", HTMLElement)];
  return {
    map,
    hung,
    drawn: mapParts(map, hung),
    tree: element("#outline", HTMLDivElement),
    asof: element("#asof", HTMLSpanElement),
    foot: element(".foot", HTMLParagraphElement),
    keys: element("#keys", HTMLDivElement),
    outlineWay: element("#outline-way", HTMLButtonElement),
    sproutWay: element("#sprout-way", HTMLButtonElement),
    nearWay: element("#near-way", HTMLButtonElement),
    farWay: element("#far-way", HTMLButtonElement),
    // The scale of the view's steps, and of the day with the turn of the title that says it.
    scale: element("#scale", HTMLElement),
    day: { scale: element("#day", HTMLElement), turn: element("#title em", HTMLElement) },
    find: [element("#finding", HTMLParagraphElement), element("#find", HTMLInputElement)],
    talk: {
      line: element("#talking", HTMLFormElement),
      words: element("#talk", HTMLInputElement),
      to: element("#talk-to", HTMLSpanElement),
    } satisfies TalkParts,
    work: {
      line: element("#sprouting", HTMLFormElement),
      words: element("#sprout", HTMLInputElement),
      fromLine: element("#sprout-from-line", HTMLLabelElement),
      from: element("#sprout-from", HTMLInputElement),
      fromWords: element("#sprout-from-words", HTMLSpanElement),
    } satisfies WorkParts,
  } as const;
}

/**
 * Puts the outline in the map's place when `shown`, or the map back in its own, and says
 * on the way between them which the other is.
 */
function turnTo(parts: ReturnType<typeof pageParts>, shown: boolean): void {
  if (shown) {
    document.documentElement.dataset["view"] = "outline";
  } else {
    document.documentElement.removeAttribute("data-view");
  }
  parts.tree.hidden = !shown;
  parts.map.hidden = shown;
  // An opened cell's outline hangs from the map, so it goes with it, and is drawn again with it.
  parts.hung.hidden = true;
  parts.outlineWay.firstChild?.replaceWith(shown ? "As a map " : "As an outline ");
}

/** A key that is the browser's by itself: Shift, and a function key, as F5 is. */
const BROWSERS = /^(Shift|F\d+)$/u;

/**
 * Whether `event` is the browser's own and no act on the map: a key held with another,
 * or a function key, as either way of loading the page again is.
 */
function browsers(event: Event): boolean {
  return (
    event instanceof KeyboardEvent &&
    (event.altKey || event.ctrlKey || event.metaKey || BROWSERS.test(event.key))
  );
}

export {
  browsers,
  element,
  footStands,
  frameOf,
  mapParts,
  markAt,
  pageParts,
  still,
  turnTo,
  windowChanges,
};

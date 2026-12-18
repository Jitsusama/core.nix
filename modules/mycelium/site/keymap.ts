// What each key does, on the map and in the outline standing in its place.
// The keys that walk the outline are every outline's, the kit's;
// on the map the arrows and their letters walk its marks, Return goes in,
// plus and minus step the view and Escape lets go. The brackets step the
// day, earlier and later, on the map and in the outline alike. What each
// of those does is the page's (site.ts), which hands it over here; this
// says which key does it, and where.

import { type Action, type Actions, listen, type Pressed } from "../../local-sites/kit/keys.ts";
import { type Layer, minus } from "../../local-sites/kit/walk.ts";

/** The keys that walk the map's marks: the arrows, and h, j, k and l. */
const WALKS = ["ArrowDown", "j", "ArrowUp", "k", "ArrowRight", "l", "ArrowLeft", "h"] as const;

/** What the page does at its keys. */
interface Doing {
  /** Whether the outline stands in the map's place. */
  readonly outlined: () => boolean;
  /** Walks the cursor one step `key`'s way among the map's marks. */
  readonly walk: (key: string) => void;
  /** Opens the cell a key acts on, or shuts it when it is the one open. */
  readonly press: () => void;
  /** Goes a step closer, or one back out. */
  readonly nearer: (closer?: boolean) => void;
  /** Shows the whole web again. */
  readonly whole: () => void;
  /** What minus steps out of on the map, a layer a press, before it goes up. */
  readonly layers: readonly Layer[];
  /** Lets go on the map: of a name being found, then of what the keys hold. */
  readonly letGo: () => void;
  /** Plays the day `spans` steps of ten minutes on, earlier where under none. */
  readonly play: (spans: number) => void;
  /** Hides the map's names, or brings them back. */
  readonly names: () => void;
  /** The keys that walk the outline. */
  readonly rows: Actions;
  /** Opens the next cell that needs him. */
  readonly nextNeeding: () => void;
  /** Follows the way out wearing `key` on what is open. */
  readonly way: (key: string) => void;
  /** Shows new work's line. */
  readonly work: () => void;
  /** Turns between the map and the outline. */
  readonly turn: () => void;
  /** Shows the find's line. */
  readonly find: () => void;
}

/** How many steps of ten minutes a brace plays the day: an hour. */
const HOUR = 6;

/** The keys that pick a choice of a cell that asks, one for each the map offers. */
const PICKS = ["1", "2", "3", "4", "5", "6", "7", "8", "9"] as const;

/** What `key` does among `held`, and nothing where they hold none, which leaves it to the browser. */
const keyOf = (held: Actions, key: string, pressed?: Pressed): unknown =>
  Object.hasOwn(held, key) ? held[key]?.(pressed) : false;

/** Every key of the page with what it does. */
function keysOf(doing: Doing): Actions {
  /** The keys the map itself answers: the arrows and h, j, k and l walk its marks. */
  const onMap: Actions = {
    ...Object.fromEntries(WALKS.map((key) => [key, () => doing.walk(key)])),
    Enter: doing.press,
    "+": () => doing.nearer(),
    "=": () => doing.nearer(),
    "0": doing.whole,
    "-": minus(...doing.layers),
    Escape: doing.letGo,
    // The map as its marks alone, and its names back (bare.ts); the foot says which.
    m: doing.names,
  };
  // The keys that walk the outline are every outline's, the kit's, but minus, which shuts new
  // work's line first. On the map h and l are its left and right arrows, so they are here too.
  const inOutline: Actions = {
    ...doing.rows,
    h: (pressed) => keyOf(doing.rows, "ArrowLeft", pressed),
    l: (pressed) => keyOf(doing.rows, "ArrowRight", pressed),
  };
  /** What `key` does where the reader is: on the map, or in the outline standing in its place. */
  const where =
    (key: string): Action =>
    (pressed) =>
      keyOf(doing.outlined() ? inOutline : onMap, key, pressed);
  return {
    ...Object.fromEntries(
      [...Object.keys(onMap), ...Object.keys(inOutline)].map((key) => [key, where(key)]),
    ),
    n: doing.nextNeeding,
    // The day played back (playing.ts), in the map and in the outline, which lists the
    // moment shown: a bracket goes ten minutes earlier or later, as Vim's go to what lies
    // before and after, and a brace an hour.
    "[": () => doing.play(-1),
    "]": () => doing.play(1),
    "{": () => doing.play(-HOUR),
    "}": () => doing.play(HOUR),
    o: () => doing.way("o"),
    t: () => doing.way("t"),
    // Its window's key on a cell that is open, as the drawing has it, so here g goes to no
    // first row as it does on an outline alone: Home does.
    g: () => doing.way("g"),
    c: () => doing.way("c"),
    // What he does to the session a cell that is open is, each by its key (acting.ts): a
    // paused one's p resumes it and a parked one's z wakes it, and x and w ask twice.
    p: () => doing.way("p"),
    z: () => doing.way("z"),
    x: () => doing.way("x"),
    w: () => doing.way("w"),
    // A cell that asks is answered by its choice's place, pressed twice; 0 is the map's own.
    ...Object.fromEntries(PICKS.map((key) => [key, () => doing.way(key)])),
    s: doing.work,
    ".": doing.turn,
    "/": doing.find,
  };
}

/** Hears the page's keys, each doing what `doing` says, with `help` the list of keys. */
function hearKeys(help: HTMLDivElement, doing: Doing): void {
  listen({
    help,
    actions: keysOf(doing),
    // A row's line is the cursor's, not a control of its own; a link among a cell's rows or its
    // ways out is, and so are the words at the foot.
    answersAt: (target) => {
      const control = target.closest("a, button, select, summary");
      return control === null || control.matches("#outline :is(.line, .kid, .cells a)");
    },
  });
}

export type { Doing };
export { hearKeys };

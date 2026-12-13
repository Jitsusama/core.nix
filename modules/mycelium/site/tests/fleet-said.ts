// The made-up fleet's names as the map says them (fleet-names.test.ts and
// marks-first.test.ts): the windows his desk has and a phone's, each word as
// wide as its letters, and each name with what it stands among, read through
// the page's own naming from the web to each name's box and its hair.

import assert from "node:assert/strict";
import { type Frame, laidOut } from "../layout.ts";
import { type Came, linesOf, type Saying, type Scene, saidOf, shownOf } from "../scene.ts";
import { type View, WHOLE } from "../view.ts";
import { bodiesOf, springsOf, type Web, webOf } from "../web.ts";
import { fleet } from "./fleet-read.ts";

const made = fleet();
const web = webOf(made.now);
assert.ok(web);

/**
 * His desk's two windows, the head's words where the page sets them, and the narrowest
 * window the page calls a desk, where the hairs ran longest; and a phone's.
 */
const WIDE: Frame = {
  width: 1728,
  height: 1000,
  phone: false,
  words: { left: 24, right: 520, bottom: 165 },
};
const DESK: Frame = { ...WIDE, width: 1280, height: 800 };
const NARROW: Frame = { ...WIDE, width: 1024, height: 700 };
const PHONE: Frame = {
  width: 390,
  height: 844,
  phone: true,
  words: { left: 23, right: 367, bottom: 150 },
};
/**
 * Each desk's window, and how many of the nine that need him it says in words at the
 * least, the keys on none of them: every one, those with no clear place laid by their
 * marks or stood off them, but at the narrowest desk one, which has no place that is
 * over no mark, by no mark but its own and a line's room from every name.
 */
const DESKS = [
  ["1728 by 1000", WIDE, 9],
  ["1280 by 800", DESK, 9],
  ["1024 by 700", NARROW, 8],
] as const;
/** How far above the ground's foot a name's box ends, where the map thins out (said.ts). */
const THINS = 22;

/** How wide words draw, near enough: the serif at 7.2 px a letter, the mono at 7.5. */
const wide = (asked: { words: string; note: string }, classes: string): number =>
  (classes === "sub" ? 7.5 : 7.2) * asked.words.length +
  (asked.note === "" ? 0 : 8 + 6.4 * asked.note.length);

/** Each window's laying of a web, made once: the same marks in the same window lie the same. */
const LAID = new Map<string, ReturnType<typeof laidOut>>();

/** What one drawing of the names hands the next: the spots kept, and the names that came closer. */
interface Carried {
  readonly kept: ReadonlyMap<string, number>;
  readonly came?: Came | undefined;
  /** The cell opened in this drawing, if one is. */
  readonly open?: string | null;
}

/** What a drawing of the fleet's names is of: the window, the view, the keys' cell, the web. */
interface Asking {
  readonly frame: Frame;
  readonly view: View;
  readonly cursor: string | null;
  readonly of: Web | undefined;
}

/**
 * The fleet's names as said in `frame`, in `view`, with what they stand among, and what
 * that drawing carries to the next (`told`).
 */
function said(
  frame: Frame,
  view: View = WHOLE,
  cursor: string | null = made.cursor,
  of: Web | undefined = web,
) {
  return drawn({ frame, view, cursor, of }, { kept: new Map() });
}

/** The fleet's own names as `said`, where the drawing before this one `carried` what it told. */
function carrying(frame: Frame, view: View, cursor: string | null, carried: Carried) {
  return drawn({ frame, view, cursor, of: web }, carried);
}

/** A drawing of the names `asking` says, after one that `carried` its spots and its names. */
function drawn({ frame, view, cursor, of }: Asking, carried: Carried) {
  assert.ok(of);
  const key = `${frame.width} ${frame.height} ${of === web}`;
  const places = LAID.get(key) ?? laidOut(bodiesOf(of, frame.phone), springsOf(of), frame);
  LAID.set(key, places);
  const scene: Scene = {
    web: of,
    places,
    frame,
    view,
    open: carried.open ?? null,
    cursor,
    found: null,
    settled: true,
  };
  const shown = shownOf(scene);
  const lines = linesOf(scene, shown);
  const { kept, came } = carried;
  const told = saidOf(scene, { shown, lines, room: null, kept, came, wide });
  return { names: told.said, shown, lines, places, scene, told };
}

/** `names` as their boxes and hairs, each called by its words. */
const stoodOf = (names: readonly Saying[]) =>
  names.map(({ asked, named }) =>
    named.lead === undefined
      ? { id: asked.words, box: named.box }
      : { id: asked.words, box: named.box, lead: named.lead },
  );

/**
 * The marks of `shown` that lie under `box`, each as wide as it is drawn, the ring of one
 * that needs him with it: 3.6 px off its edge and 2.25 wide (stage.ts, site.css).
 */
const marksUnder = (
  shown: ReturnType<typeof said>["shown"],
  box: { x0: number; y0: number; x1: number; y1: number },
) =>
  [...shown.values()].filter((mark) => {
    const r = mark.r + (mark.mark.cell?.standing === "asks" ? 3.6 + 2.25 / 2 : 0);
    return mark.x + r > box.x0 && mark.x - r < box.x1 && mark.y + r > box.y0 && mark.y - r < box.y1;
  });

export {
  carrying,
  DESK,
  DESKS,
  made,
  marksUnder,
  NARROW,
  PHONE,
  said,
  stoodOf,
  THINS,
  WIDE,
  web,
  wide,
};

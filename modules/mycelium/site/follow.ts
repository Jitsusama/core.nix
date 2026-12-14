// How the view follows the keys. Closer than the whole web the window holds
// only part of it, and the keys can come to rest on a mark out of sight: an
// arrow steps past the window's edge, a find goes to a cell by its name, a
// cell is stepped out of, a reading or a window resized moves the mark they
// are on. The view then moves, as near as it was, just far enough that the
// mark stands in sight with room for its name, clear of the head's words
// and of the foot's line, and no further, so what he was looking at stays
// where it can. Decided from the window, the view and the mark's place
// alone, apart from the hands that hold the view and glide it there
// (gestures.ts). Here too is where the arrows step once the view follows:
// on past the window's edge, where no mark in sight lies their way, so one
// finds nothing only where the web itself ends; what the page says where a
// key has nowhere to go, an arrow there and plus at the closest view, so no
// key is silent but one that did what it says; and the follow a glide owes
// the keys (`Owed`), where a reading or a resized window landed in it. And
// the view fitted to a few marks at once (`fitted`), as when the map is
// opened on one network.

import { type Box, type Frame, groundOf, keepOf, type Place } from "./layout.ts";
import { onScreen, seen, type View, WHOLE } from "./view.ts";
import { type Reached, retraced, type Step, type Way, walked, wayOf, wayWords } from "./walk.ts";
import { clearedAt, type Ground, held, moved, STEP, spanOf } from "./zoom.ts";

/** How far in from the ground's sides a mark is brought, in px: room for a name at rest. */
const BESIDE = 240;
/** The most of a window's width that room takes at each side, as one part in this many. */
const BESIDE_PART = 4;
/**
 * How far in from the ground's top and foot a mark is brought, and how far
 * out from under the head's words, in px: room for a name and the line
 * under it.
 */
const OVER = 48;

/**
 * The part of `frame`'s ground a mark the view follows is brought into,
 * or, for marks the view is fitted to, one a `share` as far in from its
 * sides.
 */
function heldIn(frame: Frame, share = 1): Box {
  const ground = groundOf(frame);
  const beside = Math.min(BESIDE, frame.width / BESIDE_PART) * share;
  return {
    x0: ground.x0 + beside,
    y0: ground.y0 + OVER,
    x1: ground.x1 - beside,
    y1: ground.y1 - OVER,
  };
}

/** The place nearest `at` that is inside `room` and out from under each of `cleared`. */
function nearestClear(at: Place, room: Box, cleared: readonly Box[]): Place {
  let to = {
    x: Math.min(room.x1, Math.max(room.x0, at.x)),
    y: Math.min(room.y1, Math.max(room.y0, at.y)),
  };
  for (const box of cleared) {
    const [right, below] = [box.x1 + OVER, box.y1 + OVER];
    // Only the head's words reach into the room a mark is brought to: the scale of the
    // view's steps stands at the window's edge, which that room keeps well clear of.
    if (to.x < right && to.y < below && to.x > box.x0 - OVER && to.y > box.y0 - OVER) {
      // Out from under the head's words the shorter way: beside them where the room
      // reaches that far and it is nearer, else below them.
      const beside = Math.hypot(right - at.x, to.y - at.y);
      const under = Math.hypot(to.x - at.x, below - at.y);
      to = right <= room.x1 && beside < under ? { x: right, y: to.y } : { x: to.x, y: below };
    }
  }
  return to;
}

/**
 * The view of `on` that holds the mark at `place` in sight: the view as it
 * is where a person can see the mark in it, and else that view moved,
 * no nearer and no further, the least that brings the mark inside the
 * ground with room for its name and out from under the head's words. It is
 * held in the bounds every view is (zoom.ts), so a view too near the whole
 * web to be moved that far is moved as far as it goes.
 */
function holding(on: Ground, place: Place): View {
  const { view, frame } = on;
  const at = onScreen(place, view);
  const cleared = clearedAt(frame, view);
  if (seen(at, frame, cleared)) {
    return view;
  }
  const to = nearestClear(at, heldIn(frame), cleared);
  return moved(on, { x: to.x - at.x, y: to.y - at.y });
}

/** How many times in a view fitted to a few marks is at the most: three steps by key. */
const FITTED_CLOSEST = STEP ** 3;
/** How much further out a fitted view is tried, where one as near leaves a mark out of sight. */
const EASED = 1.1;
/**
 * How far in from the ground's sides marks fitted to are kept, as a share of how far a
 * followed mark is: half, since of several marks the outermost alone stand by an edge, and
 * a name finds its place on the side of its mark that is clear.
 */
const FITTED_BESIDE = 0.5;

/**
 * The view of `on` fitted to the marks at `places`, as when the map is
 * opened on one network: as near as holds every one of them in the part of
 * the ground a mark the view follows is brought into, half as far in from
 * its sides, and under the head's words; no nearer than three steps by key,
 * since a view in on one mark alone shows nothing of where it lies. It is
 * held in the bounds every view is (zoom.ts), which near the whole web
 * keep it from being moved far, so it is eased out until a person can see
 * every one of the marks: at the last to the whole web, where each stands
 * in sight as it was laid out. The whole web for no marks.
 */
function fitted(on: Ground, places: readonly Place[]): View {
  const { frame } = on;
  const [span, part] = [spanOf(places), heldIn(frame, FITTED_BESIDE)];
  const top = Math.max(part.y0, keepOf(frame).y1 + OVER);
  const [wide, tall] = [part.x1 - part.x0, part.y1 - top];
  const most = Math.min(
    FITTED_CLOSEST,
    wide / Math.max(1, span.x1 - span.x0),
    tall / Math.max(1, span.y1 - span.y0),
  );
  // A view less than one easing in is the whole web: a hair closer moves every mark for nothing.
  for (let z = places.length === 0 ? 1 : most; z >= EASED; z /= EASED) {
    const view = held({
      ...on,
      view: {
        z,
        dx: (part.x0 + part.x1) / 2 - ((span.x0 + span.x1) / 2) * z,
        dy: (top + part.y1) / 2 - ((span.y0 + span.y1) / 2) * z,
      },
    });
    const cleared = clearedAt(frame, view);
    if (places.every((place) => seen(onScreen(place, view), frame, cleared))) {
      return view;
    }
  }
  return WHOLE;
}

/**
 * Where `key` takes the cursor from `from` among `marks` where the view
 * follows the keys: as the arrows walk (walk.ts), but a step comes straight
 * back to the mark it left though that is out of sight by then, and one
 * that finds no mark in sight goes on to the nearest out of it, so it
 * lands nowhere only where the web holds no mark that way.
 */
function walkedOn(
  key: string,
  from: string,
  marks: readonly Reached[],
  last: Step | undefined,
): string | null {
  const way = wayOf(key);
  const back = way === undefined ? undefined : retraced(way, from, last);
  if (marks.some((mark) => mark.id === back)) {
    return back ?? null;
  }
  // Each mark as one the keys may land on, for the step that finds none in sight.
  const all = marks.map(({ id, x, y }) => ({ id, x, y }));
  return walked(key, from, marks, last) ?? walked(key, from, all, undefined);
}

/**
 * What the page says where `way` holds no mark for the keys to step to
 * from the cell called `name`, which with the view following is where the
 * web ends: said otherwise at a repeat, which `said`, the words it last
 * said, shows, so a screen reader hears each press.
 */
function stayed(way: Way, name: string, said: string): string {
  const nothing = said.startsWith("Nothing") ? "Still nothing" : "Nothing";
  return `${nothing} ${wayWords(way)} ${name}; the keys stay on it.`;
}

/**
 * What the page says where plus moves nothing: the view is as close as it goes, or a cell
 * is `open`, which the view is in on until it is stepped out of. Said otherwise at a
 * repeat, as an arrow with nothing its way is.
 */
function atClosest(said: string, open = false): string {
  const why = open ? " while a cell is open" : "";
  return `${said.startsWith("The map goes") ? "Still no closer" : "The map goes no closer"}${why}.`;
}

/**
 * The follow a glide owes the keys. A reading or a resized window that
 * lands in a glide moves no view, since it would aim again a view a hand
 * has since moved; where it took the keys' mark out of sight, the follow
 * it would have had is owed, and taken up as the glide comes to rest. It
 * is owed only where the keys' mark was in sight as the glide began: a
 * step he made by hand about ground the keys aren't on leaves their mark
 * out of sight on purpose, and nothing that lands in it pulls the view
 * back to them. With no cell held none is in sight, so nothing is owed.
 */
class Owed {
  #sighted = false;
  #owed = false;

  /** A glide begins, the keys' mark `sighted` as it does, or not. */
  begins(sighted: boolean): void {
    this.#sighted = sighted;
  }

  /** A reading or a resized window lands in the glide under way. */
  lands(): void {
    this.#owed ||= this.#sighted;
  }

  /** Whether a follow is owed, asked as the glide comes to rest: it is owed once. */
  taken(): boolean {
    const owed = this.#owed;
    this.#owed = false;
    return owed;
  }
}

export { atClosest, fitted, holding, Owed, stayed, walkedOn };

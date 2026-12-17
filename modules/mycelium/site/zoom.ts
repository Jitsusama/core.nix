// How near the web is seen. The web's places never move once it is laid
// out: going closer only changes the view, which scales them about a point
// and moves them. A view goes from the whole web to six times in and is
// held where the window still shows the web: a third of the window, at the
// least, holds part of it, and the nearer the whole the less it can be
// moved off, so going out always ends on the whole web where it was laid.
// Decided from the window and the web's reach alone, apart from the hands
// that ask for it (gestures.ts).

import { type Box, type Frame, groundOf, keepOf, type Place } from "./layout.ts";
import { type View, WHOLE } from "./view.ts";

/** The web as it stands in a window: the view of it, the window, and the box its marks span. */
interface Ground {
  readonly view: View;
  readonly frame: Frame;
  readonly span: Box;
}

/** How many times in the closest view is. */
const CLOSEST = 6;
/** How many times closer a step by key goes. */
const STEP = 1.5;
/** How near the whole web a view counts as it: a wheel's last hair of a turn ends there. */
const HAIR = 1e-3;
/** The share of the window that holds part of the web at the least. */
const SHOWN = 3;
/** How many times in the web may be moved as far off as that share allows; nearer, less far. */
const FREED = 1.5;
/** How fast a wheel's turn goes closer, by px turned, and a pinch's, which turns far less. */
const WHEEL = 0.003;
const PINCH = 0.01;
/** How many px a wheel that counts lines, or pages, turns for each. */
const LINE_PX = 100 / 3;
const PAGE_PX = 800;
/** How far past the window's edge the ground clears, so only its inner sides are soft. */
const PAST = 120;
/** How soft a clearing's edge is, in px (paint.ts): a mark that far inside one is half gone. */
const SOFT = 26;
/**
 * The scale of the view's steps (scale.css) as it stands at a desk's right
 * edge, in px: how wide, which is the edge the ground keeps there
 * (layout.ts), how tall, and how far over the window's foot it ends. A
 * phone draws none.
 */
const SCALE = { wide: 30, tall: 192, foot: 64 } as const;

/** The box the marks at `places` span; nothing for no marks. */
function spanOf(places: Iterable<Place>): Box {
  const all = [...places];
  const [xs, ys] = [all.map((place) => place.x), all.map((place) => place.y)];
  return all.length === 0
    ? { x0: 0, y0: 0, x1: 0, y1: 0 }
    : { x0: Math.min(...xs), y0: Math.min(...ys), x1: Math.max(...xs), y1: Math.max(...ys) };
}

/** The middle of the ground the web is laid out in. */
function middleOf(frame: Frame): Place {
  const ground = groundOf(frame);
  return { x: (ground.x0 + ground.x1) / 2, y: (ground.y0 + ground.y1) / 2 };
}

/**
 * How far the web may be moved one way across a window `size` wide, where
 * its marks span `low` to `high`, `z` times in: between where the window
 * would show past the whole web's own, as at the whole web, and where a
 * third of it still holds part of the web, the further in the nearer that.
 */
function along(move: number, z: number, size: number, [low, high]: readonly [number, number]) {
  const freed = Math.min(1, (z - 1) / (FREED - 1));
  const least = size * (1 - z) * (1 - freed) + (size / SHOWN - high * z) * freed;
  const most = (size - size / SHOWN - low * z) * freed;
  return Math.min(most, Math.max(least, move));
}

/** The view of `on` held in its bounds: no closer than the closest, the whole web a hair in. */
function held({ view, frame, span }: Ground): View {
  const z = Math.min(CLOSEST, view.z);
  if (z - 1 < HAIR) {
    return WHOLE;
  }
  return {
    z,
    dx: along(view.dx, z, frame.width, [span.x0, span.x1]),
    dy: along(view.dy, z, frame.height, [span.y0, span.y1]),
  };
}

/**
 * The view of `on` gone `by` times closer about the point `at` on screen,
 * which stays put. One as close as it goes already, or the whole web asked
 * to go further out, is the view it was, to its last place: worked out
 * again about a point it came back a rounding's worth elsewhere, which set
 * the map gliding nowhere.
 */
function about(on: Ground, at: Place, by: number): View {
  const { view } = on;
  const z = Math.min(CLOSEST, Math.max(1, view.z * by));
  if (z === view.z) {
    return held(on);
  }
  const scale = z / view.z;
  return held({
    ...on,
    view: { z, dx: at.x - (at.x - view.dx) * scale, dy: at.y - (at.y - view.dy) * scale },
  });
}

/** The view of `on` with the web moved `by` across the screen, as a drag moves it. */
function moved(on: Ground, by: Place): View {
  const { view } = on;
  return held({ ...on, view: { z: view.z, dx: view.dx + by.x, dy: view.dy + by.y } });
}

/**
 * How many times closer a wheel's turn of `delta` goes, under 1 for a turn
 * away: `mode` is how the browser counts it, px, lines or pages, and a
 * `pinch` is a trackpad's, told as a wheel in far smaller turns.
 */
function turned(delta: number, mode: number, pinch: boolean): number {
  const px = delta * ([1, LINE_PX, PAGE_PX][mode] ?? 1);
  return Math.exp(-px * (pinch ? PINCH : WHEEL));
}

/**
 * The ground cleared in `view`: under the head's words once closer, where
 * the web would else run behind them, its sides on the window's edge run
 * past it; nothing at the whole web, which was laid out clear of them. At
 * a desk whose head's ink is measured, that is the corner its title and
 * sentence take, as far as their ink and the room the head keeps round
 * it, and the mark's line across the window's top, each with a soft
 * edge's room past it, since a clearing is only half cleared at its edge
 * and a line showed through the sentence's last words: the rest of the
 * head's band is open ground, which the web may be seen in. And, last, at
 * a desk, under the scale of the view's steps at the window's right edge,
 * a soft edge's room round it: at the whole web it stands in the edge the
 * ground keeps, and closer the web is moved under it, so the ground clears
 * there and no mark or name ever stands under a tick; and the same under
 * the scale of the day at its left edge (day.css), as tall at a day's end.
 */
function clearedAt(frame: Frame, view: View): Box[] {
  if (view.z <= 1) {
    return [];
  }
  const keep = keepOf(frame);
  const { inked, right } = frame.words;
  const across = frame.width + PAST;
  const head = { x0: -PAST, y0: -PAST, x1: keep.x1 >= frame.width ? across : keep.x1, y1: keep.y1 };
  if (frame.phone) {
    return [head];
  }
  const foot = frame.height - SCALE.foot;
  const scale = {
    x0: frame.width - SCALE.wide - SOFT,
    y0: foot - SCALE.tall - SOFT,
    x1: across,
    y1: foot + SOFT,
  };
  const day = { ...scale, x0: -PAST, x1: SCALE.wide + SOFT };
  return inked === undefined
    ? [head, scale, day]
    : [
        { ...head, x1: inked + keep.x1 - right + SOFT, y1: keep.y1 + SOFT },
        { ...head, x1: across, y1: groundOf(frame).y0 + SOFT },
        scale,
        day,
      ];
}

/** How many times in `view` is, to two places, as the map says it; nothing at the whole web. */
function nearness(view: View): string | undefined {
  return view.z > 1 ? String(Math.round(view.z * 100) / 100) : undefined;
}

export type { Ground };
export { about, CLOSEST, clearedAt, held, middleOf, moved, nearness, STEP, spanOf, turned };

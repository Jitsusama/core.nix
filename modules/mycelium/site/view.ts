// What the window shows of the web: the whole of it, or one cell and the
// cells it talks with drawn large, the rest fallen back. Opening a cell goes
// in to it, sets it where its outline has room to hang beside it, or under
// it in a narrow window, and says where the ground clears under that
// outline. Decided from the window's shape alone, apart from the drawing.

import { type Box, type Frame, groundOf, keepOf, type Place } from "./layout.ts";

/** How a place on the map falls on screen: scaled by `z`, then moved by `dx` and `dy`. */
interface View {
  readonly z: number;
  readonly dx: number;
  readonly dy: number;
}

/** The whole map, each mark where it was laid out. */
const WHOLE: View = { z: 1, dx: 0, dy: 0 };

/** A window narrower than this hangs an opened cell's outline under the cell, not beside it. */
const STACKED_UNDER = 1024;

/** How wide an opened cell's outline is at the least beside its cell, in px: 33 rem. */
const HUNG_WIDTH = 528;

/** How wide an opened cell's outline is at the most, in px: 40 rem, a row's measure. */
const HUNG_WIDEST = 640;

/** How far right of its cell an opened cell's outline hangs where the window has the room, in px. */
const HUNG_BESIDE = 300;

/** How far past each side of an opened cell's outline the ground clears, in px. */
const ROOM_BESIDE = 50;

/** Whether an opened cell's outline hangs under the cell in `frame`, as on a phone. */
function stacked(frame: Frame): boolean {
  return frame.width < STACKED_UNDER;
}

/** Where an opened cell is set on screen in `frame`. */
function perchOf(frame: Frame): Place {
  return stacked(frame)
    ? { x: frame.width * 0.5, y: keepOf(frame).y1 + 126 }
    : { x: frame.width * 0.3, y: frame.height * 0.6 };
}

/** The view that goes in to the mark at `at`, drawing it large on its perch in `frame`. */
function viewOf(frame: Frame, at: Place): View {
  const z = stacked(frame) ? 1.5 : 1.9;
  const perch = perchOf(frame);
  return { z, dx: perch.x - at.x * z, dy: perch.y - at.y * z };
}

/** Where `at` falls on screen in `view`. */
function onScreen(at: Place, view: View): Place {
  return { x: at.x * view.z + view.dx, y: at.y * view.z + view.dy };
}

/** The view `share` of the way from `from` to `to`, as the map glides between them. */
function between(from: View, to: View, share: number): View {
  const mix = (one: number, other: number): number => one + (other - one) * share;
  return { z: mix(from.z, to.z), dx: mix(from.dx, to.dx), dy: mix(from.dy, to.dy) };
}

/** How much of the window's foot an opened cell's outline keeps clear of, in px. */
const FOOT = 56;

/** The least room down a wide window an opened cell's outline is given, in px. */
const ROOM_TALL = 240;

/** How far past the foot of an outline taller than that the ground stays clear, in px. */
const ROOM_PAST = 30;

/**
 * How far under an opened cell's middle a narrow window's outline hangs at
 * the highest, in px: room for the cell's ring and its thread's turn.
 */
const UNDER_CELL = 80;

/** The least room under a cell an outline is hung in there, in px; with less it rises over it. */
const LEAST_UNDER = 160;

/**
 * Where an opened cell's outline hangs, its top left corner; how tall its
 * words stand and how wide it is; and how much of the window's foot it
 * keeps clear of.
 */
interface Hung extends Place {
  readonly tall: number;
  readonly wide: number;
  readonly foot: number;
}

/**
 * How wide an opened cell's outline is in `frame`: 40 rem, a row's measure,
 * where the window has it, under the cell or beside it; beside the cell,
 * the room there is to the window's edge where that is less, and never
 * under 33 rem; and no wider than the window less its edges. It is sized
 * by its window, never by the words it holds.
 */
function wideOf(frame: Frame): number {
  const within = frame.width - 2 * frame.words.left;
  if (stacked(frame)) {
    return Math.min(HUNG_WIDEST, within);
  }
  const beside = frame.width - frame.words.left - (perchOf(frame).x + HUNG_BESIDE);
  return Math.min(within, Math.max(HUNG_WIDTH, Math.min(HUNG_WIDEST, beside)));
}

/**
 * Where an opened cell's outline hangs in `frame`, its top left corner:
 * beside the cell in a wide window and under it in a narrow one, and, where
 * the outline is `tall` enough to run under the foot's line there, as much
 * higher as keeps it clear, though never up under the head's words, nor,
 * under the cell, over the cell itself while that leaves it room to be
 * read: an outline taller than the room that leaves scrolls inside itself.
 * `foot` is how much of the window's foot the foot's line takes as it
 * stands, which is more than one line's where a narrow window wraps it;
 * the outline keeps clear of that, and never of less than one line's.
 */
function hangOf(frame: Frame, tall = 0, foot = FOOT): Hung {
  const perch = perchOf(frame);
  const keep = keepOf(frame).y1;
  const clear = Math.max(FOOT, foot);
  const wide = wideOf(frame);
  const held = (y: number, least: number): number =>
    Math.max(least, Math.min(y, frame.height - clear - tall));
  if (stacked(frame)) {
    const under = perch.y + UNDER_CELL;
    const least = frame.height - clear - under < LEAST_UNDER ? keep + 8 : under;
    return { x: frame.words.left, y: held(keep + 250 + 24, least), tall, wide, foot: clear };
  }
  // Beside the cell, and no further right than leaves the outline its width.
  return {
    x: Math.min(perch.x + HUNG_BESIDE, frame.width - frame.words.left - wide),
    y: held(perch.y - 110, keep + 8),
    tall,
    wide,
    foot: clear,
  };
}

/**
 * The room an opened cell's outline, hung at `hang`, takes, which the
 * ground clears under: as far down a wide window as the outline's words
 * stand, so no line runs under its last row, however many rows it holds,
 * and as far past its right side as its left, since what a row says ends
 * on that side.
 */
function roomOf(frame: Frame, hang: Hung): Box {
  if (stacked(frame)) {
    return { x0: 0, y0: hang.y - 24, x1: frame.width, y1: frame.height };
  }
  // One taller than the window has room for scrolls inside itself, down to the foot's room.
  const shown = Math.min(hang.tall, frame.height - hang.foot - hang.y);
  return {
    x0: hang.x - ROOM_BESIDE,
    y0: hang.y - 40,
    x1: hang.x + hang.wide + ROOM_BESIDE,
    y1: hang.y + Math.max(ROOM_TALL, shown + ROOM_PAST),
  };
}

/**
 * The boxes the ground clears under while a cell is open: the room of its
 * outline, hung at `hang`, and the head's words. A side that lies on the
 * window's edge runs past it, so only the inner sides are soft.
 */
function clearings(frame: Frame, hang: Hung): Box[] {
  const past = 120;
  return [roomOf(frame, hang), keepOf(frame)].map((box) => ({
    x0: box.x0 <= 0 ? -past : box.x0,
    y0: box.y0 <= 0 ? -past : box.y0,
    x1: box.x1 >= frame.width ? frame.width + past : box.x1,
    y1: box.y1 >= frame.height ? frame.height + past : box.y1 + (stacked(frame) ? 22 : 0),
  }));
}

/** How far under the ground's foot the map has thinned out to nothing, in px (site.css). */
const THINNED = 22;

/**
 * Whether a mark whose middle falls at `at` on screen can be seen: inside
 * the window, above where the ground thins out to nothing at its foot, and
 * under none of `cleared`, the boxes the ground clears under while a cell
 * is open. The foot is the ground's own, so on a phone the map thins out
 * over the band its scale of the day lies in.
 */
function seen(at: Place, frame: Frame, cleared: readonly Box[]): boolean {
  const foot = groundOf(frame).y1 + THINNED;
  const inside = at.x >= 0 && at.x <= frame.width && at.y >= 0 && at.y <= foot;
  return (
    inside &&
    !cleared.some((box) => at.x > box.x0 && at.x < box.x1 && at.y > box.y0 && at.y < box.y1)
  );
}

/** An opened cell on screen, as its thread leaves it: its middle, and how far out its ring is. */
interface Ringed extends Place {
  readonly off: number;
}

/**
 * The thread from an opened cell to its outline's name, as a path: from
 * the cell's ring to just before the name at `hang`; down and round in a
 * narrow window, across in a wide one.
 */
function leaderOf(frame: Frame, hang: Place, cell: Ringed): { path: string; end: Place } {
  const { off } = cell;
  if (stacked(frame)) {
    const end = { x: hang.x + 8, y: hang.y - 6 };
    const from = `M${cell.x} ${cell.y + off}`;
    return {
      path: `${from}C${cell.x} ${cell.y + 80} ${end.x} ${end.y - 60} ${end.x} ${end.y}`,
      end,
    };
  }
  const end = { x: hang.x - 30, y: hang.y + 19 };
  const from = `M${cell.x + off} ${cell.y}`;
  return {
    path: `${from}C${cell.x + 110} ${cell.y} ${end.x - 90} ${end.y} ${end.x} ${end.y}`,
    end,
  };
}

export type { Hung, Ringed, View };
export { between, clearings, hangOf, leaderOf, onScreen, roomOf, seen, stacked, viewOf, WHOLE };

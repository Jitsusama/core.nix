// What the map reads of the work each cell landed today (the node's
// `landing` kind), and the cap it draws for it: a cell that brought work
// to land has fruited, as a fungus does, so its mark wears a small cap
// above it. So the cells whose work landed today are seen on the web at a
// glance, and opened, a cell says how many changes it landed and when the
// last did.
//
// The feed names, of each landing, only when it landed and the cell that
// landed it: never what landed, where or its undoing (node-kinds.nix). The
// node lists landings newest first and the feed asks only the newest 500,
// more than any day's, so none of today's is cut.

import { type Held, text } from "../../local-sites/kit/records.ts";
import { dayClock } from "./when.ts";
import { type Landed, landedWords } from "./words.ts";

/** The work a cell landed today: the cell, how many changes, and when the last landed. */
interface Landing extends Landed {
  readonly address: string;
}

/** Whether `t` falls on the reading's own day, by the reader's clock, and not after it. */
function today(t: string, at: string): boolean {
  const [when, now] = [new Date(t), new Date(at)];
  return when.getTime() <= now.getTime() && when.toDateString() === now.toDateString();
}

/** When the day of `at` ends by the reader's clock, and with it every cap drawn for it. */
function dayEndOf(at: string): number {
  const end = new Date(at);
  end.setHours(24, 0, 0, 0);
  return end.getTime();
}

/**
 * The work each cell landed on the day of `at`, one for each cell, the
 * cell that landed most recently first; none at all while the node serves
 * nothing of it, as an older node doesn't. A landing that names no cell,
 * or no time, is none.
 */
function landingsOf(held: Held | undefined, at: string): Landing[] | null {
  if (held === undefined) {
    return null;
  }
  const cells = new Map<string, Landing>();
  for (const record of held.all()) {
    const [address, when] = [text(record, "address"), text(record, "at")];
    if (address === undefined || address === "" || when === undefined || !today(when, at)) {
      continue;
    }
    const was = cells.get(address);
    cells.set(address, {
      address,
      count: (was?.count ?? 0) + 1,
      last: was === undefined || when > was.last ? when : was.last,
    });
  }
  return [...cells.values()].sort(
    (one, other) => other.last.localeCompare(one.last) || one.address.localeCompare(other.address),
  );
}

/**
 * What an opened cell says of the work it landed today, among its facts:
 * how many changes, and when the last landed, by the reader's clock.
 */
function landedFact(landed: Landed | undefined, at: string): string[] {
  return landedWords(landed).map((words) => {
    const when = dayClock(landed?.last ?? at, at);
    return landed?.count === 1 ? `${words}, at ${when}` : `${words}, the last at ${when}`;
  });
}

/** A cap as drawn above a mark: the path of its dome, about the mark's middle. */
interface Cap {
  readonly d: string;
}

/** How wide a cap is beside its mark, and its least and greatest width, in px. */
const CAP_SHARE = 1.5;
const CAP_LEAST = 7;
const CAP_MOST = 16;
/** How tall a cap is beside its width: a low dome, as a field mushroom's. */
const CAP_RISE = 0.42;
/** How far above the outermost ring a mark may wear its cap stands, in px. */
const CAP_GAP = 2.5;

/**
 * The cap above a mark of radius `r` whose rings reach `ring` past its
 * edge: a low dome, its flat side down, clear of every ring the mark may
 * wear, so it never reads as one of them.
 */
function capOf(r: number, ring: number): Cap {
  const wide = Math.min(CAP_MOST, Math.max(CAP_LEAST, r * CAP_SHARE));
  const [half, rise] = [wide / 2, wide * CAP_RISE];
  const base = -(r + ring + CAP_GAP);
  const at = (n: number): string => n.toFixed(2);
  return {
    d: `M${at(-half)} ${at(base)}A${at(half)} ${at(rise)} 0 0 1 ${at(half)} ${at(base)}Z`,
  };
}

export type { Cap, Landing };
export { capOf, dayEndOf, landedFact, landingsOf };

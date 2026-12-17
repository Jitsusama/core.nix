// What the map reads of the questions waiting between cells (the node's
// `unanswered` kind), and the ring it draws for each: a question one cell
// put to another that the other hasn't answered, as the brief's anatomy
// draws one, a small hollow ring on the line between the two, at the end
// of the cell that owes the answer. So where flow is held up is seen on the
// web itself: a cell ringed at the ends of many lines owes many answers.
//
// The node keeps each question of the last two hours still waiting on a
// peer it was put to, and each hold still standing (`mycelium unanswered`).
// A hold is no question, so the map draws none of it here. What a question
// says never reaches the page: the feed names who asked, who owes, the
// intent and since when, and no text.

import { type Held, text, texts } from "../../local-sites/kit/records.ts";
import type { Point } from "./lines.ts";
import type { Aside, Named } from "./opened.ts";
import { age } from "./when.ts";
import { NUMBER, type Owing } from "./words.ts";

/** A question waiting: the cell that asked, the one that owes the answer, since when, how many. */
interface Wait {
  readonly from: string;
  readonly on: string;
  /** When the oldest of them was asked. */
  readonly since: string;
  /** How many questions `from` waits on `on` for. */
  readonly count: number;
}

/**
 * The questions waiting in `held`, one for each pair of who asked and who
 * owes, the oldest first; none at all while the node serves nothing of
 * them, as an older node doesn't. A question put to the cell that asked it
 * waits on no one else, so it is none.
 */
function waitsOf(held: Held | undefined): Wait[] | null {
  if (held === undefined) {
    return null;
  }
  const pairs = new Map<string, Wait>();
  for (const record of held.all()) {
    const [from, since] = [text(record, "from"), text(record, "since")];
    if (text(record, "intent") !== "question" || from === undefined || since === undefined) {
      continue;
    }
    for (const on of texts(record, "waiting_on") ?? []) {
      if (on === from) {
        continue;
      }
      const key = `${from}~${on}`;
      const was = pairs.get(key);
      pairs.set(key, {
        from,
        on,
        since: was === undefined || since < was.since ? since : was.since,
        count: (was?.count ?? 0) + 1,
      });
    }
  }
  return [...pairs.values()].sort(
    (one, other) => one.since.localeCompare(other.since) || one.from.localeCompare(other.from),
  );
}

/** How many cells each mark of `waits` owes an answer, and waits on for one. */
function owingOf(waits: readonly Wait[]): Map<string, Owing> {
  const owing = new Map<string, Owing>();
  const add = (id: string, owes: number, awaits: number): void => {
    const was = owing.get(id) ?? { owes: 0, awaits: 0 };
    owing.set(id, { owes: was.owes + owes, awaits: was.awaits + awaits });
  };
  for (const wait of waits) {
    add(wait.on, 1, 0);
    add(wait.from, 0, 1);
  }
  return owing;
}

/** How many of the cells on a line said aside are named before the rest are counted. */
const NAMED = 2;

/**
 * The lines an opened cell at `id` says aside of the questions waiting on it
 * and asked by it, each `named` as its other lines name a cell: who it owes
 * an answer, then who it waits on for one, the first two of each by name,
 * the oldest first, the rest counted, and how long the oldest has waited.
 */
function waitAsides(
  all: readonly Wait[],
  id: string,
  how: { readonly at: string; readonly named: (id: string) => Named },
): Aside[] {
  const line = (lead: string, some: readonly Wait[], other: (wait: Wait) => string): Aside[] => {
    const waits = some.toSorted((one, two) => one.since.localeCompare(two.since));
    const said = waits.slice(0, NAMED);
    const more = waits.length - said.length;
    // A moment the node said that is no time, or lies ahead of the reading, says no age.
    const waited = age(waits[0]?.since, how.at);
    const aside: Aside = {
      kind: "wait",
      lead,
      named: said.map((wait) => how.named(other(wait))),
      rest: more === 0 ? "" : `and ${NUMBER.format(more)} more`,
      note: waited === "" ? "" : `asked ${waited} ago`,
    };
    return waits.length === 0 ? [] : [aside];
  };
  const owed = all.filter((wait) => wait.on === id);
  const asked = all.filter((wait) => wait.from === id);
  return [
    ...line("owes an answer to", owed, (wait) => wait.from),
    ...line("waits for an answer from", asked, (wait) => wait.on),
  ];
}

/** One ring to paint: its middle, its radius, how wide its stroke is and how bright. */
interface Ring {
  readonly x: number;
  readonly y: number;
  readonly r: number;
  readonly width: number;
  readonly alpha: number;
}

/** A ring's radius at a desk, and on a phone. */
const RING_R = 3.4;
const PHONE_RING_R = 2.4;
/**
 * How far past the edge of the cell that owes the answer the ring stands, in
 * px: clear of the ring a cell that needs him or is stuck wears (scene.ts's
 * `RING`), so the two are never drawn as one.
 */
const RING_GAP = 6;

/** A mark as it falls on screen, as far as a ring is placed by it. */
interface Placed {
  readonly x: number;
  readonly y: number;
  readonly r: number;
}

/**
 * Where the ring of a question `from` asked of `on` stands: on the line
 * between them, just past the edge of `on`; none where the two stand so
 * close that it would fall inside the cell that asked.
 */
function ringAt(from: Placed, on: Placed, phone: boolean): Point | undefined {
  const r = phone ? PHONE_RING_R : RING_R;
  const [dx, dy] = [from.x - on.x, from.y - on.y];
  const apart = Math.hypot(dx, dy);
  const out = on.r + RING_GAP + r;
  if (apart <= out + r + from.r) {
    return undefined;
  }
  return [on.x + (dx / apart) * out, on.y + (dy / apart) * out];
}

/**
 * The rings of `waits` between the marks `shown`, each at the end of the
 * cell that owes the answer; one whose pair `recedes` drawn as faintly as a
 * line that stepped back.
 */
function ringsOf(
  waits: readonly Wait[],
  shown: ReadonlyMap<string, Placed>,
  how: { readonly phone: boolean; readonly recedes: (a: string, b: string) => boolean },
): Ring[] {
  const r = how.phone ? PHONE_RING_R : RING_R;
  return waits.flatMap((wait) => {
    const [from, on] = [shown.get(wait.from), shown.get(wait.on)];
    const at = from === undefined || on === undefined ? undefined : ringAt(from, on, how.phone);
    if (at === undefined) {
      return [];
    }
    const alpha = how.recedes(wait.from, wait.on) ? RECEDED_RING : 1;
    return [{ x: at[0], y: at[1], r, width: how.phone ? 1 : 1.3, alpha }];
  });
}

/** How bright a ring is drawn whose pair stepped back, as talk that steps back is (scene.ts). */
const RECEDED_RING = 0.22;

export type { Ring, Wait };
export { owingOf, ringAt, ringsOf, waitAsides, waitsOf };

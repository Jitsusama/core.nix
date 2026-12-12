// A made-up realm for the map's tests, as large as a real day: 243 cells at
// its own size, whose talk piles up the way real talk does. Most cells of a
// work talk with the one that leads it, five cells are an end of most of the
// talk, a few pairs join one work to another, and the works at rest hold an
// old tie or none. It is the drawing's own record (the mock the map was
// built to), told as the node tells a reading, so the layout, the web and
// the page's words are tried on the shape they were drawn for.

import type { Fields } from "../../../local-sites/kit/records.ts";
import type { Fed, Made, Now, Tie } from "../model.ts";

/** When the realm is read. */
const AT = Date.parse("2026-12-12T00:12:00Z");

const MINUTE_MS = 60_000;

/** The works with a name, and how many cells each holds at the realm's own size. */
const WORKS: readonly (readonly [string, number])[] = [
  ["Rig The Skiff", 11],
  ["Chart The Harbour", 30],
  ["Mend The Sails", 24],
  ["Tar The Hull", 18],
  ["Sound The Channel", 16],
  ["Stock The Galley", 14],
  ["Trim The Lamps", 12],
  ["Splice The Lines", 11],
  ["Read The Tides", 10],
  ["Raise The Mast", 9],
  ["Caulk The Deck", 8],
  ["Log The Voyage", 7],
  ["Set The Anchor", 5],
  ["Sew The Flags", 4],
];

/** How many cells each work at rest holds. */
const AT_REST = [6, 5, 5, 4, 4, 4, 3, 3, 3, 3, 3, 2, 2, 2, 2, 2, 1, 1, 1, 8];

/** Which works grew from which, by their place among the named. */
const GREW: readonly (readonly [number, number])[] = [
  [0, 2],
  [1, 3],
  [1, 7],
  [2, 9],
  [2, 10],
  [3, 12],
  [4, 5],
  [4, 6],
  [5, 13],
  [1, 11],
  [0, 9],
  [4, 8],
];

/** How long ago a pair last heard each other, for each freshness the web draws. */
const HEARD_AGO = [480, 480, 120, 120, 120, 30, 30, 5];

/** The node's strength for a pair drawn `share` strong, the web's own scale turned round. */
const strengthOf = (share: number): number => 33 ** share - 1;

/** A seeded generator of numbers from 0 to 1. */
function seeded(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d_2b_79_f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
  };
}

/** The address of the cell at `index`: capitals and digits, as the mesh gives one. */
const addressOf = (index: number): string => `C${String(index).padStart(5, "0")}`;

/** A made-up realm and what its tests ask of it by name. */
interface Realm {
  readonly now: Now;
  /** The cell the keys rest on in the drawing: the one that leads Mend The Sails. */
  readonly cursor: string;
  /** The cells that need him, and those stuck. */
  readonly asks: readonly string[];
  readonly stuck: readonly string[];
}

/**
 * The realm at `scale` times its own size, 243 cells at 1, with four
 * receptors and three makers that have ended beside them.
 */
function realm(scale = 1, seed = 7): Realm {
  const random = seeded(seed);
  const pick = (count: number): number => Math.floor(random() * count);
  const works = [
    ...WORKS.map(([name, size]): [string, number] => [name, Math.round(size * scale)]),
    ...AT_REST.map((size): [string, number] => ["", Math.round(size * scale)]),
  ];
  const named = WORKS.length;
  const lead: number[] = [];
  const workOf: number[] = [];
  for (const [at, [, size]] of works.entries()) {
    lead.push(workOf.length);
    for (let cell = 0; cell < size; cell += 1) {
      workOf.push(at);
    }
  }
  const leadOf = (work: number): number => lead[work] ?? 0;
  const sizeOf = (work: number): number => works[work]?.[1] ?? 1;
  const inWork = (work: number): number => leadOf(work) + pick(sizeOf(work));
  const ties = new Map<string, Tie>();
  const tie = (one: number, other: number, share: number, heard: number): void => {
    const [a, b] = one < other ? [one, other] : [other, one];
    const key = `${a}~${b}`;
    if (one === other || ties.has(key)) {
      return;
    }
    const busy = heard <= 30 ? Math.round(share * 40) : 0;
    ties.set(key, {
      ends: [addressOf(a), addressOf(b)],
      at: new Date(AT - heard * MINUTE_MS).toISOString(),
      hour: [busy, Math.round(busy / 3)],
      today: [busy + Math.round(share * 60), Math.round(share * 30)],
      strength: Math.round(strengthOf(share) * 1000) / 1000,
    });
  };
  const ago = (): number => HEARD_AGO[pick(HEARD_AGO.length)] ?? 480;
  // Inside a work: most cells talk with the one that leads it, and one or two beside them.
  for (let work = 0; work < named; work += 1) {
    for (let cell = leadOf(work) + 1; cell < leadOf(work) + sizeOf(work); cell += 1) {
      if (random() < 0.72) {
        tie(cell, leadOf(work), 0.25 + random() * 0.75, ago());
      }
      const more = random() < 0.5 ? 2 : 1;
      for (let each = 0; each < more; each += 1) {
        tie(cell, inWork(work), 0.1 + random() * 0.5, ago());
      }
    }
  }
  // Five cells are an end of most of the talk: three that lead the largest
  // works and two that serve every work.
  const funnel = [leadOf(1), leadOf(2), leadOf(3), leadOf(1) + 1, leadOf(2) + 1];
  for (const end of funnel) {
    for (let work = 0; work < named; work += 1) {
      if (random() < 0.62) {
        tie(end, leadOf(work), 0.3 + random() * 0.7, ago());
      }
      if (random() < 0.5) {
        tie(end, inWork(work), 0.1 + random() * 0.4, ago());
      }
      if (random() < 0.3) {
        tie(end, inWork(work), 0.1 + random() * 0.3, 480);
      }
    }
  }
  tie(leadOf(1), leadOf(2), 1, 5);
  tie(leadOf(2), leadOf(0), 0.9, 5);
  tie(leadOf(1), leadOf(3), 0.85, 30);
  // Talk between works: a few pairs each, where one grew from the other.
  for (const [from, to] of GREW) {
    const pairs = 2 + pick(4);
    for (let each = 0; each < pairs; each += 1) {
      tie(inWork(from), inWork(to), 0.15 + random() * 0.5, ago());
    }
  }
  // A work at rest: a third of its cells still hold an old tie, the rest have said nothing.
  for (let work = named; work < works.length; work += 1) {
    for (let cell = leadOf(work); cell < leadOf(work) + sizeOf(work); cell += 1) {
      if (random() < 0.2) {
        tie(cell, funnel[pick(funnel.length)] ?? 0, 0.1 + random() * 0.2, 480);
      } else if (random() < 0.22 && cell > leadOf(work)) {
        tie(cell, leadOf(work), 0.1 + random() * 0.2, 480);
      }
    }
  }
  const cursor = leadOf(2);
  const asks = [cursor, leadOf(5) + 3, leadOf(0) + 6];
  const stuck = [leadOf(7), leadOf(1) + 17];
  for (const cell of [...asks, ...stuck]) {
    tie(cell, leadOf(workOf[cell] ?? 0), 0.4, 30);
  }
  // Who made whom: a work's first cell by a cell of the work it grew from,
  // and a share of the cells inside a work by the one that leads it.
  const made: Made[] = [];
  for (const [from, to] of GREW) {
    made.push({ cell: addressOf(leadOf(to)), by: addressOf(inWork(from)) });
  }
  for (let work = 0; work < named; work += 1) {
    for (let cell = leadOf(work) + 1; cell < leadOf(work) + sizeOf(work); cell += 1) {
      if (random() < 0.07) {
        made.push({ cell: addressOf(cell), by: addressOf(leadOf(work)) });
      }
    }
  }
  // Three makers have ended: the node holds no cell for them, and each made a work at rest.
  for (const [husk, work] of [named, named + 1, named + 2].entries()) {
    made.push({ cell: addressOf(leadOf(work)), by: `ENDED${husk}` });
  }
  const names = new Map<number, string>([
    [leadOf(5) + 3, "Salt The Stores"],
    [leadOf(0) + 6, "Step The Oars"],
    [leadOf(1) + 17, "Plot The Shoals"],
  ]);
  const cells: Fields[] = workOf.map((work, cell) => {
    const title =
      names.get(cell) ??
      (cell === leadOf(work) && work < named
        ? (works[work]?.[0] ?? "")
        : `Hand ${cell} Of The Crew`);
    const moving = work < named && random() < 0.5;
    let standing = moving ? "moving" : "quiet";
    if (asks.includes(cell)) {
      standing = "needs-you";
    } else if (stuck.includes(cell)) {
      standing = "stuck";
    }
    return {
      kind: "cell",
      name: addressOf(cell),
      type: "session",
      machine: cell % 3 === 0 ? "osprey" : "kestrel",
      title,
      window: null,
      since: new Date(AT - 120 * MINUTE_MS).toISOString(),
      standing,
      doing: moving ? "Splice the next line" : null,
      asks: asks.includes(cell) ? "asks to merge the sail patch" : null,
      repo: "harbour",
      trees: [{ repo: "github:skiff/harbour", branch: "joel/sails" }],
      cwd: "/home/tester/src/harbour",
      usage: {
        cost_today: 1.2,
        context: { limit: 1_000_000, used: 120_000 },
        turns_today: 12,
        last_turn: new Date(AT - 14 * MINUTE_MS).toISOString(),
      },
    };
  });
  // A receptor: a sense, drawn square, tied to the cells that took what it heard. One has no taker.
  const takers = [
    [leadOf(1), leadOf(1) + 4, leadOf(3) + 2],
    [leadOf(4), leadOf(4) + 3],
    [leadOf(6) + 1],
    [],
  ];
  const senses = ["calls", "mail", "calendar", "reviews"];
  const fed: Fed[] = [];
  for (const [at, taken] of takers.entries()) {
    const name = `${senses[at]}@kestrel`;
    cells.push({
      kind: "cell",
      name,
      type: "receptor",
      machine: "kestrel",
      title: senses[at],
      state: "quiet",
      counts: { addressed: 0, hour: 1, today: 4 },
    });
    for (const cell of taken) {
      fed.push({
        receptor: name,
        cell: addressOf(cell),
        at: new Date(AT - MINUTE_MS).toISOString(),
      });
    }
  }
  const now: Now = {
    at: new Date(AT).toISOString(),
    cells,
    machines: [
      { name: "kestrel", state: "ready" },
      { name: "osprey", state: "ready" },
    ],
    builders: [],
    balance: null,
    ties: [...ties.values()].sort((one, other) => other.strength - one.strength),
    fed,
    made,
    // The drawing's own: what the cell the keys rest on is for, and the plan it keeps.
    forages: [
      {
        cell: addressOf(cursor),
        purpose:
          "Mends the torn seam of the mainsail and its two patches before the boats go out in spring.",
        documents: [{ kind: "plan", title: "Mend the Seam", ticked: 7, steps: 12 }],
      },
    ],
  };
  return {
    now,
    cursor: addressOf(cursor),
    asks: asks.map(addressOf),
    stuck: stuck.map(addressOf),
  };
}

export { AT, type Realm, realm };

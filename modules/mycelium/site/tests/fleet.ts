// A made-up fleet of the size and shape of a real one, told as the node
// tells a reading: 131 cells, most named in a long line of Title Case by
// their windows, nine that need him and ask it in a sentence or two, fifty
// machines, all but the home's lent and named in 37 characters, one of
// them unreachable with a cell on it, and plans with long titles. Its talk
// is a real day's too: 370 pairs, twenty cells a dense middle that each
// talk with seventeen to forty, forty-one more that talk with it, seventy
// that have said nothing, and four makings. The page is held to it: a
// realm of a few short names hides every fault a long name shows, which is
// how the list and an opened cell came to wrap and overlap, and names to
// lie whole across the web, on a real fleet while every test passed. Every
// name here is made up of boats, birds and plain words. It reads nothing
// but realm.ts, so tell-fleet.ts can say it with only this folder at hand.

import type { Fields } from "../../../local-sites/kit/records.ts";
import { AT } from "./realm.ts";

const MINUTE_MS = 60_000;

/** The words a fleet's cells are named in: what is done, to what, and how. */
const ACTS = [
  "Mend",
  "Rig",
  "Chart",
  "Tar",
  "Sound",
  "Stock",
  "Trim",
  "Splice",
  "Caulk",
  "Raise",
  "Sew",
];
const THINGS = [
  "The Skiff's Sails",
  "The Kestrel's Lines",
  "The Tern's Nets",
  "The Osprey's Mast",
  "The Wren's Oars",
  "The Gull's Hull",
  "The Heron's Charts",
  "The Finch's Lamps",
  "The Harbour Lights",
];
const ENDS = [
  "Before The Spring Tide Comes",
  "So No Boat Waits On The Quay",
  "And Every Knot Is Tied Twice Over",
  "With The Tar Kept Warm By The Slip All Day",
  "While The Fog Still Sits On The Water",
  "As The Old Hands Did It Long Ago",
  "Then Show The Whole Crew",
];

/** The few cells of a fleet named short, as a window a person named is. */
const SHORT = [
  "Tide Tables",
  "Harbour Watch",
  "Spare Oars",
  "Lamp Oil",
  "Net Mending",
  "The Slip",
  "Ropes",
  "Ballast",
  "Fog Bell",
  "Bilge",
  "Moorings",
];

/** What each cell of a fleet that needs him asks, from 60 characters to 160. */
const ASKS = [
  "Which thread for the skiff's mainsail, the waxed or the plain?",
  "Say go and I tar the gull's hull tonight, or say wait and it dries another day on the slip.",
  "The heron's charts disagree on the shoal by the north light. Tell me which survey to trust before I ink the channel in.",
  "I need your word on whether this is the whole rig you meant and what is missing, before I cut every line for it in one go and hang the lot from the yard.",
  "Should I send the wren's oars to the quay before the tide? I would: nothing waits on them here, and until they are there no one can row out.",
  "Two lamps are left and three boats go out. Name the boat that sails dark, or say buy and I send a finch to the chandler for more.",
  "Your go to caulk the deck, and whether the tern's nets come first.",
  "Three things in the galley are still yours. Name who keeps the stores, and say go or not on the salt.",
  "The osprey's mast is up but leans a hand to port. Say shim it and I do it now, or say leave it and I log it for the yard to true in spring.",
];

/**
 * The fleet in figures: how many cells it holds, how many of them talk and in how many
 * pairs; how many make its dense middle; from which cell on they are parked; which need
 * him, two of the middle, two that talk with it and five that talk with no one; the few
 * the node knows a maker for, each a cell of the middle's; how strong a pair is from which
 * its line is one of the heavy; and its machines.
 */
const FLEET = {
  cells: 131,
  talking: 61,
  pairs: 370,
  middle: 20,
  parked: 100,
  needs: [1, 12, 25, 40, 70, 85, 100, 115, 130],
  made: [21, 33, 45, 57],
  strong: 24,
  machines: 50,
} as const;

/** The fleet's own machine, which holds a third of its cells, and its forages. */
const HOME = "kestrel";

/** Which of the fleet's machines is unreachable, with one cell on it. */
const GONE = 19;

/** The address of the fleet's cell at `index`, as the mesh gives one. */
const fleetAddress = (index: number): string => `F${String(index).padStart(4, "0")}`;

/** A fleet machine's name: the home's, or a lent one's of 37 characters. */
const fleetMachine = (nth: number): string =>
  nth === 0 ? HOME : `skiff-harbour-lender-tern9-${1_796_500_000 + nth * 7919}`;

/** What the fleet's cell at `index` is called: a long name in Title Case, or one of the few short. */
function fleetName(index: number): string {
  if (index % 12 === 3) {
    return SHORT[Math.floor(index / 12)] ?? "Ropes";
  }
  return `${ACTS[index % ACTS.length]} ${THINGS[index % THINGS.length]}: ${ENDS[index % ENDS.length]}`;
}

/** The machine the fleet's cell at `index` runs on: the last alone on the one in trouble. */
function fleetHost(index: number): string {
  if (index === FLEET.cells - 1) {
    return fleetMachine(GONE);
  }
  return fleetMachine(index % 3 === 0 ? 0 : 1 + (index % 18));
}

/** The forages of a fleet: plans with long titles, research, and purposes alone. */
function fleetForages(): Fields[] {
  const plan = (id: string, title: string, ticked: number, open = 0): Fields => ({
    id,
    kind: "plan",
    title,
    stage: "build",
    ticked,
    open,
  });
  const kept: readonly (readonly [number, string, Fields[]])[] = [
    [
      1,
      'Their keeper said at 19:47 on the quay, word for word: "we need these boats rigged ' +
        "and fed from the harbour's own stores, with every line checked twice and logged, " +
        "so that no skiff, tern or wren ever waits on a hand that is busy elsewhere when " +
        'the spring tide comes in".',
      [
        plan(
          "PLAN-F0001-RIG",
          "One Slip for Every Boat in the Harbour: Rigged by Hand, Fed by the Stores, Checked and Logged",
          19,
        ),
      ],
    ],
    [
      9,
      "Keeps the harbour's stores under their mark by itself, so no boat is turned away " +
        "from the quay for want of room, and says each night what was moved and why.",
      [
        plan("PLAN-F0009-A", "The Watch Walks Only What Changed", 6),
        plan("PLAN-F0009-B", "Land the Night Watch and Its Sweep, and Reach Every Last Shed", 12),
        plan(
          "PLAN-F0009-C",
          "A Round Is Cheap: the Survey Walks Only the Sheds That Changed",
          5,
          2,
        ),
      ],
    ],
    [
      12,
      "Finds why the north light went dark for one minute while the boats came in on the tide.",
      [{ id: "RSCH-F0012", kind: "research", title: "Waxed Thread or Plain", ticked: 0, open: 0 }],
    ],
    [15, "Charts the shoals by the north light, so the heron's survey can be trusted.", []],
    [18, "Tars every hull on the slip before the frost.", []],
    [21, "Sews the flags the harbour flies when a boat comes home after dark, one a boat.", []],
  ];
  return kept.map(([index, purpose, documents]) => ({
    key: `forage:${fleetAddress(index)}`,
    heard: 0,
    cell: fleetAddress(index),
    machine: HOME,
    purpose,
    status: "active",
    documents,
    lineage: {},
  }));
}

/** A run of whole numbers below a bound, the same for the same seed wherever it is run. */
function picker(seed: number): (below: number) => number {
  let state = seed;
  return (below) => {
    state = (Math.imul(state, 1_103_515_245) + 12_345) & 0x7f_ff_ff_ff;
    return (state >>> 8) % below;
  };
}

/**
 * The ties of a fleet, heard up to `at`: each cell of the middle with the six after it
 * round a ring, and so with twelve or more; each other that talks with one to three of the
 * middle; and the rest of the talk piled on five hubs. A pair is strong and heard this
 * minute, plain and heard this hour, or faint and hours old, so its line is heavy, plain to
 * see or a hair.
 */
function fleetTies(at: number): Fields[] {
  const pick = picker(11);
  const ties = new Map<string, Fields>();
  /** Ties two cells: strong for a `weight` of 0, plain for 1, faint for more. */
  const tie = (one: number, other: number, weight: number): void => {
    const [a, b] = one < other ? [one, other] : [other, one];
    const key = `tie:${fleetAddress(a)}~${fleetAddress(b)}`;
    if (one === other || ties.has(key)) {
      return;
    }
    let [strength, minutes] = [1 + pick(5), (5 + pick(10)) * 60];
    if (weight === 0) {
      [strength, minutes] = [FLEET.strong + pick(16), pick(10)];
    } else if (weight === 1) {
      [strength, minutes] = [3 + pick(6), 20 + pick(30)];
    }
    ties.set(key, { key, heard: at - minutes * MINUTE_MS, hour: [1, 1], today: [3, 2], strength });
  };
  for (let cell = 0; cell < FLEET.middle; cell += 1) {
    for (let step = 1; step <= 6; step += 1) {
      tie(cell, (cell + step) % FLEET.middle, Math.min(2, Math.floor(step / 2)));
    }
  }
  for (let cell = FLEET.middle; cell < FLEET.talking; cell += 1) {
    const spokes = 1 + pick(3);
    for (let spoke = 0; spoke < spokes; spoke += 1) {
      const end = pick(FLEET.middle);
      tie(cell, end, 1 + pick(2));
    }
  }
  while (ties.size < FLEET.pairs) {
    const end = pick(2) === 0 ? pick(5) : pick(FLEET.middle);
    const other = pick(FLEET.talking);
    tie(end, other, Math.min(2, Math.ceil(pick(16) / 5)));
  }
  return [...ties.values()];
}

/** The fleet's network of ties: its dense middle, led by its first cell, titled in a long line. */
const MIDDLE_NETWORK = "ties.f0000";

/**
 * The fleet's one tree two cells hold, named as the node names a tree, by
 * its repository's whole key and its branch, so with a colon and slashes
 * an address must escape: two cells that need him and talk with no one,
 * far apart in the open ground.
 */
const TREE_NETWORK = "tree.github:skiff/harbour:joel/a-heron-reads-the-tide-tables";

/**
 * The fleet's networks as the node tells them, each with more than the
 * page is passed of one: the network of ties its middle makes, a tree two
 * cells hold, and the machines' own, which holds no session and so says no
 * lead.
 */
function fleetNetworks(machines: readonly string[]): Fields[] {
  const cells = (from: readonly number[]): string[] => from.map(fleetAddress);
  const middle = cells(Array.from({ length: FLEET.middle }, (_, index) => index));
  const network = (name: string, shape: string, title: string, held: readonly string[]) => ({
    key: `network:${name}`,
    name,
    shape,
    short: name,
    title,
    title_by: "given",
    cells: held,
    machines,
    counts: { "needs-you": 0, stuck: 0, moving: 0, quiet: held.length, dormant: 0 },
  });
  return [
    {
      ...network(MIDDLE_NETWORK, "ties", "Rig The Harbour Before The Autumn Gales Come In", middle),
      lead: fleetAddress(0),
      lead_by: "standing",
      bridges: cells([1, 12]),
    },
    {
      ...network(TREE_NETWORK, "tree", "harbour", cells([70, 85])),
      lead: fleetAddress(85),
      lead_by: "standing",
    },
    network("machines", "machines", "the realm's machines", machines),
  ];
}

/**
 * The fleet as the node tells it at `at`, each kind's records under its
 * name: 131 cells, 120 of them named in 44 to 70 characters of Title Case
 * by their windows, nine that need him with what they ask of 60 to 160
 * characters, 50 machines, 49 of them lent and named in 37 characters, one
 * of those unreachable with a cell on it, and six forages on the home
 * machine, plans with long titles among them. Twenty cells are its dense
 * middle, 70 have said nothing, and four were made by a cell of the middle.
 */
function fleetTold(at = AT): Readonly<Record<string, Fields[]>> {
  const iso = (ago: number): string => new Date(at - ago * MINUTE_MS).toISOString();
  const needs: readonly number[] = FLEET.needs;
  const makings: readonly number[] = FLEET.made;
  const standingOf = (index: number): string => {
    if (needs.includes(index)) {
      return "needs-you";
    }
    if (index >= FLEET.parked) {
      return "dormant";
    }
    return index < FLEET.talking && index % 3 === 0 ? "moving" : "quiet";
  };
  const cells: Fields[] = Array.from({ length: FLEET.cells }, (_, index) => {
    const standing = standingOf(index);
    const name = fleetAddress(index);
    const maker = makings.includes(index) ? fleetAddress(index % FLEET.middle) : null;
    const asks = needs.indexOf(index);
    return {
      key: `cell:${name}`,
      name,
      type: "session",
      machine: fleetHost(index),
      quest: `QEST-20261115-${name}`,
      repo: "harbour",
      trees: [
        {
          repo: "github:skiff/harbour",
          branch: `joel/a-heron-reads-the-tide-tables-as-a-gull-does-${index}`,
        },
      ],
      // Every tenth works a tree deep in its quest's folder, the longest path a row is cut to.
      cwd: `/home/tester/harbour/cache/skiff/tern-harness.skiff/wren-workspace/QEST-20261115-${name}${
        index % 10 === 1 ? "/trees/a-heron-reads-the-tide-tables-as-a-gull-does" : ""
      }`,
      since: iso(600 + index),
      // Named by its window, as most cells of a real fleet are: pi's letter, the name, the folder.
      title: `\u03c0 - ${fleetName(index)} - harbour`,
      standing,
      doing: standing === "moving" ? "Splice the next line and whip its end" : null,
      asks: ASKS[asks] ?? null,
      ...(maker === null ? {} : { started_by: maker, started_by_from: "book" }),
      usage: {
        cost_today: 1.2 + index * 0.1,
        context: { limit: 1_000_000, used: 90_000 + index * 1000 },
        turns_today: 12 + index * 17,
        last_turn: iso(standing === "dormant" ? 4 * 24 * 60 : 3 + index * 2),
      },
    };
  });
  const machines: Fields[] = Array.from({ length: FLEET.machines }, (_, nth) => {
    const gone = nth === GONE;
    return {
      key: `machine:${fleetMachine(nth)}`,
      name: fleetMachine(nth),
      state: gone ? "unreachable" : "ready",
      model_name: nth === 0 ? "Workstation" : "A lent machine",
      os: "NixOS 26.05",
      system: "linux",
      cpu: { cores: 16, model: "A processor" },
      memory: 400 * 2 ** 30,
      disk: 492 * 2 ** 30,
      disk_free: (229 + nth) * 2 ** 30,
      disk_band: "roomy",
      power: { on_battery: false, charge: 90 },
      room: {
        memory_available: (366 - nth) * 2 ** 30,
        pressure: gone ? { cpu: 0, memory: 0, io: 0 } : { cpu: 12.5, memory: 3, io: 0 },
        over: [],
      },
      declared: { reach: ["internet"], leaves_at: null },
      measured_at: iso(1),
    };
  });
  return {
    cell: cells,
    machine: machines,
    tie: fleetTies(at),
    fed: [],
    forage: fleetForages(),
    builder: [],
    network: fleetNetworks(machines.map((machine) => String(machine["name"]))),
  };
}

/** The fleet's machine in trouble, by name. */
const TROUBLED = fleetMachine(GONE);

export {
  FLEET,
  fleetAddress,
  fleetMachine,
  fleetName,
  fleetTold,
  HOME,
  MIDDLE_NETWORK,
  TREE_NETWORK,
  TROUBLED,
};

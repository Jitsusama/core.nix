// A made-up fleet of the size and shape of a real one, told as the node
// tells a reading: 131 cells, most named in a long line of Title Case by
// their windows, nine that need him and ask it in a sentence or two, fifty
// machines, all but the home's lent and named in 37 characters, one of
// them unreachable with a cell on it, and plans with long titles. The
// page's layout is held to it: a realm of a few short names hides every
// fault a long name shows, which is how the list and an opened cell came
// to wrap and overlap on a real fleet while every test passed. Every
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

/** How many cells a fleet holds, how many of them need him, are at work and are parked. */
const FLEET = { cells: 131, needs: 9, moving: 27, parked: 23, machines: 50 } as const;

/** The fleet's own machine, which holds a third of its cells, and its forages. */
const HOME = "kestrel";

/** Which of the fleet's machines is unreachable, with one cell on it. */
const GONE = 19;

/** The cells that are an end of most of a fleet's talk. */
const HUBS = [0, 9, 10, 11];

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

/** Whether the fleet's cell at `index` talks with any other: four in ten have said nothing. */
const talks = (index: number): boolean => index < 4 || (index >= 9 && index < 83);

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
      0,
      'Their keeper said at 19:47 on the quay, word for word: "we need these boats rigged ' +
        "and fed from the harbour's own stores, with every line checked twice and logged, " +
        "so that no skiff, tern or wren ever waits on a hand that is busy elsewhere when " +
        'the spring tide comes in".',
      [
        plan(
          "PLAN-F0000-RIG",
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

/** The ties of a fleet, heard up to `at`: each talker with a hub, the hubs with many, and a lattice. */
function fleetTies(at: number): Fields[] {
  const talkers = Array.from({ length: FLEET.cells }, (_, index) => index).filter(talks);
  const ties = new Map<string, Fields>();
  const tie = (one: number, other: number): void => {
    const [a, b] = one < other ? [one, other] : [other, one];
    const key = `tie:${fleetAddress(a)}~${fleetAddress(b)}`;
    if (one === other || ties.has(key)) {
      return;
    }
    const busy = (a * 7 + b * 13) % 40;
    const heard = at - ((a + b) % 9) * 40 * MINUTE_MS;
    const lately = at - heard < 60 * MINUTE_MS;
    ties.set(key, {
      key,
      heard,
      hour: lately ? [Math.floor(busy / 4), Math.floor(busy / 9)] : [0, 0],
      today: [busy, Math.floor(busy / 2)],
      strength: 1 + busy,
    });
  };
  const count = talkers.length;
  for (const [place, talker] of talkers.entries()) {
    tie(talker, HUBS[place % HUBS.length] ?? 0);
    for (const step of [1, 5, 13]) {
      tie(talker, talkers[(place + step) % count] ?? 0);
    }
  }
  for (const [nth, hub] of HUBS.entries()) {
    for (let each = 0; each < 34 + nth * 2; each += 1) {
      tie(hub, talkers[(hub * 7 + each * 2 + nth) % count] ?? 0);
    }
  }
  return [...ties.values()];
}

/**
 * The fleet as the node tells it at `at`, each kind's records under its
 * name: 131 cells, 120 of them named in 44 to 70 characters of Title Case
 * by their windows, nine that need him with what they ask of 60 to 160
 * characters, 50 machines, 49 of them lent and named in 37 characters, one
 * of those unreachable with a cell on it, and six forages on the home
 * machine, plans with long titles among them. Four cells are an end of
 * most of its talk and four in ten have said nothing.
 */
function fleetTold(at = AT): Readonly<Record<string, Fields[]>> {
  const iso = (ago: number): string => new Date(at - ago * MINUTE_MS).toISOString();
  const standingOf = (index: number): string => {
    if (index < FLEET.needs) {
      return "needs-you";
    }
    if (index < FLEET.needs + FLEET.moving) {
      return "moving";
    }
    return index >= FLEET.cells - FLEET.parked ? "dormant" : "quiet";
  };
  const cells: Fields[] = Array.from({ length: FLEET.cells }, (_, index) => {
    const standing = standingOf(index);
    const name = fleetAddress(index);
    let maker: string | null = null;
    if (index === 12) {
      maker = "ENDED0";
    } else if (index > 12 && index % 2 === 0) {
      maker = fleetAddress(HUBS[index % HUBS.length] ?? 0);
    }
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
        index % 10 === 0 ? "/trees/a-heron-reads-the-tide-tables-as-a-gull-does" : ""
      }`,
      since: iso(600 + index),
      // Named by its window, as most cells of a real fleet are: pi's letter, the name, the folder.
      title: `\u03c0 - ${fleetName(index)} - harbour`,
      standing,
      doing: standing === "moving" ? "Splice the next line and whip its end" : null,
      asks: index < FLEET.needs ? (ASKS[index] ?? null) : null,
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
  };
}

/** The fleet's machine in trouble, by name. */
const TROUBLED = fleetMachine(GONE);

export { FLEET, fleetAddress, fleetMachine, fleetName, fleetTold, HOME, TROUBLED };

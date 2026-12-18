// What each cell is called on the map. Joel, 15 Nov: "how do we have tons
// of unnamed cells on the mycelium site?" Half the node's cells were lanes
// of a heavy checkout whose only title was pi's window, drawn as "Unnamed
// cell on" their machine. A cell is named by the best it has, in order, and
// only one with nothing at all is named by where it runs.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { brief, nameOf, telling } from "../names.ts";

/** A heavy checkout's lane as the node lists one: pi's window, and nothing else of its own. */
const LANE = { window: "π - world", purpose: null, machine: "node 2", cwd: "/world" };

/** Everything a lane may come to say, each a rung below the one before. */
const SAYS = {
  plan: { plan: "PLAN-20261115-HARBR1", item: 3, next: "Caulk the seams along the keel", at: "" },
  subjects: ["Tide tables", "Charts"],
  quest: "QEST-20261115-TIDES1",
  repo: "harbour",
  trees: [{ key: "harbour-tides", repo: "github:jitsusama/harbour", branch: "jsama/tides" }],
  starter: "SKIFF1",
};

it("names a cell by its window, else its title cut short, as before", () => {
  const titled = { window: "π - Rig The Skiff - harbour", purpose: "Rig the Skiff for the Season" };
  assert.deepEqual(nameOf(titled), { short: "Rig The Skiff", from: "window" });
  assert.deepEqual(nameOf({ window: null, purpose: "Count the Cleats on the Port Side Rail" }), {
    short: "Count the Cleats",
    from: "purpose",
  });
  assert.deepEqual(
    nameOf({ window: "π - Rig The Skiff for the... - harbour", purpose: null }),
    { short: "Rig The Skiff for the", from: "window" },
    "a window cut short, with no title, should still name it",
  );
});

it("never names a cell by pi's window title", () => {
  // The lane runs in a folder of another word than its window's, so a
  // window's word leaking into the name would show.
  for (const window of ["π - world", "π - work", "π - trees"]) {
    const named = nameOf({ ...LANE, cwd: "/home/tester/harbour", window });
    assert.deepEqual(
      named,
      { short: "harbour on node 2", from: "place" },
      `${window} named a cell`,
    );
  }
});

it("names a lane by the title its window holds in start-world's form, never its quest's id", () => {
  // start-world titles a lane's window "π - <quest> <owner> <title>":
  // the title is known, so it names the lane, cut short as any title is,
  // and a " - " inside the title splits nothing off it.
  const started = (window: string) => nameOf({ ...LANE, window, quest: SAYS.quest });
  assert.deepEqual(started(`π - ${SAYS.quest} SKIFF1 Caulk the Seams Along the Keel`), {
    short: "Caulk the Seams Along",
    from: "purpose",
  });
  assert.deepEqual(started(`π - ${SAYS.quest} SKIFF1 Mend Sails - Port Side`), {
    short: "Mend Sails - Port Side",
    from: "purpose",
  });
  assert.deepEqual(started(`π - ${SAYS.quest} 5EE13D6E Chart the Bay`), {
    short: "Chart the Bay",
    from: "purpose",
  });
  assert.deepEqual(
    started("π - TIDES1 SKIFF1 Chart the Bay"),
    { short: "Chart the Bay", from: "purpose" },
    "a lane on a quest minted bare lost its title",
  );
  assert.deepEqual(
    started("π - HYPH-20261115-TIDES1 SKIFF1 Chart the Bay"),
    { short: "Chart the Bay", from: "purpose" },
    "a lane on a hypha whose id says HYPH lost its title",
  );
  // With no title after its owner, the window says nothing of the work.
  assert.deepEqual(started(`π - ${SAYS.quest} SKIFF1`), { short: SAYS.quest, from: "quest" });
  for (const blank of [" ", "   "]) {
    assert.deepEqual(
      started(`π - ${SAYS.quest} SKIFF1 ${blank}`),
      { short: SAYS.quest, from: "quest" },
      `a title of only spaces (${blank.length}) named the lane`,
    );
  }
  assert.deepEqual(
    started(`π - ${SAYS.quest} SKIFF1   Chart the Bay  `),
    { short: "Chart the Bay", from: "purpose" },
    "a padded title kept its padding",
  );
  assert.deepEqual(
    started(`π - ${SAYS.quest} SKIFF1 Chart the Bay\n`),
    { short: "Chart the Bay", from: "purpose" },
    "a title with a line break after it went unread",
  );
});

it("names a lane whose start-world title was cut short by its purpose, where that goes on", () => {
  const window = `π - ${SAYS.quest} SKIFF1 Mend the...`;
  assert.deepEqual(
    nameOf({ ...LANE, window, purpose: "Mend the Mainsail" }),
    { short: "Mend the Mainsail", from: "purpose" },
    "a title cut short kept its ellipsis over the purpose it began",
  );
  assert.deepEqual(
    nameOf({ ...LANE, window, purpose: "Chart the Bay" }),
    { short: "Mend the...", from: "purpose" },
    "a purpose of other words took the place of the window's title",
  );
  // Each guard alone: a title not cut short, one cut inside rather than at
  // its end, and a purpose that says no more than the cut kept.
  const titled = (title: string, purpose: string) =>
    nameOf({ ...LANE, window: `π - ${SAYS.quest} SKIFF1 ${title}`, purpose }).short;
  assert.equal(
    titled("Mend Sails", "Mend Sails and the Jib"),
    "Mend Sails",
    "a whole title gave way to a purpose",
  );
  assert.equal(
    titled("Wait... Then Sail", "Wait Then Sail Home"),
    "Wait... Then Sail",
    "an ellipsis written inside a title was read as a cut",
  );
  // Only the cut's end anchor keeps this one whole: read anywhere, its
  // ellipsis would leave words the purpose begins with.
  assert.equal(
    titled("Wait ...Then Sail", "Wait Then Sail Home"),
    "Wait ...Then Sail",
    "an ellipsis inside a title, before a word, was read as a cut",
  );
  assert.equal(
    titled("Mend Sails...", "Mend Sails"),
    "Mend Sails...",
    "a purpose saying only what the cut kept took the title's place",
  );
  assert.equal(titled("Mend the\u2026", "Mend the Mainsail"), "Mend the Mainsail");
});

it("names a cell with no window or title of its own by the best it has, in order", () => {
  const rungs: [Partial<typeof SAYS>, string, string][] = [
    [SAYS, "Caulk the seams along", "plan"],
    [{ ...SAYS, plan: undefined }, "Tide tables", "subject"],
    [{ ...SAYS, plan: undefined, subjects: [] }, "QEST-20261115-TIDES1", "quest"],
    [{ repo: "harbour", trees: SAYS.trees, starter: "SKIFF1" }, "tides in harbour", "repository"],
    [{ starter: "SKIFF1" }, "started by SKIFF1", "starter"],
    [{}, "world on node 2", "place"],
  ];
  for (const [says, short, from] of rungs) {
    assert.deepEqual(nameOf({ ...LANE, ...says }), { short, from }, `named from ${from}`);
  }
});

it("reads a repository from a tree where the cell names none, and names it alone without a branch", () => {
  assert.equal(nameOf({ ...LANE, trees: SAYS.trees }).short, "tides in harbour");
  assert.equal(nameOf({ ...LANE, repo: "harbour" }).short, "harbour");
  assert.equal(
    nameOf({
      ...LANE,
      repo: "github:jitsusama/harbour",
      trees: [{ key: "h", repo: "local:oars", branch: "jsama/tides", commit: "ab12" }],
    }).short,
    "harbour",
    "a tree of another repository says nothing of this one",
  );
});

it("passes over what says nothing: a blank, pi's window, or a field of another kind", () => {
  const empty = {
    plan: { next: "  " },
    subjects: ["", "π - world", 7],
    quest: "",
    repo: "",
    trees: "harbour",
    starter: "",
  };
  assert.deepEqual(nameOf({ ...LANE, ...empty }), { short: "world on node 2", from: "place" });
  assert.deepEqual(nameOf({ ...LANE, plan: "Caulk", subjects: [7, "Charts"] }), {
    short: "Charts",
    from: "subject",
  });
  // Fields a reader could only fail on, unless it asks of each its kind:
  // none of these is read as a plan, subjects or trees.
  const otherKinds = { plan: null, subjects: "Charts", trees: "harbour", quest: SAYS.quest };
  assert.deepEqual(nameOf({ ...LANE, ...otherKinds }), { short: SAYS.quest, from: "quest" });
});

it("names a cell nothing is known of by where it runs, never as unnamed", () => {
  const nowhere = [
    { window: null, purpose: null },
    { window: null, purpose: null, machine: "kestrel" },
    { window: "π - world", purpose: null, machine: "kestrel", cwd: "/" },
    { window: "π - world", purpose: null, cwd: "/home/tester/" },
  ];
  assert.deepEqual(
    nowhere.map((cell) => nameOf(cell)),
    [
      { short: "a cell on no machine", from: "place" },
      { short: "a cell on kestrel", from: "place" },
      { short: "a cell on kestrel", from: "place" },
      { short: "tester on no machine", from: "place" },
    ],
  );
});

// Joel, 12 Dec, of his fleet's map: "text hides most of the network". Its names ran to 75
// characters and lay whole across the web, so a name at rest is cut to a few words.
it("cuts a long name at a word's end, with three full stops, and leaves a short one whole", () => {
  assert.equal(brief("Rig The Skiff", 28), "Rig The Skiff");
  assert.equal(
    brief("Chart The Harbour Before The Spring Tides Turn", 28),
    "Chart The Harbour Before...",
  );
  assert.equal(brief("Mend The Sails Of The Kestrel And The Tern", 28), "Mend The Sails...");
  assert.equal(brief("Heron: Sound The Channel Past The Bar", 12), "Heron...", "no stop before");
  const whole = "Sound And Raise The Osprey Charts While The Weather Holds";
  assert.equal(brief(whole, 64), whole, "one that fits its room is whole");
  assert.ok(brief(`${whole} ${whole}`, 64).length <= 64, "and the stops are inside its room");
});

it("cuts inside a word longer than the room, sooner than say more than the room holds", () => {
  assert.equal(brief("harbour-master-of-the-northern-quay", 12), "harbour-m...");
  assert.equal(brief("Wren harbour-master-of-the-northern-quay", 12), "Wren...");
});

// A cell's name is its window's title, which whatever runs in the cell writes: a character
// there may be two of a string's units, or several joined as one. Cut by units, a name
// ended on half of one, which is drawn as a box.
it("cuts a word between characters as a reader sees them, never inside one", () => {
  const boats = "\u{1F6F6}".repeat(30);
  assert.equal(brief(boats, 12), `${"\u{1F6F6}".repeat(9)}...`, "a character of two units");
  const crew = "\u{1F469}\u200D\u{1F469}\u200D\u{1F467}\u200D\u{1F466}";
  assert.equal(brief(crew.repeat(20), 12), `${crew.repeat(9)}...`, "four joined as one");
  const accented = "e\u0301".repeat(30);
  assert.equal(brief(accented, 12), `${"e\u0301".repeat(9)}...`, "a letter and its accent");
  for (const cut of [brief(boats, 12), brief(crew.repeat(20), 12), brief(`Wren ${boats}`, 8)]) {
    assert.ok(cut.isWellFormed(), `${JSON.stringify(cut)} ends on half a character`);
  }
  assert.equal(brief(`Wren ${boats}`, 12), "Wren...", "and still at a word's end where it can");
});

it("counts a name's room in characters as a reader sees them", () => {
  const boats = "\u{1F6F6}".repeat(12);
  assert.equal(brief(boats, 12), boats, "twelve characters of two units each fit a room of 12");
  const crew = "\u{1F469}\u200D\u{1F469}\u200D\u{1F467}\u200D\u{1F466}".repeat(3);
  assert.equal(brief(`Rig ${crew}`, 12), `Rig ${crew}`, "seven characters, though 37 units");
});

// A name at rest says two words or nothing; one whose first word no cut holds was never
// said at rest at all, nor was one that is a single word written with stops of its own.
it("tells a cell by its name whole, by two words of it, or by a first word no cut holds", () => {
  const long = "Supercalifragilisticexpialidocious Harbour Lights";
  assert.equal(brief(long, 28), "Supercalifragilisticexpia...");
  assert.ok(telling(brief(long, 28), long), "cut inside the one word it has room for");
  assert.ok(telling(brief(brief(long, 28), 20), long), "and so is its shorter cut");
  assert.ok(
    telling("Deploying...", "Deploying..."),
    "one word written with its own stops is whole",
  );
  assert.ok(telling("Launcher", "Launcher"), "and so is one word");
  assert.ok(telling("Sound The Channel...", "Sound The Channel Before The Tide Turns"));
});

it("tells nothing by one whole word and an ellipsis, where the next word was only too long", () => {
  const cut = "Sound Internationalization Before The Tide Turns";
  assert.equal(brief(cut, 28), "Sound...");
  assert.equal(telling(brief(cut, 28), cut), false, "one word cut at its end says too little");
  const stopped = "Harbour: A Lighthouse's Keeper Counts The Boats";
  assert.equal(brief(brief(stopped, 28), 20), "Harbour...");
  assert.equal(telling("Harbour...", stopped), false, "nor one that lost only the stop after it");
});

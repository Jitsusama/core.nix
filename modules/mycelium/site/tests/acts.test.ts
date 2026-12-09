// What a cell's drawer offers, first to last, and what it asks, said whole:
// Go to It leads, since a cell that needs Joel is one he must reach, and a
// question is never cut to its last line.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { ACT_WORDS, askedOf, cellActs, goLink } from "../acts.ts";

const session = { address: "TERN02", host: "kestrel", receptor: false, foraged: true };

it("leads a session's drawer with Go to It, to its window on its machine", () => {
  const acts = cellActs(session);
  assert.deepEqual(
    acts.map((each) => each.act),
    ["go", "talk", "sprout", "forage"],
    "Go to It should come first, then talking, new work and what it is for",
  );
  assert.deepEqual(
    acts[0],
    { act: "go", words: "Go to It", href: "mycelium:cell/TERN02@kestrel/go" },
    "Go to It should go to the cell's window, naming the machine it runs on",
  );
  assert.equal(
    acts[1]?.act === "talk" ? acts[1].href : null,
    "mycelium:cell/TERN02@kestrel",
    "talking should open the cell's talk, not go to its window",
  );
});

it("goes to a cell whose machine has no name a link may carry by its address alone", () => {
  assert.equal(
    goLink("TERN02", null),
    "mycelium:cell/TERN02/go",
    "no machine should mean the address alone",
  );
  assert.equal(
    goLink("TERN02", "not a machine"),
    "mycelium:cell/TERN02/go",
    "a misshaped machine should be left out",
  );
});

it("offers no way to a cell whose address no link may carry", () => {
  assert.equal(
    goLink("tern02", "kestrel"),
    null,
    "a lower-case address isn't one the launcher reaches",
  );
  assert.deepEqual(
    cellActs({ ...session, address: "not-an-address" }).map((each) => each.act),
    ["forage"],
    "only what it is for should be offered",
  );
});

it("offers a receptor only what it is for, since there is no window to go to", () => {
  assert.deepEqual(
    // An address a session's link would carry, so only `receptor` withholds
    // Go to It and talking.
    cellActs({ ...session, receptor: true }).map((each) => each.act),
    ["forage"],
    "a receptor should offer neither Go to It nor talking",
  );
  assert.deepEqual(
    cellActs({ ...session, foraged: false }).map((each) => each.words),
    [ACT_WORDS.go, ACT_WORDS.talk, ACT_WORDS.sprout],
    "a cell with no forage should offer no link to one",
  );
});

// A cell on a machine borrowed from a basin runs away from home, which
// no basin's machine is, so its drawer offers to carry its quest home:
// a link the launcher opens on the cell's own row, its Carry Home
// selected, where only his Return carries it. The map knows no other
// machine as away, so it offers a cell on any other no carry, and the
// launcher's row carries a quest alone, so a cell on none is offered none.
const onQuest = { ...session, lent: true, quest: "QEST-20261115-TIDES1" };

it("offers to carry home a cell on a basin's machine, after talking to it", () => {
  const acts = cellActs(onQuest);
  assert.deepEqual(
    acts.map((each) => each.act),
    ["go", "talk", "carry", "sprout", "forage"],
    "Carry It Home should come after talking and before new work",
  );
  assert.deepEqual(
    acts[2],
    { act: "carry", words: "Carry It Home", href: "mycelium:cell/TERN02@kestrel/carry" },
    "it should hand the launcher the cell and the machine it runs on, at the carry step",
  );
  assert.equal(
    ACT_WORDS.carry,
    "Carry It Home",
    "its words should be said the same in every drawer",
  );
});

const offers = (cell: Parameters<typeof cellActs>[0]) =>
  cellActs(cell).some((each) => each.act === "carry");

it("offers no carry to a cell on a machine of no basin, a receptor or one no link reaches", () => {
  assert.deepEqual(
    [
      offers({ ...onQuest, lent: undefined }),
      offers({ ...onQuest, lent: false }),
      offers({ ...onQuest, receptor: true }),
      offers({ ...onQuest, address: "not-an-address" }),
    ],
    [false, false, false, false],
    "only a session on a basin's machine whose address a link may carry should be offered it",
  );
});

// The launcher's row offers Carry Home only of a quest, by its whole id or
// its six characters (modules/agents/src/row.rs), so the map offers a link
// there to no other cell: its click would open on a row with none.
it("offers a carry only to a cell on a quest, as the launcher's row does", () => {
  const withQuest = (quest: string | null | undefined) => offers({ ...onQuest, quest });
  assert.deepEqual(
    [withQuest("TIDES1"), withQuest(undefined), withQuest(null), withQuest("")],
    [true, false, false, false],
    "a quest's six characters are one; a cell that says no quest has none to carry",
  );
  assert.deepEqual(
    [
      withQuest("Mend the Sails"),
      withQuest("QEST-2026-TIDES1"),
      withQuest("tides1"),
      withQuest("TIDES12"),
      withQuest("QEST-20261115-TIDES1 and more"),
      withQuest("a QEST-20261115-TIDES1"),
    ],
    [false, false, false, false, false, false],
    "what isn't shaped as a quest's id is none the launcher would carry",
  );
});

it("says what a cell asks whole, its paragraphs, lines and indentation kept", () => {
  const asked =
    "\n  The signing key is ready to deploy, and the house reports sign with it.\r\n\r\n" +
    "Three things are left:\r1. The Mac's copy job.\n" +
    "  2. The signing pause: yes, no or partly?  \n\n\n";
  assert.deepEqual(
    askedOf({ wants: "2. The signing pause: yes, no or partly?", asked }),
    [
      ["  The signing key is ready to deploy, and the house reports sign with it."],
      [
        "Three things are left:",
        "1. The Mac's copy job.",
        "  2. The signing pause: yes, no or partly?",
      ],
    ],
    "the whole question should be said, never only its last line, " +
      "its old Mac line ends read as breaks",
  );
});

it("reads a whole text or short line of another kind as none", () => {
  assert.deepEqual(
    askedOf({ wants: "Which thread?", asked: 7 as unknown as string }),
    [["Which thread?"]],
    "a whole text that isn't words should fall back to the short line",
  );
  assert.deepEqual(
    askedOf({ wants: ["Which"] as unknown as string }),
    [],
    "a short line that isn't words should say nothing rather than throw",
  );
});

it("falls back to the short line where the session says nothing longer", () => {
  assert.deepEqual(
    askedOf({ wants: "Which thread: the waxed or the plain?" }),
    [["Which thread: the waxed or the plain?"]],
    "a session that says only its short line should still be heard",
  );
  assert.deepEqual(
    askedOf({ wants: "Which thread?", asked: " \n " }),
    [["Which thread?"]],
    "a blank whole text should read as none",
  );
  assert.deepEqual(askedOf({ wants: null }), [], "a cell asking nothing should say nothing");
});

// A cell's record says how many terminals its holder counts joined
// (`joined`) and, while none is, since when (`unjoined_since`). These
// prove what the map reads of the two (windows.ts): a count where one
// is said; a window lost only where none is joined since a time later
// than the session's start, so a session nobody ever joined is never
// told as having lost one; and nothing known where the record says no
// count, which is never read as nobody there.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { cellActs } from "../acts.ts";
import { latestLeftFirst, windowsOf, windowWords } from "../windows.ts";

const STARTED = "2026-12-09T01:00:00Z";
const when = (iso: string) => `at ${iso.slice(11, 16)}`;

it("says nothing is known of a cell whose record says no count", () => {
  assert.equal(windowsOf({ since: STARTED }), null);
  assert.equal(windowsOf({ since: STARTED, unjoined_since: "2026-12-09T03:30:00Z" }), null);
});

it("reads a count of another kind as not known rather than as none", () => {
  for (const joined of ["0", null, -1, 0.5, Number.NaN, [], true]) {
    assert.equal(windowsOf({ joined, since: STARTED }), null, String(joined));
  }
});

it("says how many are joined, and no time, where one is", () => {
  assert.deepEqual(windowsOf({ joined: 2, since: STARTED }), {
    joined: 2,
    since: null,
    at: null,
    lost: false,
    never: false,
  });
  // A time said beside a count is the node's to leave out, and is not read.
  assert.deepEqual(
    windowsOf({ joined: 1, unjoined_since: "2026-12-09T03:30:00Z", since: STARTED }),
    {
      joined: 1,
      since: null,
      at: null,
      lost: false,
      never: false,
    },
  );
});

it("tells a window lost where none is joined since after the session started", () => {
  assert.deepEqual(
    windowsOf({ joined: 0, unjoined_since: "2026-12-09T03:30:00Z", since: STARTED }),
    {
      joined: 0,
      since: "2026-12-09T03:30:00Z",
      at: Date.parse("2026-12-09T03:30:00Z"),
      lost: true,
      never: false,
    },
  );
});

it("tells a session nobody joined as never joined, where its holder started no later than it", () => {
  // A record that says no time one left.
  for (const unjoined of [undefined, null]) {
    assert.deepEqual(windowsOf({ joined: 0, unjoined_since: unjoined, since: STARTED }), {
      joined: 0,
      since: null,
      at: null,
      lost: false,
      never: true,
    });
  }
  // A holder says its own start, which is no later than the session's.
  for (const unjoined of ["2026-12-09T00:59:58Z", STARTED]) {
    assert.deepEqual(windowsOf({ joined: 0, unjoined_since: unjoined, since: STARTED }), {
      joined: 0,
      since: unjoined,
      at: Date.parse(unjoined),
      lost: false,
      never: true,
    });
  }
});

it("reads a session taken up again and not joined since as lost, which it may not be", () => {
  // Known to read wrong of a session that never had a window: its new
  // holder's start is said as when the last left, later than the
  // session's first start, and the two words can't tell that from a
  // terminal that left. Mycelium's to mend, by saying which it was.
  const taken = "2026-12-09T05:00:00Z";
  assert.equal(windowsOf({ joined: 0, unjoined_since: taken, since: STARTED })?.lost, true);
});

it("tells neither lost nor never where a time is said that it can't weigh", () => {
  assert.deepEqual(windowsOf({ joined: 0, unjoined_since: "soon", since: STARTED }), {
    joined: 0,
    since: null,
    at: null,
    lost: false,
    never: false,
  });
  assert.deepEqual(windowsOf({ joined: 0, unjoined_since: "2026-12-09T03:30:00Z" }), {
    joined: 0,
    since: "2026-12-09T03:30:00Z",
    at: Date.parse("2026-12-09T03:30:00Z"),
    lost: false,
    never: false,
  });
});

it("orders the lost by when the last left, the latest first, however each time is written", () => {
  const lost = (unjoinedSince: string) =>
    windowsOf({ joined: 0, unjoined_since: unjoinedSince, since: STARTED });
  const cells = [
    lost("2026-12-09T03:30:00-05:00"),
    lost("2026-12-09T05:00:00Z"),
    lost("2026-12-09T05:00:00.5Z"),
  ].filter((windows) => windows !== null);
  assert.deepEqual(
    cells.sort(latestLeftFirst).map((windows) => windows.since),
    ["2026-12-09T03:30:00-05:00", "2026-12-09T05:00:00.5Z", "2026-12-09T05:00:00Z"],
  );
});

it("says each in the drawer's words, and not known as not known", () => {
  const said = (cell: object) => windowWords(windowsOf(cell), when);
  assert.equal(said({}), "not known: its record says no count");
  assert.equal(said({ joined: 1 }), "one terminal joined");
  assert.equal(said({ joined: 3 }), "3 terminals joined");
  assert.equal(
    said({ joined: 0, unjoined_since: "2026-12-09T03:30:00Z", since: STARTED }),
    "none joined since its last left, at 03:30",
  );
  for (const never of [{}, { unjoined_since: "2026-12-09T00:59:58Z" }]) {
    assert.equal(
      said({ joined: 0, since: STARTED, ...never }),
      "none joined, and none has been since it last started",
    );
  }
  // A time it can't weigh is not said as never.
  for (const unknown of [
    { unjoined_since: "soon", since: STARTED },
    { unjoined_since: "2026-12-09T03:30:00Z" },
  ]) {
    assert.equal(said({ joined: 0, ...unknown }), "none joined; whether one has been is not known");
  }
});

it("offers to open a window on a cell with none, and to go to it otherwise", () => {
  const cell = { address: "REEF03", host: "skiff", receptor: false, foraged: false };
  const first = (more: object) => cellActs({ ...cell, ...more })[0];
  assert.equal(first({ windowless: true })?.words, "Open a Window on It");
  assert.equal(first({ windowless: false })?.words, "Go to It");
  assert.equal(first({})?.words, "Go to It");
  // The link is the same either way: the launcher opens one where none is.
  assert.deepEqual(first({ windowless: true }), {
    act: "go",
    words: "Open a Window on It",
    href: "mycelium:cell/REEF03@skiff/go",
  });
  assert.deepEqual(first({}), {
    act: "go",
    words: "Go to It",
    href: "mycelium:cell/REEF03@skiff/go",
  });
});

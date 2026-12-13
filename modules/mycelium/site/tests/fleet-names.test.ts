// The names on a fleet's realm, the shape Joel's own has: 131 cells, 120 of
// them named in 40 to 75 characters, a dense middle of twenty, nine that need
// him. On 12 December 2026 he opened the map on it and said "text hides most
// of the network": seventeen names lay whole across the middle, and once
// those were cut short, hairs of 350 to 450 px ran across the web from names
// stood at its far side. These hold the whole of the naming, from the web to
// each name's box and its hair, at the whole web and closer, with each word
// as wide as its letters (fleet-said.ts). How few and how light the names
// are is marks-first.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { groundOf, keepOf, laidOut } from "../layout.ts";
import { linesOf, type Scene, saidOf, shownOf } from "../scene.ts";
import { hangOf, roomOf, viewOf, WHOLE } from "../view.ts";
import { bodiesOf, nearOf, springsOf, type Web } from "../web.ts";
import { about, clearedAt, middleOf, spanOf } from "../zoom.ts";
import { FLEET } from "./fleet.ts";
import {
  DESK,
  DESKS,
  made,
  marksUnder,
  NARROW,
  PHONE,
  said,
  stoodOf,
  THINS,
  WIDE,
  web,
  wide,
} from "./fleet-said.ts";
import { crosses, hairFaults, pierces } from "./ground.ts";

/** A word that opens with a capital, as each of a name in Title Case does. */
const CAPITAL = /^[A-Z]/u;

it("is a fleet's size and shape", () => {
  const cells = [...web.marks.values()].filter((mark) => mark.cell !== null);
  assert.equal(cells.length, FLEET.cells);
  assert.equal(web.pairs.length, FLEET.pairs);
  const long = cells.filter((mark) => {
    const { length } = mark.cell?.short ?? "";
    return length >= 40 && length <= 75;
  });
  assert.equal(long.length, 120, "names of 40 to 75 characters");
  const words = long.flatMap((mark) => (mark.cell?.short ?? "").split(" "));
  assert.ok(
    words.every((word) => CAPITAL.test(word)),
    "each word of them capitalised",
  );
  assert.equal(cells.filter((mark) => mark.cell?.standing === "asks").length, FLEET.needs.length);
  const busy = cells.filter((mark) => mark.degree >= 10).length;
  assert.ok(busy >= FLEET.middle && busy < FLEET.middle + 4, `${busy} cells talk with ten or more`);
  assert.equal(cells.filter((mark) => mark.degree === 0).length, 70, "and its silent");
});

for (const [name, frame, fewest] of DESKS) {
  it(`says no name over a heavy line, a mark or another name at ${name}, but the cursor's own`, () => {
    const { names, shown, lines } = said(frame);
    const standing = names.filter((each) => each.named.id !== made.cursor);
    assert.ok(standing.length >= 6, `only ${standing.length} names stand`);
    for (const { named, asked } of standing) {
      const over = lines.heavy.filter((run) => crosses(run, named.box));
      assert.equal(over.length, 0, `${asked.words} lies over ${over.length} heavy lines`);
      const marks = marksUnder(shown, named.box);
      assert.equal(marks.length, 0, `${asked.words} lies over ${marks.length} marks`);
    }
    for (const [at, one] of names.entries()) {
      for (const other of names.slice(at + 1)) {
        const apart =
          one.named.box.x1 <= other.named.box.x0 ||
          other.named.box.x1 <= one.named.box.x0 ||
          one.named.box.y1 <= other.named.box.y0 ||
          other.named.box.y1 <= one.named.box.y0;
        assert.ok(apart, `${one.asked.words} meets ${other.asked.words}`);
      }
    }
  });

  // On a real fleet at 1024 by 700 hairs of 350 to 450 px ran from marks at the web's edge
  // across the whole web, through the words of other names and over each other.
  it(`keeps every hair short and across nothing said at ${name}, the keys on each cell that needs him in turn`, () => {
    const faults = hairFaults(stoodOf(said(frame, WHOLE, null).names)).map(
      (fault) => `at rest, ${fault}`,
    );
    let led = 0;
    for (const cursor of made.asks) {
      const { names } = said(frame, WHOLE, cursor);
      assert.ok(names.at(-1)?.here, `the keys' own name is said on ${cursor}`);
      faults.push(...hairFaults(stoodOf(names)).map((fault) => `the keys on ${cursor}, ${fault}`));
      led += names.filter((each) => each.named.lead !== undefined).length;
    }
    assert.ok(led > 0, "no name stood on a hair, proving nothing of hairs");
    // Closer, the head keeps the corner its ink takes: a hair runs through it no more than
    // a name stands in it.
    const ground = { view: WHOLE, frame, span: spanOf(said(frame).places.values()) };
    for (const z of [2.25, 4]) {
      const view = about(ground, middleOf(frame), z);
      for (const cursor of made.asks) {
        const { names } = said(frame, view, cursor);
        const stood = stoodOf(names);
        faults.push(...hairFaults(stood).map((fault) => `${z} times in on ${cursor}, ${fault}`));
        for (const { id, lead } of stood) {
          const under = clearedAt(frame, view).some(
            (head) => lead !== undefined && pierces(lead, head),
          );
          assert.equal(under, false, `${z} times in, the hair to ${id} runs under the head`);
        }
      }
    }
    assert.deepEqual(faults, []);
  });

  it(`says each cell that needs him at ${name} in words or by its ring, short, over none of the web and none past the ground`, () => {
    const { names, shown, lines } = said(frame, WHOLE, null);
    const urgent = names.filter((each) => !each.asked.minor);
    const worded = new Set(urgent.map((each) => each.named.id));
    assert.ok(
      [...worded].every((id) => made.asks.includes(id)),
      "none but those that need him is said so",
    );
    assert.ok(urgent.length >= fewest, `${urgent.length} of the nine are said in words`);
    for (const id of made.asks) {
      // A mark that is drawn and needs him wears its ring (stage.ts), named or not.
      const ringed = shown.get(id)?.mark.cell?.standing === "asks";
      assert.ok(ringed, `${id} is neither said in words nor drawn with its ring`);
    }
    const [ground, keep] = [groundOf(frame), keepOf(frame)];
    for (const { named, asked, classes } of names) {
      assert.ok(asked.words.length <= 28, `${asked.words} is not short`);
      const inside =
        named.box.x0 >= ground.x0 - 4 &&
        named.box.x1 <= ground.x1 + 4 &&
        named.box.y0 >= ground.y0 - 6 &&
        named.box.y1 <= ground.y1 - THINS;
      assert.ok(inside, `${asked.words} leaves the ground: ${JSON.stringify(named.box)}`);
      assert.ok(
        !(named.box.x0 < keep.x1 && named.box.y0 < keep.y1),
        `${asked.words} is under the head`,
      );
      const over = lines.heavy.filter((run) => crosses(run, named.box)).length;
      const under = marksUnder(shown, named.box).length;
      assert.deepEqual([over, under], [0, 0], `${asked.words} lies over the web`);
      // The words drawn are the cut that was placed: its box is as wide as they draw.
      const drawn = wide(asked, classes);
      assert.ok(
        Math.abs(named.box.x1 - named.box.x0 - drawn) < 0.01,
        `${asked.words} draws ${drawn} px wide in a box of ${named.box.x1 - named.box.x0}`,
      );
    }
  });
}

it("lets the cursor's own name lie over a mark that talks with no one, and no standing name, with the keys on each cell in turn", () => {
  assert.ok(web);
  // How many of the keys' own names stand clear of the web, how many of those over a mark
  // that talks with no one, and how many lie by their marks over the web for want of a place.
  let [clear, faint, settled] = [0, 0, 0];
  for (const cursor of web.marks.keys()) {
    const { names, shown, lines } = said(DESK, WHOLE, cursor);
    for (const { named, asked, here } of names) {
      const silent = marksUnder(shown, named.box).filter((each) => each.mark.drawn === "silent");
      assert.ok(here || silent.length === 0, `${asked.words} lies over a silent mark`);
    }
    const own = names.find((each) => each.here);
    assert.ok(own, `the keys' own name is said on ${cursor}`);
    // A mark at the ground's foot is named over itself, never down where the map thins out.
    const low = own.named.box.y1 - (groundOf(DESK).y1 - THINS);
    assert.ok(low <= 0, `${own.asked.words} ends ${low} px into the thinning ground`);
    const under = marksUnder(shown, own.named.box);
    const lain = [
      ...under.filter((each) => each.mark.drawn !== "silent"),
      ...under.filter((each) => each.mark.cell?.standing === "asks"),
      ...lines.heavy.filter((run) => crosses(run, own.named.box)),
    ];
    // With no clear place it lies by its mark, the last resort that is the keys' alone.
    const hung = lain.length > 0 && own.named.lead !== undefined;
    assert.equal(hung, false, `${own.asked.words} lies over the web on a hair`);
    settled += lain.length > 0 ? 1 : 0;
    clear += lain.length > 0 ? 0 : 1;
    faint += lain.length === 0 && under.length > 0 ? 1 : 0;
  }
  assert.ok(faint > 0, "none stood clear over a mark that talks with no one and wears no ring");
  assert.ok(clear > 2 * settled, `${clear} stand clear and ${settled} lie over the web`);
});

it("names an opened cell's neighbours over marks that stepped back, and over none that stand", () => {
  assert.ok(web);
  let receded = 0;
  for (const frame of [WIDE, DESK]) {
    const places = laidOut(bodiesOf(web, false), springsOf(web), frame);
    const at = places.get(made.cursor);
    assert.ok(at);
    const scene: Scene = {
      web,
      places,
      frame,
      view: viewOf(frame, at),
      open: made.cursor,
      cursor: made.cursor,
      found: null,
      settled: true,
    };
    const shown = shownOf(scene);
    const { said: names } = saidOf(scene, {
      shown,
      lines: linesOf(scene, shown),
      room: null,
      kept: new Map(),
      wide,
    });
    assert.ok(names.length > 3, `only ${names.length} of its neighbours are named`);
    for (const { named, asked } of names) {
      const under = marksUnder(shown, named.box);
      const stand = under.filter((mark) => !mark.recedes);
      assert.deepEqual(stand, [], `${asked.words} lies over a mark of the opened cell's own`);
      assert.equal(named.lead, undefined, `${asked.words}, a quiet name, stands on a hair`);
      receded += under.length;
    }
  }
  assert.ok(receded > 0, "one of them lies over a mark that stepped back");
});

// With a cell open its neighbours are named quietly, and no quiet name stands on a hair: a
// hair is drawn there only to the keys' own name, once they walk to one of its own, and it
// was judged against nothing.
it("runs no hair through an opened cell's outline, the keys on each of its own in turn", () => {
  assert.ok(web);
  let led = 0;
  for (const [name, frame] of DESKS) {
    const places = laidOut(bodiesOf(web, false), springsOf(web), frame);
    const at = places.get(made.cursor);
    assert.ok(at);
    // Where an outline 420 px tall hangs over a foot of 60, and the ground it keeps.
    const room = roomOf(frame, hangOf(frame, 420, 60));
    for (const cursor of nearOf(web, made.cursor)) {
      const scene: Scene = {
        web,
        places,
        frame,
        view: viewOf(frame, at),
        open: made.cursor,
        cursor,
        found: null,
        settled: true,
      };
      const shown = shownOf(scene);
      const lines = linesOf(scene, shown);
      const { said: names } = saidOf(scene, { shown, lines, room, kept: new Map(), wide });
      for (const { named, asked, here } of names) {
        const through =
          named.lead !== undefined && crosses([...named.lead[0], ...named.lead[1]], room);
        assert.equal(through, false, `at ${name}, the hair to ${asked.words} runs through it`);
        assert.ok(here || named.lead === undefined, `${asked.words}, a quiet name, has a hair`);
        led += named.lead === undefined ? 0 : 1;
      }
    }
  }
  assert.ok(led > 0, "no name stood on a hair beside an outline, proving nothing");
});

it("says the cursor's long name whole at a desk, short and bare in the dense middle, and cut to fit a phone's ground", () => {
  const long = [...web.marks.values()].find(({ cell, degree }) => {
    const { length } = cell?.short ?? "";
    return degree > 0 && degree < 10 && length > 40 && length <= 64;
  });
  assert.ok(long, "a cell that talks with a few has a name of 41 to 64 characters");
  const desk = said(WIDE, WHOLE, long.id).names.find((each) => each.named.id === long.id);
  assert.equal(desk?.asked.words, long.cell?.short);
  assert.ok(desk?.sub.startsWith("talks with "), "with its line of facts under it");
  // The busiest that needs him, in the dense middle, has no clear place a hair reaches: its
  // name lies by its mark cut as a name at rest is, without its facts, so it hides little.
  const busy = said(WIDE).names.find((each) => each.here);
  assert.ok(busy, "the keys' own name is said in the dense middle");
  assert.deepEqual(
    [busy.asked.words.length <= 28, busy.sub, busy.named.lead],
    [true, "", undefined],
    `${busy.asked.words} lies over the web longer than a name at rest`,
  );
  const own = said(PHONE).names.find((each) => each.named.id === made.cursor);
  assert.ok(own, "a phone still names the cell the keys are on");
  assert.ok(own.asked.words.endsWith("..."), `${own.asked.words} is cut`);
  const ground = groundOf(PHONE);
  assert.ok(own.named.box.x0 >= ground.x0 - 4 && own.named.box.x1 <= ground.x1 + 4);
});

// A hair as long as a desk's is wider than a phone: its own name stood 190 px off its mark.
it("stands no name of a phone's on a hair, the keys on each cell in turn", () => {
  for (const cursor of web.marks.keys()) {
    const { names } = said(PHONE, WHOLE, cursor);
    assert.ok(names.at(-1)?.here, `the keys' own name is said on ${cursor}`);
    const led = names.filter((each) => each.named.lead !== undefined);
    assert.deepEqual(
      led.map((each) => each.asked.words),
      [],
      `the keys on ${cursor}`,
    );
  }
});

/** The most a key may take to be drawn, in ms, as the live check holds a day's keys to. */
const KEY_MS = 100;

// A node takes a cell's word that it needs him, so whoever fills a feed with such cells
// had every draw try thousands of places for each: 130 to 220 ms a draw on this fleet.
it("places the names of a fleet whose every cell needs him inside what a key may take", () => {
  assert.ok(web);
  const asking = new Map(
    [...web.marks].map(([id, mark]) => [
      id,
      mark.cell === null ? mark : { ...mark, cell: { ...mark.cell, standing: "asks" as const } },
    ]),
  );
  const all: Web = { ...web, marks: asking };
  // Laid out once, and its first naming left out, which makes what later ones find made.
  const { scene, shown, lines } = said(NARROW, WHOLE, made.cursor, all);
  const took: number[] = [];
  let names = 0;
  for (let draw = 0; draw < 8; draw += 1) {
    const began = performance.now();
    names = saidOf(scene, { shown, lines, room: null, kept: new Map(), wide }).said.length;
    took.push(performance.now() - began);
  }
  // Enough of them stand for the search to have been run in earnest.
  assert.ok(names > 12, `only ${names} of ${all.marks.size} are said`);
  // The quickest of eight, since a shared builder's slowest measures the builder.
  const quickest = Math.min(...took);
  assert.ok(quickest <= KEY_MS, `the quickest of eight namings took ${quickest} ms: ${took}`);
});

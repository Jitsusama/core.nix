// Marks first, words few and light, on a fleet's realm. Joel, of the map on
// his own fleet: "text overtaking the map, i can barely see the nodes". Nine
// names stood bold with "needs you" after each, some cut to one word, and a
// step or two closer forty lay on plates through the web's middle. These hold
// what a name at rest may be: no note, since its mark's ring says it; two
// words or nothing; and closer, one mark in four named two steps in, in open
// ground to twice in, and every cell in view only at the closest.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { askedOf, saidOf } from "../scene.ts";
import { seen, WHOLE } from "../view.ts";
import { widthOf } from "../web.ts";
import { about, CLOSEST, clearedAt, STEP, spanOf } from "../zoom.ts";
import { DESKS, made, marksUnder, NARROW, said, WIDE, web, wide } from "./fleet-said.ts";
import { crosses } from "./ground.ts";

/** How plain a line must be at the whole web for a name to keep off it (scene.ts's PLAIN). */
const PLAIN = 0.5;

type Stood = ReturnType<typeof said>;

/**
 * How many ties plain to see at the whole web's measure run under `box` among the marks
 * `shown`, those of the cell `but` left out.
 */
const plainUnder = (shown: Stood["shown"], box: Stood["names"][number]["named"]["box"], but = "") =>
  web.pairs.filter((pair) => {
    const [one, other] = [shown.get(pair.a), shown.get(pair.b)];
    const plain = widthOf(pair.share, false) * pair.fresh >= PLAIN;
    const ends = one !== undefined && other !== undefined && pair.a !== but && pair.b !== but;
    return plain && ends && crosses([one.x, one.y, other.x, other.y], box);
  }).length;

/**
 * Each quiet one of `names` at rest that lies over a tie plain to see at the whole web's
 * measure: one that needs him is said though no place is clear, laid by its mark.
 */
const overPlain = ({ names, shown }: Stood): string[] =>
  names
    .filter(({ named, here, asked }) => !here && asked.minor && plainUnder(shown, named.box) > 0)
    .map((each) => each.asked.words);

// A step closer his fleet's window named sixteen of the busiest and each that needs him,
// and twice in forty, on plates laid across the middle's lines: the words overtook the marks.
for (const [name, frame] of DESKS) {
  it(`names one mark in four two steps closer at ${name}, in open ground to twice in, and every cell in view only at the closest`, () => {
    const whole = said(frame, WHOLE, null);
    const ground = { view: WHOLE, frame, span: spanOf(whole.places.values()) };
    const keys = whole.places.get(made.cursor);
    assert.ok(keys);
    // Closer by key about the keys' mark, as plus goes: a step, twice in, three steps, six times.
    const at = (z: number) => {
      const view = about(ground, keys, z);
      const stood = said(frame, view, null);
      const cleared = clearedAt(frame, view);
      const sight = [...stood.shown.values()].filter(({ x, y }) => seen({ x, y }, frame, cleared));
      return { ...stood, sight, asked: askedOf(stood.scene, stood.shown) };
    };
    const [step, second] = [at(STEP), at(STEP ** 2)];
    assert.ok(step.sight.length > 40, `only ${step.sight.length} marks are in view a step closer`);
    assert.ok(second.sight.length > 20, `only ${second.sight.length} are in view two steps closer`);
    // One in four of those in view, or the whole web's eight with each that needs him.
    for (const each of [step, second]) {
      const needing = each.asked.filter((asked) => !asked.minor).length;
      assert.ok(
        each.asked.length <= Math.max(Math.ceil(each.sight.length / 4), needing + 8),
        `${each.asked.length} names are asked for among ${each.sight.length} marks in view`,
      );
    }
    const urgent = step.asked.filter((each) => !each.minor).length;
    assert.ok(
      step.asked.slice(0, urgent).every((each) => made.asks.includes(each.id)),
      "those that need him first",
    );
    const talks = step.asked.slice(urgent).map((each) => web.marks.get(each.id)?.degree ?? 0);
    assert.deepEqual(
      talks,
      [...talks].sort((one, other) => other - one),
      "then those that talk with most",
    );
    for (const z of [STEP, 2]) {
      assert.deepEqual(overPlain(at(z)), [], `${z} times in, names lie across the web's lines`);
    }
    const [third, fourth, closest] = [at(STEP ** 3), at(STEP ** 4), at(CLOSEST)];
    const cellsOf = (each: ReturnType<typeof at>) =>
      each.sight.filter((mark) => mark.mark.cell !== null);
    assert.equal(
      closest.asked.length,
      cellsOf(closest).length,
      "at the closest, every cell in view",
    );
    assert.ok(
      third.asked.length < cellsOf(third).length,
      `three steps in ${third.asked.length} of ${cellsOf(third).length} cells in view are asked for: every one`,
    );
    const share = (each: ReturnType<typeof at>): number => each.asked.length / each.sight.length;
    const shares = [step, second, third, fourth, closest].map(share);
    assert.deepEqual(
      shares,
      [...shares].sort((one, other) => one - other),
      `the share asked for, ${shares.map((each) => each.toFixed(2))}, grows with each step`,
    );
    assert.ok(third.names.length + closest.names.length > 4, "too few names stand to judge any");
    for (const { names, lines, shown } of [third, closest]) {
      assert.ok(names.length > 0, "no name stands");
      for (const { named, asked } of names) {
        const over = lines.heavy.filter((run) => crosses(run, named.box));
        assert.ok(!asked.minor || over.length === 0, `${asked.words} lies over a heavy line`);
        assert.equal(marksUnder(shown, named.box).length, 0, `${asked.words} lies over a mark`);
      }
    }
  });
}

// The name the keys are on is the one that must be said, and says where he is: closer it
// lies over a line a name at rest keeps off, as it did, so it stays longer than one at rest.
it("lets the keys' own name, twice in, stand longer than a name at rest over a line one at rest keeps off", () => {
  const [name, frame] = DESKS[1];
  const whole = said(frame, WHOLE, null);
  const ground = { view: WHOLE, frame, span: spanOf(whole.places.values()) };
  let over = 0;
  for (const cursor of [...web.marks.values()].filter((mark) => mark.cell !== null)) {
    const keys = whole.places.get(cursor.id);
    assert.ok(keys);
    const { names, shown } = said(frame, about(ground, keys, 2), cursor.id);
    const own = names.find((each) => each.here);
    assert.ok(own, `at ${name} the keys' own name is said on ${cursor.id}`);
    const long = own.asked.words.length > 28;
    over += long && plainUnder(shown, own.named.box, cursor.id) > 0 ? 1 : 0;
  }
  assert.ok(
    over > 5,
    `only ${over} names of the keys' own stood so, the keys on each cell in turn`,
  );
});

for (const [name, frame] of DESKS) {
  it(`says a name at rest at ${name} with no note, drawn as a name at rest is, and only the keys' own with its note`, () => {
    const { names } = said(frame, WHOLE, null);
    const urgent = names.filter((each) => !each.asked.minor);
    assert.ok(urgent.length > 3, `only ${urgent.length} that need him are said`);
    assert.deepEqual(
      names.map((each) => each.asked.note).filter(Boolean),
      [],
      "a name at rest says no note: its mark's ring does",
    );
    assert.deepEqual(
      urgent.map((each) => each.classes),
      urgent.map(() => "lbl"),
      "one that needs him is drawn as a name at rest is, in the full ink",
    );
    const own = said(frame).names.find((each) => each.here);
    assert.deepEqual([own?.asked.note, own?.classes], ["needs you", "lbl here"]);
  });
}

// Four names of his fleet read "Mycelium Module Cell..." once cut at their ends, and told him
// nothing of which was which.
it("cuts two names that read alike once cut to what sets each apart, and one alone at its end", () => {
  const silent = [...web.marks.values()].filter((mark) => mark.cell && mark.degree === 0);
  const [one, other] = [silent[0], silent.at(-1)];
  assert.ok(one?.cell && other?.cell && one.id !== other.id);
  const named = (asking: readonly [string, string][]) => {
    const marks = new Map(web.marks);
    for (const [id, short] of asking) {
      const mark = web.marks.get(id);
      assert.ok(mark?.cell);
      marks.set(id, { ...mark, cell: { ...mark.cell, short, standing: "asks" } });
    }
    const { names } = said(WIDE, WHOLE, null, { ...web, marks });
    return new Map(names.map((each) => [each.named.id, each.asked.words]));
  };
  const maps = "Mycelium Module Cell Maps: The Names Stay As He Goes Closer";
  const keys = "Mycelium Module Cell Keys Walk The Marks";
  const both = named([
    [one.id, maps],
    [other.id, keys],
  ]);
  // Each as the longest cut of it that found a place: what differs, never what they share.
  assert.ok(
    ["...Maps: The Names Stay...", "...Maps: The Names..."].includes(both.get(one.id) ?? ""),
    `the opening they share goes, behind three stops, and what differs stands: ${[...both.values()]}`,
  );
  assert.ok(
    ["...Keys Walk The Marks", "...Keys Walk..."].includes(both.get(other.id) ?? ""),
    `of each of them: ${[...both.values()]}`,
  );
  assert.ok(
    ["Mycelium Module Cell...", "Mycelium Module..."].includes(
      named([[one.id, maps]]).get(one.id) ?? "",
    ),
    "one that no other is cut alike to is cut at its end",
  );
  const twins = named([
    [one.id, maps],
    [other.id, maps],
  ]);
  assert.ok(twins.get(one.id), "two of one name are both said");
  assert.equal(twins.get(one.id), twins.get(other.id), "and told apart by nothing");
  const said28 = [...both.values()].filter((words) => words.length > 28);
  assert.deepEqual(said28, [], "each still in a name at rest's room");
});

/** One word and an ellipsis, which says less of a cell than its ring does. */
const ONE_WORD = /^\S+\.\.\.$/u;

// "Portal...", "Prepare...": a name cut to twenty characters whose second word is long.
it("says a name at rest as a shorter cut sooner than leave it out, and in two words or not at all", () => {
  // Every cut past twenty characters is too wide for any place, so each stands as its
  // shorter cut or not at all.
  const short = (asked: { words: string; note: string }, classes: string): number =>
    asked.words.length > 20 ? 5000 : wide(asked, classes);
  const cut = (of: typeof web) => {
    const { scene, shown, lines } = said(NARROW, WHOLE, null, of);
    const { said: names } = saidOf(scene, {
      shown,
      lines,
      room: null,
      kept: new Map(),
      wide: short,
    });
    return names.filter((each) => !each.asked.minor);
  };
  const stood = cut(web);
  assert.ok(stood.length > 1, `only ${stood.length} stand as their shorter cuts, proving nothing`);
  for (const { named, asked } of stood) {
    assert.ok((named.cut ?? 0) > 0 && asked.words.length <= 20, `${asked.words} is no shorter cut`);
  }
  // One of those that stands clear of the web's lines, named anew so that its shorter cut
  // is a single word, where it had a place.
  const { lines } = said(NARROW, WHOLE, null);
  const first = stood.find(({ named }) => !lines.heavy.some((run) => crosses(run, named.box)));
  const mark = web.marks.get(first?.named.id ?? "");
  assert.ok(first && mark?.cell);
  const long = "Harbour: A Lighthouse's Keeper Counts The Boats In";
  const renamed = new Map(web.marks).set(mark.id, { ...mark, cell: { ...mark.cell, short: long } });
  const again = cut({ ...web, marks: renamed });
  assert.deepEqual(
    again.map((each) => each.asked.words).filter((words) => ONE_WORD.test(words)),
    [],
    "a name is said as one word and an ellipsis",
  );
  assert.deepEqual(
    again.map((each) => each.named.id),
    stood.map((each) => each.named.id).filter((id) => id !== mark.id),
    `the rest stand as they did, and ${mark.id} is left to its ring`,
  );
  // Named anew so that its first word is longer than any cut holds: there is no word's end
  // to cut it at, so it is said cut inside that word, where it was never said at all.
  const unbroken = "Supercalifragilisticexpialidocious Harbour Lights";
  const worded = new Map(web.marks).set(mark.id, {
    ...mark,
    cell: { ...mark.cell, short: unbroken },
  });
  const inside = cut({ ...web, marks: worded });
  assert.deepEqual(
    inside.filter((each) => each.named.id === mark.id).map((each) => each.asked.words),
    ["Supercalifragilis..."],
    "a name with no word's end to be cut at is said, cut inside its first word",
  );
});

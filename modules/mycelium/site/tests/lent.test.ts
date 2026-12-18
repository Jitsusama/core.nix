// The places lent to a web of another moment (placing.ts, lent.ts): a mark
// the web now holds stands where it stood, one it doesn't, a cell that
// ended since, is lent a place beside them, and the web's own places stand
// as they were once the lending ends, so playing the day back moves
// nothing. On a day as busy as a real one no mark of an earlier moment lies
// over another, and ground by a busy cell is lent again to a cell that
// stood at another time.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Place } from "../layout.ts";
import type { Tie } from "../model.ts";
import { type Day, endedOf, pastOf, wholeDayOf } from "../past.ts";
import { Placing } from "../placing.ts";
import { SPAN_MS, spansOf } from "../talked.ts";
import { bodiesOf, type Web, webOf } from "../web.ts";
import { DESK } from "./ground.ts";
import { AT, reading } from "./reading.ts";
import { realm } from "./realm.ts";

/** A session's record, named `name`. */
const session = (name: string) => ({
  key: `cell:${name}`,
  kind: "cell",
  type: "session",
  name,
  title: name,
  machine: "kestrel",
  standing: "quiet",
});

/** A tie between `one` and `other`, heard as the reading was taken. */
const tie = (one: string, other: string): Tie => ({
  ends: [one, other],
  at: AT,
  hour: [1, 1],
  today: [1, 1],
  strength: 2,
});

/** The web of the sessions `names`, each tied to the first. */
function webOfNames(names: readonly string[]): Web {
  const [first = "", ...rest] = names;
  const web = webOf(
    reading({ cells: names.map(session), ties: rest.map((name) => tie(first, name)) }),
  );
  assert.ok(web);
  return web;
}

/** A placing that has laid `web` out whole at a desk. */
async function laid(web: Web): Promise<Placing> {
  const { promise, resolve } = Promise.withResolvers<void>();
  const placing = new Placing(resolve);
  placing.take(web, DESK);
  await promise;
  return placing;
}

/** Each place of `places`, by its mark, as plain pairs to compare. */
const placesOf = (places: ReadonlyMap<string, Place> | undefined): [string, Place][] =>
  [...(places ?? [])].sort(([one], [other]) => one.localeCompare(other));

const NOW = ["TERN01", "SKUA02", "GULL03"];

it("lends a place to a mark the web now holds none for, and moves no mark that has one", async () => {
  const placing = await laid(webOfNames(NOW));
  const kept = placesOf(placing.places);
  assert.deepEqual(
    kept.map(([id]) => id),
    ["GULL03", "SKUA02", "TERN01"],
  );
  placing.lend(webOfNames([...NOW, "ENDED4"]));
  const lent = new Map(placing.places);
  assert.ok(lent.get("ENDED4"), "the cell that ended since has a place");
  for (const [id, place] of kept) {
    assert.deepEqual(lent.get(id), place, `${id} stands where it stood`);
  }
});

it("stands the web's own places as they were once nothing is lent", async () => {
  const placing = await laid(webOfNames(NOW));
  const kept = placesOf(placing.places);
  placing.lend(webOfNames([...NOW, "ENDED4", "ENDED5"]));
  assert.equal(placing.places?.size, 5);
  placing.lend(undefined);
  assert.deepEqual(placesOf(placing.places), kept);
});

it("settles the many of a day between frames, and tells once each has its place", async () => {
  const many = Array.from({ length: 200 }, (_, nth) => `ENDED${nth}`);
  let told = (): void => undefined;
  const telling = (): Promise<void> =>
    new Promise((resolve) => {
      told = resolve;
    });
  const placing = new Placing(() => told());
  const first = telling();
  placing.take(webOfNames(NOW), DESK);
  await first;
  const lent = telling();
  placing.lend(webOfNames([...NOW, ...many]));
  assert.equal(placing.places?.size, 3, "the web's own places stand until the last is settled");
  await lent;
  assert.equal(placing.places?.size, 203);
  const ended = placing.places?.get("ENDED7");
  placing.lend(undefined);
  placing.lend(webOfNames([...NOW, ...many]));
  assert.deepEqual(placing.places?.get("ENDED7"), ended, "a place lent before is lent again");
  let tells = 0;
  told = (): void => {
    tells += 1;
  };
  placing.take(webOfNames(NOW), DESK);
  await new Promise((resolve) => {
    setTimeout(resolve, 30);
  });
  assert.equal(tells, 1, "and a reading of now settles none of them again");
});

it("keeps a lent place through a reading of now, and settles a cell that comes beside it", async () => {
  const placing = await laid(webOfNames(NOW));
  placing.lend(webOfNames([...NOW, "ENDED4"]));
  const ended = placing.places?.get("ENDED4");
  placing.take(webOfNames(NOW), DESK);
  assert.deepEqual(placing.places?.get("ENDED4"), ended, "a reading of now moves nothing lent");
  placing.take(webOfNames([...NOW, "COMES6"]), DESK);
  assert.equal(placing.places?.has("ENDED4"), true);
  placing.lend(undefined);
  assert.deepEqual(
    placesOf(placing.places).map(([id]) => id),
    ["COMES6", "GULL03", "SKUA02", "TERN01"],
    "the web's own places took the cell that came, and none that was lent",
  );
});

it("lends none the ground of a husk the web holds now, whenever it last talked", async () => {
  // HUSK07 made a cell and has ended: the web now holds its husk, which every moment draws.
  const made = { made: [{ by: "HUSK07", cell: "TERN01" }] };
  const now = webOf(reading({ cells: NOW.map(session), ...made }));
  const whole = webOf(
    reading({ cells: [...NOW, "ENDED4"].map(session), ties: [tie("HUSK07", "ENDED4")], ...made }),
  );
  assert.ok(now && whole);
  const placing = await laid(now);
  const stood = new Map([
    ["HUSK07", { from: 0, to: 10 }],
    ["ENDED4", { from: 20, to: 30 }],
  ]);
  placing.lend(whole, stood);
  const [husk, ended] = [placing.places?.get("HUSK07"), placing.places?.get("ENDED4")];
  assert.ok(husk && ended);
  const apart = Math.hypot(ended.x - husk.x, ended.y - husk.y);
  assert.ok(apart > 6, `the cell that talked with the husk alone stands ${apart} px from it`);
});

// A busy day, as large as a real one: twice the made-up realm lives, near five hundred
// cells, and four hundred more have ended since, each of which stood four hours of
// sixteen and talked with three of the realm's five busiest cells, so a hundred stood at
// once.
const BUSY = realm(2).now;
const BUSY_AT = Date.parse(BUSY.at);
const ENDED = 400;
const [STOOD_SPANS, DAY_SPANS] = [24, 96];

/** When the span `nth` of the day's sixteen hours began. */
const spanAt = (nth: number): number =>
  Math.floor(BUSY_AT / SPAN_MS) * SPAN_MS - (DAY_SPANS - nth) * SPAN_MS;

/** The busiest cells of the realm now: the five most of its talk passes through. */
function busiest(): string[] {
  const web = webOf(BUSY);
  assert.ok(web);
  return [...web.marks.values()]
    .sort((one, other) => other.degree - one.degree)
    .slice(0, 5)
    .map((mark) => mark.id);
}

/**
 * The day's talk as the node tells it: each of `count` cells ended since said something
 * to one of `hubs` in its first span and in its last, `stood` spans later, `begins(nth)`
 * saying which span the cell `nth` first talked in.
 */
function talkOf(
  count: number,
  hubs: readonly string[],
  begins: (nth: number) => number,
  stood = STOOD_SPANS,
): Day {
  const pairs = new Map<number, unknown[]>();
  for (let nth = 0; nth < count; nth += 1) {
    const name = `E${String(nth).padStart(5, "0")}`;
    // Each talked with three of them where there are as many, so its middle is the web's.
    const said = [0, 1, 2]
      .map((more) => hubs[(nth + more) % hubs.length])
      .filter((hub, at, all) => all.indexOf(hub) === at)
      .map((hub) => [name, hub, 1, 1, 2]);
    for (const span of [begins(nth), begins(nth) + stood - 1]) {
      pairs.set(span, [...(pairs.get(span) ?? []), ...said]);
    }
  }
  const spans = spansOf(
    [...pairs].map(([span, said]) => ({
      at: new Date(spanAt(span)).toISOString(),
      pairs: said,
      waits: [],
    })),
  );
  return { spans, landed: () => null };
}

/** A placing that holds the busy day's web now, with every cell of `day` lent a place. */
async function lentOf(day: Day): Promise<Placing> {
  const now = webOf(BUSY);
  const whole = webOf(wholeDayOf(BUSY, day));
  assert.ok(now && whole);
  const placing = await laid(now);
  placing.lend(whole, endedOf(BUSY, day.spans));
  while (placing.places?.size !== whole.marks.size) {
    await new Promise((resolve) => {
      setTimeout(resolve, 5);
    });
  }
  return placing;
}

/** How far apart the nearest two marks of `web` stand, edge to edge; below nought, they overlap. */
function gapOf(web: Web, places: ReadonlyMap<string, Place>): number {
  const marks = bodiesOf(web, false).map((body) => ({ ...body, at: places.get(body.id) }));
  let least = Number.POSITIVE_INFINITY;
  for (const [nth, one] of marks.entries()) {
    for (const other of marks.slice(nth + 1)) {
      assert.ok(one.at && other.at, "a mark drawn has no place");
      least = Math.min(
        least,
        Math.hypot(other.at.x - one.at.x, other.at.y - one.at.y) - one.r - other.r,
      );
    }
  }
  return least;
}

it("lays no mark of an earlier moment over another, on a day that ended four hundred", async () => {
  const day = talkOf(ENDED, busiest(), (nth) => (nth * 37) % (DAY_SPANS - STOOD_SPANS));
  const placing = await lentOf(day);
  const places = placing.places;
  assert.ok(places);
  for (const hours of [2, 5, 8, 11, 14]) {
    const web = webOf(pastOf(BUSY, day, BUSY_AT - hours * 3_600_000));
    assert.ok(web);
    const ended = [...web.marks.keys()].filter((id) => id.startsWith("E0")).length;
    assert.ok(ended >= 60, `${ended} cells ended since stood ${hours} hours back: no busy day`);
    const gap = gapOf(web, places);
    assert.ok(gap > 0, `${hours} hours back two marks overlap by ${-gap} px`);
  }
});

it("lends the ground by a busy cell again to one that stood at another time", async () => {
  const [hub = ""] = busiest();
  const [each, slots] = [30, 8];
  /** How far from the busy cell the cells of `slot` stand, the middle one of them. */
  const farOf = (placing: Placing, slot: number): number => {
    const by = placing.places?.get(hub);
    assert.ok(by);
    const far = Array.from({ length: each }, (_, nth) => {
      const at = placing.places?.get(`E${String(slot * each + nth).padStart(5, "0")}`);
      assert.ok(at);
      return Math.hypot(at.x - by.x, at.y - by.y);
    }).sort((one, other) => one - other);
    return far[each / 2] ?? 0;
  };
  // Eight thirties, each standing an hour of its own: none of one ever met one of another.
  const apart = await lentOf(talkOf(each * slots, [hub], (nth) => Math.floor(nth / each) * 6, 6));
  // And the same cells all standing the same hour.
  const together = await lentOf(talkOf(each * slots, [hub], () => 0, 6));
  const [first, last] = [farOf(apart, 0), farOf(apart, slots - 1)];
  assert.ok(last < first * 1.5, `the last hour's stand ${last} px off, the first's ${first}`);
  const crowded = farOf(together, slots - 1);
  assert.ok(last < crowded / 2, `as far off as were they all there at once: ${last} of ${crowded}`);
});

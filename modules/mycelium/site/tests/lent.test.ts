// The places lent to a web of another moment (placing.ts): a mark the web
// now holds stands where it stood, one it doesn't, a cell that ended
// since, is settled a place beside them, and the web's own places stand as
// they were once the lending ends, so playing the day back moves nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Place } from "../layout.ts";
import type { Tie } from "../model.ts";
import { Placing } from "../placing.ts";
import { type Web, webOf } from "../web.ts";
import { DESK } from "./ground.ts";
import { AT, reading } from "./reading.ts";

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

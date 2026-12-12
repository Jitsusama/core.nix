// The hold, large: every class a crate in the hull to one scale, the
// largest along the keel; the cargo standing where the disk's use is and
// never over the water once more has gone than the count knows; a crate
// named only where its name fits whole in the room the hull has, never as
// markup; and Joel's line with its words only where they stand in open
// water under the rail, so no word stands over the hull's rail however
// full the disk or high the line.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { holdOf, KEEL, named, stowed } from "../hold.ts";
import { GIB, read, since, theDay, told } from "./day.ts";

/** The room a desk's window gives the hull, and a phone's. */
const DESK = { wide: 575, rem: 16 };
const PHONE = { wide: 254, rem: 15 };

/** Your line at 70% of the hull, with its words over it. */
const LINE_AT_70 = /<span class="load-line" style="--y: 70\.00%"><em>your line, 70%<\/em><\/span>/u;

/** The day's disk with `share` of it in use and its line at `line` of it. */
function fullAt(share: number, line: number) {
  const whole = theDay()["size_bytes"] as number;
  const budgets = (theDay()["budgets"] as { on: string }[]).map((held) =>
    held.on === "healthy" ? { ...held, budget_bytes: whole * line } : held,
  );
  return read(told({ ...since(whole * share - (theDay()["used_bytes"] as number)), budgets }));
}

it("every crate's area is its share of the disk, and the cargo stands as high as the disk is full", () => {
  const account = read();
  const crates = stowed(account);
  assert.equal(crates.length, 21, "each row that holds anything is a crate");
  for (const crate of crates) {
    const holds = account.cargo.find((row) => row.key === crate.key)?.holds ?? 0;
    const area = (crate.wide * crate.tall) / 10_000;
    assert.ok(
      Math.abs(area - holds / account.size) < 1e-9,
      `${crate.name} is drawn at ${area} of the hull and holds ${holds / account.size} of the disk`,
    );
  }
  const top = Math.max(...crates.map((crate) => crate.y + crate.tall));
  assert.ok(Math.abs(top - 69.2) < 0.01, "the cargo's top is where the disk's use is, 69.2%");
});

it("the largest stand along the keel, the largest first, and the rest in the tier over them", () => {
  const crates = stowed(read());
  const keel = crates.filter((crate) => crate.y === 0);
  assert.deepEqual(
    keel.map((crate) => crate.name),
    ["the yard's git store", "swap files", "rest of home", "Nix store", "the filesystem's own"],
  );
  assert.equal(keel.length, KEEL);
  assert.equal(keel.reduce((wide, crate) => wide + crate.wide, 0).toFixed(6), "100.000000");
  const over = crates.filter((crate) => crate.y > 0);
  assert.ok(
    over.every((crate) => crate.y === keel[0]?.tall),
    "the rest stand on the keel's tier, in one tier of their own",
  );
  assert.equal(over[0]?.name, "cargo's builds", "the largest of the rest first");
});

it("what a crate holds past its own line is its share of the crate, and none where it is within", () => {
  const past = new Map(stowed(read()).map((crate) => [crate.name, crate.past]));
  // rest of home holds 91.2 GiB and may hold 12.
  assert.equal(past.get("rest of home")?.toFixed(1), "86.8");
  assert.equal(past.get("swap files"), 0);
  assert.equal(past.get("the yard's trees"), 0, "a folder past its line is no gold on its class");
});

it("once more has gone since the count, every class's crate is drawn that much smaller", () => {
  const cleared = read(told(since(-40 * GIB)));
  const crates = stowed(cleared);
  const top = Math.max(...crates.map((crate) => crate.y + crate.tall));
  assert.ok(
    Math.abs(top - (cleared.used / cleared.size) * 100) < 0.01,
    "the cargo stands at the water, never over it",
  );
  const own = crates.find((crate) => crate.key === "own");
  const whole = stowed(read()).find((crate) => crate.key === "own");
  assert.equal(
    ((own?.wide ?? 0) * (own?.tall ?? 0)).toFixed(6),
    ((whole?.wide ?? 0) * (whole?.tall ?? 0)).toFixed(6),
    "the filesystem's own, which is as read now, is drawn as it is",
  );
});

it("a crate is named only where its name fits whole in the room the hull has", () => {
  const crates = stowed(read());
  const namedIn = (room: typeof DESK): readonly string[] =>
    crates.filter((crate) => named(crate, room)).map((crate) => crate.name);
  assert.deepEqual(
    namedIn(DESK),
    ["the yard's git store", "swap files", "rest of home", "Nix store", "cargo's builds", "caches"],
    "at a desk's width six fit",
  );
  assert.deepEqual(namedIn(PHONE), ["swap files"], "and on a phone the one with room");
  const drawn = holdOf(read(), DESK);
  assert.equal([...drawn.matchAll(/<b /gu)].length, 6, "only those are written into the hull");
  assert.ok(drawn.includes('<b translate="no">swap files</b>'));
  assert.ok(!drawn.includes(">checkouts<"), "a name that doesn't fit is left to its row");
  assert.ok(drawn.includes('<div class="hull" aria-hidden="true">'), "the rows say it in words");
});

it("a crate too thin for a line of words is never named, however short its name", () => {
  const crates = stowed(read());
  const thin = { ...crates[0], name: "a", wide: 100, tall: 5 } as (typeof crates)[number];
  assert.equal(named(thin, DESK), false, "5% of the hull is under a line's height");
  assert.equal(named({ ...thin, tall: 20 }, DESK), true);
});

it("a class's name is drawn as words, never as markup nor closing the attribute its key is in", () => {
  const hostile = 'x"><b>&';
  const classes = (theDay()["classes"] as { name: string }[]).map((each) =>
    each.name === "swap files" ? { ...each, name: hostile } : each,
  );
  const drawn = holdOf(read(told({ classes })), { wide: 2000, rem: 16 });
  assert.ok(drawn.includes('data-key="class:x&quot;&gt;&lt;b&gt;&amp;"'));
  assert.ok(drawn.includes('<b translate="no">x&quot;&gt;&lt;b&gt;&amp;</b>'));
});

it("your line is dashed across the hull where it was set, with its words over it in open water", () => {
  const drawn = holdOf(read(), DESK);
  assert.match(drawn, LINE_AT_70);
  const unheld = holdOf(read(told({ budgets: [] })), DESK);
  assert.ok(!unheld.includes("load-line"), "a disk held to no line has none drawn");
});

it("no word stands over the hull's rail, however full the disk or high the line", () => {
  // The words take 18 px over the line: under the rail of a hull 152 px tall, the line may
  // stand no higher than 88% of it.
  assert.ok(holdOf(fullAt(0.5, 0.88), DESK).includes("<em>your line, 88%</em>"));
  for (const [share, line] of [
    [0.5, 0.89],
    [0.95, 0.97],
    [0.995, 0.97],
    [0.5, 1],
  ] as const) {
    const drawn = holdOf(fullAt(share, line), DESK);
    assert.ok(drawn.includes('class="load-line"'), "the line itself is always drawn");
    assert.ok(!drawn.includes("<em>"), `with the line at ${line}, its words would cross the rail`);
  }
});

it("a line the disk is past is drawn with no words, which would stand on the cargo", () => {
  const drawn = holdOf(fullAt(0.8, 0.7), DESK);
  assert.ok(drawn.includes('<span class="load-line" style="--y: 70.00%"></span>'));
});

it("a disk that says no room stows nothing, and draws nothing at no number", () => {
  const account = { ...read(), size: 0 };
  assert.deepEqual(stowed(account), []);
  assert.ok(!holdOf(account, DESK).includes("NaN"));
});

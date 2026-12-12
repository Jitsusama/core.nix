// The machines at hand folded into one row that opens: those past the eight drawn whole, and
// every one its node's entry can't tell from the cloud's, however few, which the row says. A
// fleet of more than eight is eight rows and that one, never a row a machine, on a ground of
// the cells its machines in reach hold of those they could; opened, the
// fold names each machine in reach, each out of reach that asks and one the reader holds
// there, and counts the rest, saying of cells that weren't read only that they weren't; and
// a machine in it opens to what any machine holds.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { ACROSS, listedOf, MORE, staysOf } from "../outline.ts";
import { all, CLOUD, fleetTold, machineTold, own, pattern, read, systemTold } from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();
const HEARD = new Date(2026, 11, 9, 12).toISOString();
/** The drawing's fleet with every machine one of Joel's own: 107 at hand. */
const OWN = systemTold(fleetTold(HEARD).map(own));
const GONE = { reached: false, health: "bad", side: ["out of reach"] };

/** The ids of the rows `markup` draws, in order. */
function rows(markup: string): string[] {
  return all(markup, String.raw`role="treeitem" data-id="([^"]*)"`);
}

it("draws more than eight at hand as eight rows and one fold", () => {
  const drawn = outline(OWN, [], NOW);
  assert.equal(rows(drawn).length, 8 + 1 + 1, "107 machines at hand drew a row each");
  assert.deepEqual(rows(drawn).slice(8), [MORE, ACROSS]);
  assert.match(
    read(drawn),
    pattern(
      String.raw`More at hand 99 machines · 6 out of reach still hold cells 19 of the 800 cells ` +
        String.raw`those in reach hold at most 30 cells Across them`,
    ),
  );
  const fold = drawn.slice(drawn.indexOf('data-id="more"'), drawn.indexOf('data-id="across"'));
  assert.equal(all(fold, String.raw`(<rect class)`).length, 99, "a square a machine folded");
  // The 40 in reach hold 19 cells of the 20 each declares; the 11 stranded are no part of it.
  assert.match(
    fold,
    pattern(
      String.raw`<title>19 of the 800 cells those in reach hold at most</title>.*` +
        String.raw`<path class="held" d="M1 [\d.]+h1\.85"/>`,
    ),
    "the fold's ground counted cells stranded out of reach against the most of those in reach",
  );
  assert.equal(all(drawn, String.raw`(role="group")`).length, 0, "a shut row drew what it holds");
  assert.ok(drawn.length < 30_000, `107 machines at rest drew ${drawn.length} letters of markup`);
});

it("folds none where eight or fewer are at hand, and the ninth where there are more", () => {
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const eight = outline(systemTold([machineTold("kestrel"), ...terns.slice(1)]), [], NOW);
  assert.equal(rows(eight).length, 8 + 1);
  assert.doesNotMatch(eight, pattern(String.raw`More at hand`));
  const nine = outline(systemTold([machineTold("kestrel"), ...terns]), [], NOW);
  assert.deepEqual(rows(nine).slice(7), ["machine:tern6", MORE, ACROSS]);
  assert.match(read(nine), pattern(String.raw`More at hand 1 machine Across them`));
  assert.doesNotMatch(read(nine), pattern(String.raw`told from the cloud&#39;s`));
});

it("says of those its node's entry can't tell from the cloud's that they aren't, however few", () => {
  const unsaid = { figures: { lent: null } };
  const two = systemTold([
    machineTold("kestrel"),
    machineTold("osprey", unsaid),
    machineTold("wren", { ...GONE, ...unsaid }),
  ]);
  const drawn = outline(two, [], NOW);
  assert.deepEqual(rows(drawn), ["machine:kestrel", MORE, ACROSS]);
  assert.match(
    read(drawn),
    pattern(String.raw`More at hand 2 machines, not yet told from the cloud&#39;s Across them`),
    "two machines not told from the cloud's stood as his own, with nothing said",
  );
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const some = systemTold([
    machineTold("kestrel"),
    ...terns,
    machineTold("wren", { ...GONE, ...unsaid }),
  ]);
  assert.match(
    read(outline(some, [], NOW)),
    pattern(String.raw`More at hand 2 machines, one not yet told from the cloud&#39;s Across`),
    "one not told among those folded past the eight went unsaid",
  );
});

it("opens the fold to each machine in reach and each out of reach that asks, the rest counted", () => {
  const drawn = outline(OWN, [MORE], NOW);
  assert.equal(rows(drawn).length, 10 + 8 + 32 + 6, "the fold didn't name those in reach and six");
  assert.equal(all(drawn, String.raw`(class="kid heads")`).length, 1);
  assert.match(read(drawn), pattern(String.raw`900000 last heard 9 Dec, 12:00 5 cells`));
  assert.match(read(drawn), pattern(String.raw`and 53 more out of reach, holding nothing`));
  assert.match(read(drawn), pattern(String.raw`named nest-cloud-k4t9wq-1796 and the digits shown`));
  assert.deepEqual(all(drawn, String.raw`data-way="(\w)"`), ["m"], "the rest are on the map");
});

it("says of those the fold only counts whose cells weren't read that they weren't", () => {
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const unread = ["gull", "heron"].map((name) => machineTold(name, { ...GONE, cells: null }));
  const system = systemTold([machineTold("kestrel"), ...terns, ...unread]);
  const drawn = read(outline(system, [MORE], NOW));
  assert.match(
    drawn,
    pattern(String.raw`and 2 more out of reach, their cells not read`),
    "machines whose cells weren't read were said to hold nothing",
  );
  assert.doesNotMatch(drawn, pattern(String.raw`holding nothing`));
  const mixed = systemTold([
    machineTold("kestrel"),
    ...terns,
    ...unread,
    machineTold("wren", GONE),
  ]);
  assert.match(
    read(outline(mixed, [MORE], NOW)),
    pattern(String.raw`and 3 more out of reach, 2 with cells not read`),
  );
});

it("names in the fold a machine the reader holds there, though it is out of reach", () => {
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const hand = (last: Parameters<typeof machineTold>[1]) =>
    systemTold([machineTold("kestrel"), ...terns.slice(0, 7), machineTold("tern7", last)]);
  const stays = staysOf(listedOf(hand({})), [MORE, "machine:tern7"]);
  const quiet = hand(GONE);
  assert.match(
    read(outline(quiet, [MORE], NOW)),
    pattern(String.raw`and 1 more out of reach, holding nothing`),
    "with nobody on it, one out of reach that asks nothing is only counted",
  );
  const kept = outline(quiet, [MORE, "machine:tern7"], NOW, { stays });
  assert.deepEqual(rows(kept).slice(8, 10), [MORE, "machine:tern7"]);
  assert.match(read(kept), pattern(String.raw`tern7 not heard here yet`));
  assert.doesNotMatch(
    read(kept),
    pattern(String.raw`more out of reach`),
    "a machine the reader holds in the fold was counted there, its row taken from under them",
  );
});

it("opens a machine in the fold to what any machine holds, its whole name among it", () => {
  const key = `machine:${CLOUD}700031`;
  const drawn = outline(OWN, [MORE, key], NOW);
  const inside = drawn.slice(drawn.indexOf('class="deep"'));
  assert.deepEqual(all(inside, String.raw`class="what">(\w+)<`).slice(0, 5), [
    "Processor",
    "Memory",
    "Disk",
    "Cells",
    "Network",
  ]);
  assert.match(read(inside), pattern(String.raw`whole name nest-cloud-k4t9wq-1796700031`));
  assert.deepEqual(all(inside, String.raw`data-way="(\w)"`), ["l", "m"]);
  assert.match(drawn, pattern(String.raw`class="node group open" role="treeitem" data-id="more"`));
});

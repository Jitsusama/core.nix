// The machines at hand past the eight drawn whole, folded into one row that opens: a fleet
// whose daemon doesn't tell the cloud's machines apart yet is eight rows and that one, never a
// row a machine; opened, the fold names each machine in reach and each out of reach that
// asks, and counts the rest; and a machine in it opens to what a machine at hand holds.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { ACROSS, MORE } from "../outline.ts";
import {
  all,
  CLOUD,
  fleetTold,
  lentUntold,
  machineTold,
  pattern,
  read,
  systemTold,
} from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();
const HEARD = new Date(2026, 11, 9, 12).toISOString();
/** The drawing's fleet as a daemon that hasn't restarted tells it: no word for the cloud's. */
const UNTOLD = systemTold(fleetTold(HEARD).map(lentUntold));

/** The ids of the rows `markup` draws, in order. */
function rows(markup: string): string[] {
  return all(markup, String.raw`role="treeitem" data-id="([^"]*)"`);
}

it("draws a fleet the daemon doesn't tell apart as eight rows and one fold", () => {
  const drawn = outline(UNTOLD, [], NOW);
  assert.equal(rows(drawn).length, 8 + 1 + 1, "107 machines not told apart drew a row each");
  assert.deepEqual(rows(drawn).slice(8), [MORE, ACROSS]);
  assert.match(
    read(drawn),
    pattern(
      String.raw`More at hand 99 machines, not yet told from the cloud&#39;s · 6 out of reach still hold cells 28 cells`,
    ),
  );
  const fold = drawn.slice(drawn.indexOf('data-id="more"'), drawn.indexOf('data-id="across"'));
  assert.equal(all(fold, String.raw`(<rect class)`).length, 99, "a square a machine folded");
  assert.equal(all(drawn, String.raw`(role="group")`).length, 0, "a shut row drew what it holds");
  assert.ok(drawn.length < 30_000, `107 machines at rest drew ${drawn.length} letters of markup`);
});

it("folds none where eight or fewer are at hand, and the ninth where there are more", () => {
  const terns = Array.from({ length: 8 }, (_, at) =>
    machineTold(`tern${at}`, { figures: { lent: false } }),
  );
  const eight = outline(systemTold([machineTold("kestrel"), ...terns.slice(1)]), [], NOW);
  assert.equal(rows(eight).length, 8 + 1);
  assert.doesNotMatch(eight, pattern(String.raw`More at hand`));
  const nine = outline(systemTold([machineTold("kestrel"), ...terns]), [], NOW);
  assert.deepEqual(rows(nine).slice(7), ["machine:tern6", MORE, ACROSS]);
  assert.match(read(nine), pattern(String.raw`More at hand 1 machine Across them`));
  assert.doesNotMatch(read(nine), pattern(String.raw`told from the cloud's`));
});

it("opens the fold to each machine in reach and each out of reach that asks, the rest counted", () => {
  const drawn = outline(UNTOLD, [MORE], NOW);
  assert.equal(rows(drawn).length, 10 + 8 + 32 + 6, "the fold didn't name those in reach and six");
  assert.equal(all(drawn, String.raw`(class="kid heads")`).length, 1);
  assert.match(read(drawn), pattern(String.raw`900000 last heard 9 Dec, 12:00 5 cells`));
  assert.match(read(drawn), pattern(String.raw`and 53 more out of reach, holding nothing`));
  assert.match(read(drawn), pattern(String.raw`named nest-cloud-k4t9wq-1796 and the digits shown`));
  assert.deepEqual(all(drawn, String.raw`data-way="(\w)"`), ["m"], "the rest are on the map");
});

it("opens a machine in the fold to what a machine at hand holds, its whole name among it", () => {
  const key = `machine:${CLOUD}700031`;
  const drawn = outline(UNTOLD, [MORE, key], NOW);
  const inside = drawn.slice(drawn.indexOf('class="deep"'));
  assert.deepEqual(all(inside, String.raw`class="what">(\w+)<`).slice(0, 6), [
    "Processor",
    "Memory",
    "Disk",
    "Cells",
    "Network",
    "Code",
  ]);
  assert.match(read(inside), pattern(String.raw`whole name nest-cloud-k4t9wq-1796700031`));
  assert.deepEqual(all(inside, String.raw`data-way="(\w)"`), ["l", "m"]);
  assert.match(drawn, pattern(String.raw`class="node group open" role="treeitem" data-id="more"`));
});

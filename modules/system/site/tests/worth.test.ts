// What is worth a look is said where it is counted: the tab never counts a look the page
// doesn't say. A machine out of reach or stopped still carries the daemon's other looks, a
// nearly full disk, a low battery, and each is said on its row and inside it once opened, for
// a machine at hand and for the cloud's, one that holds no cells among them.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { AWAY, listedOf, STOPPED, WORK } from "../outline.ts";
import { acrossOf, tabOf, worthOf } from "../rows.ts";
import {
  CLOUD,
  cloudTold,
  machineTold,
  NEARLY_FULL,
  pattern,
  read,
  systemTold,
  type Told,
} from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();
const GONE = { side: "out of reach", matters: "Nothing there can be steered.", health: "bad" };
const BATTERY = {
  side: "on battery at 9%",
  matters: "It stops with its battery.",
  health: "watch",
};

/** What a machine out of reach is told as, carrying the looks `more` beside being out of reach. */
function gone(...more: readonly { side: string; matters: string; health: string }[]): Told {
  const looks = [GONE, ...more];
  return { reached: false, health: "bad", side: looks.map((look) => look.side), looks };
}

/** What the tab says of `system`. */
function tab(system: Parameters<typeof listedOf>[0]): string {
  return tabOf(worthOf(listedOf(system), acrossOf(system)));
}

it("says what else a machine at hand out of reach carries, on its row and inside it", () => {
  const wren = machineTold("wren", gone(BATTERY));
  const system = systemTold([machineTold("kestrel"), wren]);
  assert.equal(tab(system), "Your Machines: 1 worth a look");
  assert.match(
    read(outline(system, [], NOW)),
    pattern(String.raw`wren out of reach · not heard here yet · on battery at 9%`),
    "the tab counted a look no row says",
  );
  const opened = outline(system, [wren.key], NOW);
  assert.match(
    opened,
    pattern(String.raw`<p class="kid worth look">.*on battery at 9% .*It stops with its battery\.`),
    "opened, it didn't say why the look matters",
  );
  assert.doesNotMatch(
    opened,
    pattern(String.raw`class="meter"`),
    "one out of reach drew a reading",
  );
  const full = machineTold("wren", gone(NEARLY_FULL));
  assert.match(
    outline(systemTold([machineTold("kestrel"), full]), [full.key], NOW),
    pattern(String.raw`<p class="kid worth trouble">.*nearly full disk, 20 GB free .*Builds and`),
    "a look naming a reading that has no line out of reach was said nowhere",
  );
});

it("says what a cloud machine out of reach carries, though it holds no cells", () => {
  const full = cloudTold("000001", gone(NEARLY_FULL));
  const quiet = [cloudTold("000002", gone()), cloudTold("000003", gone())];
  const system = systemTold([machineTold("kestrel"), full, ...quiet]);
  assert.equal(tab(system), "Your Machines: 1 worth a look");
  assert.match(
    read(outline(system, [], NOW)),
    pattern(String.raw`Out of reach 3 machines · one disk nearly full`),
  );
  const opened = outline(system, [AWAY], NOW);
  assert.match(
    read(opened),
    pattern(String.raw`000001 not heard here yet · nearly full disk, 20 GB free`),
    "opened, the row didn't show which machine carries the look",
  );
  assert.match(read(opened), pattern(String.raw`2 of them hold nothing`));
  assert.match(
    read(opened),
    pattern(String.raw`never heard here 3`),
    "those the node never heard weren't counted apart",
  );
  assert.doesNotMatch(opened, pattern(String.raw`data-id="machine:${CLOUD}000002"`));
  assert.match(
    outline(system, [AWAY, full.key], NOW),
    pattern(String.raw`<p class="kid worth trouble">.*nearly full disk, 20 GB free .*Builds and`),
  );
});

it("a stopped machine's own looks stay, said on the line naming it and inside it", () => {
  const looks = { health: "bad", side: [NEARLY_FULL.side], looks: [NEARLY_FULL] };
  const kite = machineTold("kite", { reached: false, stopped: true, ...looks });
  const wren = machineTold("wren", { reached: false, stopped: true });
  const system = systemTold([machineTold("kestrel"), kite, wren]);
  assert.equal(tab(system), "Your Machines: 1 worth a look", "stopped, its disk is still his");
  assert.match(
    read(outline(system, [], NOW)),
    pattern(String.raw`Two machines stopped: kite and wren \. one disk nearly full among them`),
  );
  const opened = outline(system, [STOPPED], NOW);
  assert.match(
    read(opened),
    pattern(String.raw`kite · nearly full disk, 20 GB free Builds and sessions there fail`),
    "opened, the line didn't say which machine stopped carries the look",
  );
  assert.match(opened, pattern(String.raw`<p class="kid worth trouble">`));
  const fine = systemTold([machineTold("kestrel"), wren]);
  assert.equal(tab(fine), "Your Machines", "being stopped is nothing wrong");
  assert.doesNotMatch(outline(fine, [STOPPED], NOW), pattern(String.raw`class="kid worth`));
});

it("says at rest every look the tab counts, on the row that holds its machine", () => {
  const firmware = {
    side: "booted 2 hours ago after a firmware error",
    matters: "",
    health: "watch",
  };
  const system = systemTold([
    machineTold("kestrel"),
    machineTold("wren", gone(BATTERY)),
    cloudTold("000001", { cells: [1, 0], health: "watch", side: [firmware.side] }),
    cloudTold("000002", { health: "bad", side: [NEARLY_FULL.side], looks: [NEARLY_FULL] }),
    cloudTold("000003", gone(NEARLY_FULL)),
    cloudTold("000004", { reached: false, stopped: true, health: "watch", side: [firmware.side] }),
  ]);
  assert.equal(tab(system), "Your Machines: 5 worth a look");
  const rest = read(outline(system, [], NOW));
  for (const said of [
    "wren out of reach · not heard here yet · on battery at 9%",
    "At work in the cloud 1 machine · one worth a look",
    "Idle in the cloud 1 ready, holding nothing · one disk nearly full",
    "Out of reach 1 machine · one disk nearly full",
    "One machine stopped: …000004 . booted 2 hours ago after a firmware error",
  ]) {
    assert.ok(rest.includes(said), `the tab counts a look the page at rest doesn't say: ${said}`);
  }
});

it("marks a machine's row inside its part where its look is neither worth a look nor trouble", () => {
  const torn = cloudTold("000001", {
    cells: [1, 0],
    health: "not read",
    side: ["booted 2 hours ago after a firmware error"],
  });
  const system = systemTold([machineTold("kestrel"), torn]);
  assert.equal(tab(system), "Your Machines: 1 worth a look");
  assert.match(
    read(outline(system, [], NOW)),
    pattern(String.raw`At work in the cloud 1 machine · one worth a look`),
  );
  assert.match(
    outline(system, [WORK], NOW),
    pattern(
      String.raw`class="node cloud look" role="treeitem" data-id="${torn.key}"[^>]*>` +
        String.raw`<a [^>]*><span class="g"><svg class="dia look"`,
    ),
    "the part said one worth a look, and no row inside it was marked as the one",
  );
});

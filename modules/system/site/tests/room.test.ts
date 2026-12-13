// The room a machine has left, as it is drawn and said: a row at rest saying which of its three
// is nearest full, that one drawn the brightest and each saying itself in words; a part of the
// cloud on a ground filled as far as the cells its machines in reach hold of those they could,
// and none where their cells weren't read; a machine's load at its own scale, in cores, said in
// words inside its part only where it is filling; a radio's signal as a meter; and a laptop
// and a cloud machine as one kind of row, opening to the same lines and differing only as their
// records do.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { IDLE, MORE, WORK } from "../outline.ts";
import {
  all,
  CLOUD,
  cloudFigures,
  cloudTold,
  GB,
  machineTold,
  pattern,
  read,
  systemTold,
} from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();
const LAPTOP = {
  cores: 16,
  cpu_busy: 0.25,
  memory: 64 * GB,
  memory_available: 32 * GB,
  disk: 1000 * GB,
  disk_free: 360 * GB,
};

/** The names of the lines `markup` draws inside the row open deepest. */
function lines(markup: string): string[] {
  const inside = markup.slice(markup.indexOf("deepest"));
  return all(inside.slice(0, inside.indexOf('class="facts"')), String.raw`class="what">(\w+)<`);
}

it("says at rest the room a machine has left, draws that reading brightest and says all three", () => {
  // What it is and what powers it are said inside it, so its record says both here.
  const figures = { ...LAPTOP, model: "Example 14", on_battery: false };
  const kestrel = machineTold("kestrel", { figures, cells: [6, 12] });
  const drawn = outline(systemTold([kestrel]), [], NOW);
  const row = drawn.slice(0, drawn.indexOf('data-id="across"'));
  assert.match(
    read(row),
    pattern(String.raw`kestrel this machine · disk 64% full 18 cells`),
    "a machine's row at rest didn't say which of its three is nearest full",
  );
  assert.deepEqual(
    all(row, String.raw`<rect class="(lit(?: near)?)"`),
    ["lit", "lit", "lit near"],
    "the bar the words name wasn't the one drawn brightest",
  );
  assert.deepEqual(
    all(row, String.raw`<title>([^<]*)</title>`),
    ["processor 25% busy", "memory 50% in use", "disk 64% full"],
    "the three bars can't be told apart where the pointer rests on one",
  );
  assert.match(
    row,
    pattern(String.raw`class="sr">processor 25% busy, memory 50% in use, disk 64% full<`),
    "the three bars are drawn and never heard",
  );
  assert.doesNotMatch(
    read(row),
    pattern(String.raw`plugged in|Example`),
    "a row at rest led with its model or its power, which its room left no line for",
  );
});

it("says a machine out of reach has no readings, and draws none as heard", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"], figures: LAPTOP };
  const drawn = outline(systemTold([machineTold("kestrel"), machineTold("wren", gone)]), [], NOW);
  const row = drawn.slice(drawn.indexOf('data-id="machine:wren"'), drawn.indexOf("across"));
  assert.equal(all(row, String.raw`(class="unread")`).length, 3);
  assert.doesNotMatch(row, pattern(String.raw`class="sr"|64%`), "a reading kept was said as now");
  assert.deepEqual(all(row, String.raw`<title>([^<]*)</title>`), [
    "processor not read",
    "memory not read",
    "disk not read",
  ]);
});

/** A cloud machine holding `cells`, declaring the `most` it holds, or none where it takes any. */
function lentTold(digits: string, cells: number | null, most?: number) {
  return cloudTold(digits, {
    cells: cells === null ? null : [cells, 0],
    figures: { ...cloudFigures(), cells_at_most: most ?? null },
  });
}

it("stands a part of the cloud on a ground of the cells it holds against those it could", () => {
  const told = [lentTold("000001", 6, 8), lentTold("000002", 3, 8), lentTold("000003", 0, 8)];
  const drawn = outline(systemTold([machineTold("kestrel"), ...told]), [], NOW);
  assert.match(drawn, pattern(String.raw`<path class="held" d="M1 [\d.]+h43\.88"/>`));
  assert.match(
    drawn,
    pattern(
      String.raw`<title>9 of the 16 cells they hold at most</title>.*At work in the cloud.*` +
        String.raw`<span class="sr most">9 of the 16 cells they hold at most</span>`,
    ),
    "the ground under a part is drawn and never said in words",
  );
  assert.match(
    read(drawn),
    pattern(
      String.raw`At work in the cloud 2 machines 9 of the 16 cells they hold at most 9 cells`,
    ),
    "the row's own figure grew, and with it every row's last column",
  );
  assert.match(
    read(drawn),
    pattern(
      String.raw`Idle in the cloud 1 ready, holding nothing none of the 8 cells they hold at most`,
    ),
    "an idle part didn't say the cells it could hold",
  );
  const loose = outline(
    systemTold([machineTold("kestrel"), ...told, lentTold("000004", 2)]),
    [],
    NOW,
  );
  assert.match(read(loose), pattern(String.raw`At work in the cloud 3 machines 11 cells`));
  assert.doesNotMatch(
    loose.slice(0, loose.indexOf('data-id="idle"')),
    pattern(String.raw`class="ground"`),
    "a part with a machine that takes any number was drawn against a most it doesn't have",
  );
  const opened = outline(systemTold([machineTold("kestrel"), ...told]), [WORK], NOW);
  assert.match(
    read(opened),
    pattern(String.raw`cells 9 of the 16 they hold at most each 96 cores`),
    "opened, the part didn't say in words what its ground draws",
  );
  const lost = cloudTold("000009", { reached: false, cells: [0, 2] });
  const away = outline(systemTold([machineTold("kestrel"), lost]), [], NOW);
  assert.doesNotMatch(away, pattern(String.raw`class="ground"`), "none out of reach takes a cell");
});

it("draws no ground under a part whose cells weren't read, and says none held of its most", () => {
  const unread = [lentTold("000001", null, 8), lentTold("000002", null, 8)];
  const system = systemTold([machineTold("kestrel"), ...unread]);
  for (const path of [[], [IDLE]]) {
    const drawn = outline(system, path, NOW);
    assert.match(read(drawn), pattern(String.raw`Idle in the cloud 2 ready, their cells not read`));
    assert.doesNotMatch(
      drawn,
      pattern(String.raw`class="ground"|hold at most`),
      "a part whose cells weren't read stood on an empty ground, said to hold none of its most",
    );
  }
  const some = systemTold([
    machineTold("kestrel"),
    lentTold("000001", 0, 8),
    lentTold("000002", null, 8),
  ]);
  assert.doesNotMatch(
    outline(some, [IDLE], NOW),
    pattern(String.raw`class="ground"|hold at most`),
    "one machine's cells not read, and the part still said what all of it holds",
  );
});

it("counts a fold's ground over the machines in reach alone, as its most is", () => {
  const terns = Array.from({ length: 7 }, (_, at) => machineTold(`tern${at}`));
  const reached = machineTold("wren", { figures: { lent: false, cells_at_most: 8 } });
  const gone = { reached: false, health: "bad", side: ["out of reach"] };
  const stranded = machineTold("gull", { ...gone, cells: [0, 5], figures: { lent: false } });
  const system = systemTold([machineTold("kestrel"), ...terns, reached, stranded]);
  const drawn = outline(system, [], NOW);
  const fold = drawn.slice(drawn.indexOf('data-id="more"'), drawn.indexOf('data-id="across"'));
  assert.match(
    read(fold),
    pattern(
      String.raw`More at hand 2 machines · one out of reach still holds cells none of the 8 ` +
        String.raw`cells those in reach hold at most 5 cells`,
    ),
    "the fold's own figure lost the cells stranded out of reach, or its words them",
  );
  assert.match(
    fold,
    pattern(String.raw`<title>none of the 8 cells those in reach hold at most</title>`),
    "cells stranded out of reach were set against the most of the machines in reach",
  );
  assert.doesNotMatch(fold, pattern(String.raw`class="held"`), "and drawn on their ground");
  assert.match(
    read(outline(system, [MORE], NOW)),
    pattern(String.raw`cells none of the 8 those in reach hold at most`),
    "opened, the fold said otherwise than its ground",
  );
});

it("says a machine's processor at its own scale: the cores it has, and those free", () => {
  const lent = cloudTold("000001", {
    cells: [15, 0],
    figures: { ...cloudFigures(), cpu_busy: 7 / 96, cells_at_most: 20 },
  });
  const key = `machine:${CLOUD}000001`;
  const drawn = read(outline(systemTold([machineTold("kestrel"), lent]), [WORK, key], NOW));
  assert.match(
    drawn,
    pattern(String.raw`Processor of 96 cores 89 free Memory of 378 GB 340 GB free`),
    "a machine with seven of 96 cores busy didn't say the 89 it has free",
  );
  assert.match(drawn, pattern(String.raw`Cells 15 busy 15 of 20`));
});

it("says a machine's fullest reading in words inside its part only where it is filling", () => {
  const machines = [
    cloudTold("000001", { cells: [1, 0], figures: cloudFigures([0.1, 0.1, 0.74]) }),
    cloudTold("000002", { cells: [1, 0], figures: cloudFigures([0.1, 0.1, 0.75]) }),
    cloudTold("000003", { cells: [1, 0], figures: cloudFigures([0.9, 0.1, 0.5]) }),
    cloudTold("000004", {
      cells: [1, 0],
      figures: { ...cloudFigures([0.1, 0.1, 0.2]), charge: 40, on_battery: true },
    }),
  ];
  const drawn = outline(systemTold([machineTold("kestrel"), ...machines]), [WORK], NOW);
  assert.deepEqual(
    all(drawn, String.raw`class="quiet short" aria-hidden="true">([^<]*)<`),
    ["disk 75% full", "processor 90% busy", "on battery at 40%"],
    "a machine's row said its room in words where it has plenty, or kept quiet where it is filling",
  );
  assert.equal(
    all(drawn, String.raw`(class="sr">processor \d+% busy, memory)`).length,
    4,
    "a machine that says nothing in words is still heard",
  );
});

it("draws a radio's signal as a meter like the others, and none on a wire", () => {
  const wifi = { device: "mac:0a", by: "5 GHz", point: "Hall", bars: 4, room_mbps: 180 };
  const wired = { device: "mac:0b", by: "wired", point: "Den", room_mbps: 900 };
  const network = (places: readonly object[]) => {
    const kestrel = machineTold("kestrel", { ties: { network: places } });
    const drawn = outline(systemTold([kestrel]), ["machine:kestrel"], NOW);
    return drawn.slice(drawn.indexOf(">Network<"), drawn.indexOf(">Code<"));
  };
  assert.match(
    network([wifi]),
    pattern(String.raw`class="lit" x="0" y="1" width="48".*Wi-Fi to the Hall point, 5 GHz, strong`),
    "four bars of five weren't drawn as a meter four fifths full",
  );
  assert.doesNotMatch(network([wired]), pattern(String.raw`class="meter"`), "a wire drew a signal");
  assert.doesNotMatch(network([wifi, wired]), pattern(String.raw`class="meter"`));
});

it("opens a laptop and a cloud machine to the same lines, differing only as their records do", () => {
  const laptop = machineTold("osprey", { figures: LAPTOP, cells: [1, 0] });
  const lent = cloudTold("000001", { figures: { ...LAPTOP, lent: true }, cells: [1, 0] });
  const system = systemTold([machineTold("kestrel"), laptop, lent]);
  const hand = outline(system, ["machine:osprey"], NOW);
  const cloud = outline(system, [WORK, lent.key], NOW);
  assert.deepEqual(lines(hand), ["Processor", "Memory", "Disk", "Cells", "Network"]);
  assert.deepEqual(
    lines(cloud),
    ["Processor", "Memory", "Disk", "Cells"],
    "a cloud machine, never at home, was said not seen on the home network",
  );
  const unread = cloudTold("000003", {
    figures: { ...LAPTOP, lent: true },
    cells: [1, 0],
    ties: { network: null },
  });
  const blind = systemTold([machineTold("kestrel"), unread]);
  assert.deepEqual(
    lines(outline(blind, [WORK, unread.key], NOW)),
    ["Processor", "Memory", "Disk", "Cells"],
    "a cloud machine was given a network line saying only that the network wasn't read",
  );
  const own = machineTold("osprey", { figures: LAPTOP, ties: { network: null } });
  assert.match(
    read(outline(systemTold([machineTold("kestrel"), own]), [own.key], NOW)),
    pattern(String.raw`Network not read: the network&#39;s answer couldn&#39;t be had`),
    "one of his own, at home when it is anywhere, wasn't said not read",
  );
  const said = (markup: string) => {
    const inside = read(markup.slice(markup.indexOf("deepest")));
    return inside.slice(inside.indexOf("Processor"), inside.indexOf("Cells"));
  };
  assert.equal(said(cloud), said(hand), "the same readings were said otherwise of a cloud machine");
  assert.doesNotMatch(hand, pattern(String.raw`read on osprey itself`), "a line that says nothing");
  const charged = cloudTold("000002", {
    cells: [1, 0],
    figures: { ...LAPTOP, lent: true, charge: 40, on_battery: true },
    ties: { network: [{ device: "mac:0c", by: "wired", point: "Den" }] },
  });
  const odd = outline(systemTold([machineTold("kestrel"), charged]), [WORK, charged.key], NOW);
  assert.deepEqual(
    lines(odd),
    ["Processor", "Memory", "Disk", "Battery", "Cells", "Network"],
    "a cloud machine whose record says a battery and a place on the network drew neither",
  );
  assert.deepEqual(all(odd.slice(odd.indexOf("deepest")), String.raw`data-way="(\w)"`), [
    "l",
    "m",
    "n",
  ]);
});

it("draws a laptop folded among many as a cloud machine is drawn in its part, row for row", () => {
  const terns = Array.from({ length: 8 }, (_, at) => machineTold(`tern${at}`));
  const folded = machineTold("wren", { figures: LAPTOP, cells: [2, 0] });
  const lent = cloudTold("000001", { figures: { ...LAPTOP, lent: true }, cells: [2, 0] });
  const system = systemTold([machineTold("kestrel"), ...terns, folded, lent]);
  const rowOf = (markup: string, key: string) => {
    const from = markup.indexOf(`data-id="${key}"`);
    return markup.slice(markup.indexOf("<span", from), markup.indexOf("</a>", from));
  };
  const hand = rowOf(outline(system, [MORE], NOW), folded.key);
  const cloud = rowOf(outline(system, [WORK], NOW), lent.key);
  const drawing = (row: string) => row.slice(row.indexOf('<span class="says">'));
  assert.equal(drawing(hand), drawing(cloud), "the two rows draw or say their readings apart");
  assert.match(hand, pattern(String.raw`class="lit near"`));
  assert.ok(
    drawing(hand).startsWith('<span class="says">') && drawing(hand).includes('class="tri"'),
    "neither row's readings were found, so nothing was held alike",
  );
});

// The words one machine is said in: the phrase after its name, the room it has left or what
// asks apart from it, each of its readings with what is free as its figure, its cells against
// the most it holds, its signal where it has one, its pairs, and its times, today, yesterday
// or a date.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  batterySaid,
  cellsLine,
  codeLine,
  factsOf,
  handPhrase,
  many,
  networkLine,
  processorSaid,
  readingSaid,
  roomSaid,
  threeSaid,
  whenSaid,
} from "../machine.ts";
import type { Thing } from "../model.ts";
import { listedOf } from "../outline.ts";
import {
  CLOUD,
  cloudTold,
  GB,
  inZone,
  machineTold,
  NEARLY_FULL,
  systemTold,
  type Told,
} from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();

/** A machine at hand named `name`, told as `told`, as the page makes it. */
function hand(told: Told = {}, name = "kestrel"): Thing {
  const [thing] = listedOf(systemTold([machineTold(name, told)])).hand;
  assert.ok(thing, "the record made no machine at hand");
  return thing;
}

/** Figures with `busy` of a processor, `held` of 64 GB of memory and `full` of a 1 TB disk. */
function used(busy: number, held: number, full: number): object {
  return {
    cores: 16,
    cpu_busy: busy,
    memory: 64 * GB,
    memory_available: Math.round(64 * (1 - held)) * GB,
    disk: 1000 * GB,
    disk_free: Math.round(1000 * (1 - full)) * GB,
  };
}

it("says a machine at hand is this one and which of its three is nearest full, and how near", () => {
  const disk = hand({ figures: { ...used(0.1, 0.54, 0.64), on_battery: false, charge: 74 } });
  assert.deepEqual(
    handPhrase(disk, "kestrel", NOW),
    { said: "this machine · disk 64% full", asks: "", tone: "well" },
    "a machine at rest didn't say the room it has left",
  );
  for (const [figures, said] of [
    [used(0.9, 0.54, 0.64), "processor 90% busy"],
    [used(0.1, 0.75, 0.64), "memory 75% in use"],
    [used(0.5, 0.5, 0.5), "processor 50% busy"],
    [{ cores: 16, cpu_busy: 0.25 }, "processor 25% busy"],
    [{ model: "Example 14", system: "macos" }, ""],
  ] as const) {
    const other = hand({ figures }, "osprey");
    assert.equal(handPhrase(other, "kestrel", NOW).said, said, "another machine's row");
  }
  assert.equal(many(1234, "machine"), "1,234 machines", "thousands aren't grouped");
});

it("says how far a machine on battery is charged in place of its three, since that runs out first", () => {
  const away = hand({ figures: { ...used(0.1, 0.5, 0.9), on_battery: true, charge: 74 } });
  assert.equal(handPhrase(away, "kestrel", NOW).said, "this machine · on battery at 74%");
  const unsaid = hand({ figures: { ...used(0.1, 0.5, 0.9), on_battery: true } }, "osprey");
  assert.equal(handPhrase(unsaid, "kestrel", NOW).said, "on battery");
  const over = hand({ figures: { on_battery: true, charge: 104 } }, "osprey");
  assert.equal(handPhrase(over, "kestrel", NOW).said, "on battery at 100%");
});

it("says each of a machine's three in words, as they are heard and as the pointer finds them", () => {
  assert.equal(readingSaid("disk", 0.64), "disk 64% full");
  assert.equal(readingSaid("memory", undefined), "memory not read");
  const thing = hand({
    figures: { cores: 16, cpu_busy: 0.25, disk: 1000 * GB, disk_free: 40 * GB },
  });
  assert.equal(threeSaid(thing), "processor 25% busy, memory not read, disk 96% full");
});

it("says what asks on the row it belongs to, in its tone, in place of its room", () => {
  const looks = [
    NEARLY_FULL,
    { side: "booted 3 hours ago after a firmware error", matters: "", health: "watch" },
  ];
  const thing = hand({
    health: "bad",
    side: looks.map((look) => look.side),
    looks,
    figures: used(0.1, 0.5, 0.98),
  });
  assert.deepEqual(handPhrase(thing, "kestrel", NOW), {
    said: "this machine",
    asks: "nearly full disk, 20 GB free, and 1 more",
    tone: "trouble",
  });
  const watch = hand({ health: "watch", side: ["code wants a look"] });
  assert.deepEqual(
    [handPhrase(watch, "kestrel", NOW).asks, handPhrase(watch, "kestrel", NOW).tone],
    ["code wants a look", "look"],
    "a side with no looks listed is what asks, as its machine stands",
  );
});

it("says a machine at hand out of reach, when it was heard and the cells left on it", () => {
  const lost = hand(
    { health: "bad", side: ["out of reach"], reached: false, cells: [1, 0] },
    "wren",
  );
  assert.deepEqual(handPhrase(lost, "kestrel", NOW), {
    said: "out of reach · not heard here yet",
    asks: "1 cell still on it",
    tone: "look",
  });
  const heard = hand(
    { reached: false, heardAt: new Date(2026, 11, 11, 23, 5).toISOString() },
    "wren",
  );
  assert.equal(
    handPhrase(heard, "kestrel", NOW).said,
    "out of reach · last heard yesterday, 23:05",
  );
  const unread = hand({ reached: false, cells: null }, "wren");
  assert.deepEqual(
    [handPhrase(unread, "kestrel", NOW).asks, handPhrase(unread, "kestrel", NOW).tone],
    ["", "well"],
    "cells that weren't read were said of one out of reach",
  );
});

it("anything else one out of reach says stays a look of its own, on its row", () => {
  const battery = { side: "on battery at 9%", matters: "It stops.", health: "watch" };
  const gone = { side: "out of reach", matters: "Nothing there can be steered.", health: "bad" };
  const dead = hand(
    {
      health: "bad",
      side: ["out of reach", battery.side],
      looks: [gone, battery],
      reached: false,
    },
    "wren",
  );
  assert.deepEqual(
    handPhrase(dead, "kestrel", NOW),
    { said: "out of reach · not heard here yet", asks: "on battery at 9%", tone: "look" },
    "a laptop that died on battery said only that it is out of reach",
  );
  const full = hand(
    {
      health: "bad",
      side: ["out of reach", NEARLY_FULL.side],
      looks: [gone, NEARLY_FULL],
      reached: false,
      cells: [2, 0],
    },
    "wren",
  );
  assert.deepEqual(
    [handPhrase(full, "kestrel", NOW).asks, handPhrase(full, "kestrel", NOW).tone],
    ["2 cells still on it · nearly full disk, 20 GB free", "trouble"],
    "the cells left on it and its disk weren't both said, the worse setting the tone",
  );
});

it("says a machine that wasn't read is not read", () => {
  const unread = hand({ health: "not read" });
  assert.equal(handPhrase(unread, "kestrel", NOW).said, "this machine · not read");
  assert.deepEqual(processorSaid(unread.ties.figures), { quiet: "not read", figure: "" });
  assert.deepEqual(roomSaid(undefined, undefined), { quiet: "not read", figure: "" });
  assert.equal(batterySaid(unread.ties.figures), undefined, "a machine with no battery drew one");
});

it("says each reading with what is free at its far edge", () => {
  const { figures } = hand({
    figures: { cores: 16, cpu_busy: 0.875, charge: 74, on_battery: false },
  }).ties;
  assert.deepEqual(
    processorSaid(figures),
    { quiet: "of 16 cores", figure: "2 free" },
    "a processor didn't say what is free of it, as memory and a disk do",
  );
  const large = hand({ figures: { cores: 96, cpu_busy: 7 / 96 } }).ties.figures;
  assert.deepEqual(
    processorSaid(large),
    { quiet: "of 96 cores", figure: "89 free" },
    "a machine of 96 cores with seven busy didn't say the 89 it has free",
  );
  const coreless = hand({ figures: { cpu_busy: 0.2 } }).ties.figures;
  assert.deepEqual(processorSaid(coreless), { quiet: "", figure: "80% free" });
  const unread = hand({ figures: { cores: 16 } }).ties.figures;
  assert.deepEqual(processorSaid(unread), { quiet: "of 16 cores · not read", figure: "" });
  assert.deepEqual(roomSaid(67 * GB, 31 * GB), { quiet: "of 67 GB", figure: "31 GB free" });
  assert.deepEqual(roomSaid(1023 * GB, 369 * GB), { quiet: "of 1 TB", figure: "369 GB free" });
  assert.deepEqual(batterySaid(figures), { quiet: "plugged in", figure: "74%" });
});

it("says a machine's cells, and that they weren't read when the mycelium's health wasn't", () => {
  assert.deepEqual(cellsLine(hand({ cells: [6, 12] }).ties), { quiet: "6 busy", figure: "18" });
  assert.deepEqual(cellsLine(hand({ cells: [0, 0] }).ties), {
    quiet: "none busy or idle",
    figure: "0",
  });
  const ended = hand({ ties: { cells: { busy: 4, idle: 5, ended: 2 } } });
  assert.deepEqual(cellsLine(ended.ties), { quiet: "4 busy, 2 ended", figure: "9" });
  const capped = hand({ cells: [6, 9], figures: { cells_at_most: 20 } });
  assert.deepEqual(
    cellsLine(capped.ties),
    { quiet: "6 busy", figure: "15 of 20" },
    "the most cells a machine declares it holds went unsaid beside those it holds",
  );
  const kept = hand({ cells: null, ties: { kept: { cells: "as read at 00:19" } } });
  assert.deepEqual(cellsLine(kept.ties), {
    quiet: "not read: the mycelium's health couldn't be had · as read at 00:19",
    figure: "",
  });
});

it("says where a machine meets the network, a figure for one place and each its own for two", () => {
  const wifi = { device: "mac:0a", by: "5 GHz", point: "Hall", bars: 4, room_mbps: 180 };
  const wired = { device: "mac:0b", by: "wired", point: "Den", room_mbps: 900 };
  assert.deepEqual(
    networkLine(hand({ ties: { network: [wifi] } }).ties),
    {
      quiet: "Wi-Fi to the Hall point, 5 GHz, strong",
      figure: "180 Mb/s",
      device: "mac:0a",
      signal: 0.8,
    },
    "a radio's four bars of five weren't its signal's share",
  );
  assert.deepEqual(networkLine(hand({ ties: { network: [wifi, wired] } }).ties), {
    quiet: "Wi-Fi to the Hall point, 5 GHz, strong, 180 Mb/s; wired to the Den point, 900 Mb/s",
    figure: "",
    device: "mac:0a",
    signal: undefined,
  });
  assert.equal(
    networkLine(hand({ ties: { network: [wired] } }).ties).signal,
    undefined,
    "a wire was drawn a signal",
  );
  assert.equal(networkLine(hand({ ties: { network: [{ ...wifi, bars: 9 }] } }).ties).signal, 1);
  assert.equal(networkLine(hand().ties).quiet, "not seen on the home network");
  assert.equal(
    networkLine(hand({ ties: { network: null } }).ties).quiet,
    "not read: the network's answer couldn't be had",
  );
  const kept = { network: "as read at 00:20" };
  assert.equal(
    networkLine(hand({ ties: { network: [wired], kept } }).ties).quiet,
    "wired to the Den point · as read at 00:20",
    "a place read from the network's kept answer didn't say so",
  );
  const weak = { by: "2.4 GHz", bars: 1 };
  assert.equal(
    networkLine(hand({ ties: { network: [weak] } }).ties).quiet,
    "Wi-Fi to an unnamed point, 2.4 GHz, weak",
  );
});

it("counts a machine's code where it was read, and says where it's read from another", () => {
  const code = { repositories: 5, checkouts: 6, trees: 40, behind: 2, changes: 0 };
  assert.deepEqual(codeLine(hand({ ties: { code } }).ties, "kestrel", true), {
    quiet: "6 checkouts of 5 repositories, 2 behind",
    figure: "40 trees",
    read: true,
  });
  assert.deepEqual(codeLine(hand().ties, "osprey", false), {
    quiet: "read on osprey itself",
    figure: "",
    read: false,
  });
  assert.equal(codeLine(hand().ties, "kestrel", true).quiet, "not read: repos couldn't be had");
  assert.equal(
    codeLine(hand({ ties: { kept: { code: "as read at 00:21" } } }).ties, "kestrel", true).quiet,
    "not read: repos couldn't be had · as read at 00:21",
    "code read from a kept answer didn't say so",
  );
});

it("says a time by its day: today, yesterday, or a date, with its year when it's another", () => {
  const at = (...when: [number, number, number, number, number]): string =>
    new Date(...when).toISOString();
  assert.equal(whenSaid(at(2026, 11, 12, 2, 26), NOW), "today, 02:26");
  assert.equal(whenSaid(at(2026, 11, 11, 13, 27), NOW), "yesterday, 13:27");
  assert.equal(whenSaid(at(2026, 11, 5, 8, 32), NOW), "5 Dec, 08:32");
  assert.equal(whenSaid(at(2025, 11, 5, 8, 32), NOW), "5 Dec 2025, 08:32");
  assert.equal(whenSaid("soon", NOW), "an unknown time");
});

it("says today and yesterday true across days of 25 and 23 hours", () => {
  inZone("America/Toronto", () => {
    // 1 Nov 2026 runs 25 hours there, and 8 Mar 2026 runs 23.
    const late = "2026-11-02T04:30:00Z";
    assert.equal(whenSaid(late, Date.parse("2026-11-01T14:00:00Z")), "today, 23:30");
    assert.equal(whenSaid(late, Date.parse("2026-11-02T17:00:00Z")), "yesterday, 23:30");
    assert.equal(
      whenSaid("2026-03-08T04:30:00Z", Date.parse("2026-03-09T16:00:00Z")),
      "7 Mar, 23:30",
    );
    assert.equal(
      whenSaid("2026-03-09T03:30:00Z", Date.parse("2026-03-09T16:00:00Z")),
      "yesterday, 23:30",
      "the last half hour of a day of 23 hours wasn't yesterday's",
    );
  });
});

it("pairs a machine's model, system and update, and a cloud machine's whole name", () => {
  const updated = new Date(2026, 11, 12, 2, 26).toISOString();
  const figures = { model: "Example 14", os: "NixOS 26.11", system: "linux", updated_at: updated };
  const said = (extra: object): readonly unknown[] =>
    factsOf(hand({ figures: { ...figures, ...extra } }), NOW).map((each) => [
      each.label,
      each.value,
    ]);
  assert.deepEqual(said({ update_step: "done" }), [
    ["model", "Example 14"],
    ["system", "NixOS 26.11"],
    ["updated", "today, 02:26"],
  ]);
  assert.deepEqual(said({}).at(-1), ["updated", "today, 02:26, its step not said"]);
  assert.deepEqual(
    said({ update_step: "refused", update_why: "the Mac is over its room" }).at(-1),
    ["updated", "today, 02:26, refused: the Mac is over its room"],
  );
  assert.deepEqual(said({ update_step: "done", update_why: "it boots another" }).at(-1), [
    "updated",
    "today, 02:26, but it boots another",
  ]);
  const [cloud] = listedOf(systemTold([cloudTold("417287", { reached: false })])).away;
  assert.ok(cloud, "the record made no cloud machine");
  assert.deepEqual(
    factsOf(cloud, NOW).map((each) => each.label),
    ["system", "last heard"],
    "a machine whose row shows its whole name said it again",
  );
  assert.deepEqual(factsOf(cloud, NOW, true), [
    { label: "whole name", value: `${CLOUD}417287`, code: true },
    { label: "system", value: "NixOS 26.11" },
    { label: "last heard", value: "not here yet" },
  ]);
});

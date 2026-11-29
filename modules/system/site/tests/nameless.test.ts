// How the page leads a thing the node gave no name: shown unnamed and keyed
// by its place (modules/system/src/keys.rs), it has no place on the map to
// open, and the map's `#machine=unnamed` is the machine the node really named
// unnamed. So its name is drawn with no link to the map, and no look or
// builders' card leads there by the name it is shown by.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Held } from "../../../local-sites/kit/records.ts";
import { partsOf } from "../draw.ts";
import { looksOf } from "../looks.ts";
import { type System, systemOf } from "../model.ts";

const summary = {
  key: "summary",
  kind: "summary",
  machine: "kestrel",
  read_at: "2026-11-28T12:00:00Z",
  health: "bad",
  parts: ["machines"],
};

const KEYS = ["machine:unnamed", "machine:#1", "machine:#2", "builder:#1", "builder:kite"];

const machines = {
  key: "part:machines",
  kind: "part",
  part: "machines",
  health: "bad",
  says: "",
  side: [],
  holds: "3 machines",
  things: KEYS,
  deeper: { command: "mycelium machines", site: "mycelium/", launcher: "Agents" },
};

/** A machine's record, as the daemon tells one, keyed `key` and shown unnamed. */
function machine(key: string, health: string, side: string[], reached = true) {
  return { key, kind: "machine", name: "unnamed", health, side, ties: { reached } };
}

/** A builder's record, as the daemon tells one, keyed `key` and shown as `name`. */
function builder(key: string, name: string, health: string, side: string[]) {
  return { key, kind: "builder", name, health, says: "isn't answering", side, ties: null };
}

const records = [
  // The machine the node named unnamed, which the map opens for `#machine=unnamed`.
  machine("machine:unnamed", "watch", ["on battery at 12%"]),
  machine("machine:#1", "watch", ["nearly full disk, 2 GB free"]),
  machine("machine:#2", "bad", ["out of reach"], false),
  builder("builder:#1", "unnamed", "bad", ["not answering"]),
  builder("builder:kite", "kite", "watch", ["not answering"]),
];

/** The system these records hold. */
function systemOfThese(): System {
  const held = new Held();
  held.took({ records: [summary, machines, ...records] });
  const system = systemOf(held, held, held);
  assert.ok(system, "the summary is told");
  return system;
}

/** Every link `markup` holds to the map, in the order it holds them. */
function mapLinksOf(markup: string): readonly string[] {
  return [...markup.matchAll(/href="(?<href>\.\.\/mycelium\/[^"]*)"/gu)].map(
    (each) => each.groups?.["href"] ?? "",
  );
}

/** What `drawn` holds of the section `id` names, from its id to its end. */
function sectionOf(drawn: string, id: string): string {
  const [, section] = drawn.split(`id="${id}"`);
  return section?.split("</section>\n")[0] ?? "";
}

it("draws a nameless machine's name with no link to the map", () => {
  const drawn = partsOf(systemOfThese(), (at) => `at ${at}`);
  const named = sectionOf(drawn, "machine-1");
  const nameless = sectionOf(drawn, "machine-2");
  assert.deepEqual(
    mapLinksOf(named),
    ["../mycelium/#machine=unnamed", "../mycelium/#machine=unnamed"],
    "the machine the node named unnamed stopped leading to itself on the map",
  );
  assert.deepEqual(
    mapLinksOf(nameless),
    [],
    "a machine the node gave no name leads to the map as the one it named unnamed",
  );
  assert.ok(
    nameless.includes('<h2 class="name" id="name-machine-2"><span translate="no">unnamed</span>'),
    `a nameless machine's name stopped being drawn, unlinked: ${nameless}`,
  );
});

it("names a nameless machine out of reach with no link to the map", () => {
  const away = sectionOf(
    partsOf(systemOfThese(), (at) => `at ${at}`),
    "away",
  );
  assert.deepEqual(
    mapLinksOf(away),
    [],
    "a machine out of reach the node gave no name leads to the map as another",
  );
  assert.ok(
    away.includes('<li><span translate="no">unnamed</span>'),
    `a nameless machine out of reach stopped being named, unlinked: ${away}`,
  );
});

it("leads no look at a nameless machine or builder to the map by the name it is shown by", () => {
  const looks = looksOf(systemOfThese(), 0).looks;
  const hrefs = looks.map((look) => [look.row, look.href]);
  const unnamed = hrefs.filter(([, href]) => href?.includes("=unnamed"));
  assert.deepEqual(
    unnamed,
    [["look:machine:unnamed:0:on battery at 12%", "../mycelium/#machine=unnamed"]],
    "a look at a nameless thing leads to the map as the machine the node named unnamed",
  );
});

it("lands the builders' card on a builder the node named, past a nameless one worse", () => {
  const drawn = partsOf(systemOfThese(), (at) => `at ${at}`);
  const [, card] = drawn.split('data-part="part-builders"');
  assert.deepEqual(
    mapLinksOf(card?.split("</section>")[0] ?? ""),
    ["../mycelium/#builder=kite"],
    "the builders' card leads to the map by a nameless builder's shown name",
  );
});

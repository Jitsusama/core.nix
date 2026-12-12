// Every word of a record reaches the page as text, never as markup: each string a record may
// carry is given markup of its own and the outline drawn in each of its states, since the
// outline is written whole into the page and nothing else stands between a record and it.
// And a machine or a builder the daemon shows by a plain name is led to the map, and to its
// own address, by the name its node gave it.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { escaped } from "../opened.ts";
import { ACROSS, AWAY, IDLE, MORE, STOPPED, WORK } from "../outline.ts";
import {
  CLOUD,
  cloudTold,
  fleetTold,
  machineTold,
  NEARLY_FULL,
  own,
  partTold,
  pattern,
  systemTold,
} from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();

/** Markup a record might carry in any of its words: a tag, and a quote of each kind. */
const SLY = `<b data-x="1" onclick='x'>`;

/**
 * The fields left as told: a record's key and kind, and the words the page reads a state by.
 * A key and an update's step reach the page as written too, so one machine of the odd carries
 * markup in each (`SLY_KEY`, finch).
 */
const AS_TOLD = new Set(["key", "kind", "part", "health", "things", "update_step"]);

/** The fields the page reads only where they open as it expects, so their markup comes last. */
const OPENS = new Set(["address", "link", "site"]);

/** `value` with markup in every string it holds, at any depth, the field `field` naming it. */
function sly(value: unknown, field = ""): unknown {
  if (AS_TOLD.has(field)) {
    return value;
  }
  if (typeof value === "string") {
    return OPENS.has(field) ? `${value}${SLY}` : `${SLY}${value}`;
  }
  if (Array.isArray(value)) {
    return value.map((each) => sly(each, field));
  }
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([name, each]) => [name, sly(each, name)]));
  }
  return value;
}

/** `records`, each with markup in every string it holds. */
function slyly<T extends object>(records: readonly T[]): T[] {
  return records.map((each) => sly(each) as T);
}

const GONE = { side: "out of reach", matters: "Nothing there can be steered.", health: "bad" };
const WHY = { update_step: "refused", update_why: "the room is short", updated_at: "soon" };
const PLACE = { device: "mac:0a", by: "5 GHz", point: "Hall", bars: 4, room_mbps: 180 };
const KEPT = { cells: "as read at 00:19", network: "as read at 00:20", code: "as read at 00:21" };

/** A key no daemon would mint, which the page takes as it comes and writes as a row's id. */
const SLY_KEY = `machine:${SLY}`;

/** One machine of each kind the outline draws apart, beside the drawing's fleet. */
const ODD = [
  { ...machineTold("heron"), key: SLY_KEY },
  machineTold("finch", { figures: { update_step: SLY, updated_at: "soon" } }),
  machineTold("osprey", {
    health: "bad",
    side: [NEARLY_FULL.side, "code failing"],
    looks: [NEARLY_FULL, { side: "code failing", matters: "Builds there fail.", health: "bad" }],
    figures: { lent: false, model: "Example 14", system: "beos", charge: 9, ...WHY },
    ties: { network: [PLACE], kept: KEPT, code: null },
  }),
  machineTold("wren", {
    reached: false,
    health: "bad",
    side: [GONE.side, "on battery at 9%"],
    looks: [GONE, { side: "on battery at 9%", matters: "It stops.", health: "watch" }],
    figures: { lent: false },
  }),
  { ...machineTold("kite", { figures: { lent: false } }), called: "kite\u200b" },
  machineTold("gull", { reached: false, stopped: true, health: "bad", side: ["code failing"] }),
  cloudTold("000009", { reached: false, stopped: true }),
  // A cloud machine whose name ends in no digits goes by its last letters, as they came; worth
  // a look, so it is among the idle the row names.
  machineTold(`tern${SLY}`, { health: "watch", side: ["code failing"], figures: { lent: true } }),
];
const PARTS = [
  partTold("mycelium", { health: "not read", says: "mycelium health gave no answer" }),
  partTold("network", { health: "watch", holds: "12 devices", side: ["a radio is busy", "more"] }),
  partTold("code", { side: ["as read at 00:19; just now repos --json gave no answer"] }),
];
const BUILDERS = [
  { key: "builder:heron", kind: "builder", name: "heron", health: "bad", says: "(refused)" },
  { key: "builder:gull", kind: "builder", name: "gull", called: "gull\u200b", says: "answers" },
];

/** A system told every record with markup in it: the fleet as `fleet` gives it, and the odd. */
function slySystem(fleet: ReturnType<typeof fleetTold>) {
  return systemTold(slyly([...fleet, ...ODD]), {
    parts: slyly(PARTS),
    builders: slyly(BUILDERS),
    says: `${SLY}the node knows of no machine`,
  });
}

const FULL = `machine:${CLOUD}417287`;
/** The rows opened for each state the outline is drawn in, the outermost first. */
const STATES: readonly (readonly string[])[] = [
  [],
  ["machine:kestrel"],
  ["machine:osprey"],
  ["machine:wren"],
  [WORK],
  [WORK, FULL],
  [IDLE],
  [IDLE, `machine:${CLOUD}700000`],
  [AWAY],
  [AWAY, `machine:${CLOUD}900000`],
  [STOPPED],
  [ACROSS],
  [MORE],
  [MORE, `machine:${CLOUD}700031`],
  [SLY_KEY],
  ["machine:finch"],
];

it("makes any words safe to stand in markup, as text or an attribute's value", () => {
  assert.equal(escaped(`<b a="x">'&'</b>`), "&#60;b a=&#34;x&#34;&#62;&#39;&#38;&#39;&#60;/b&#62;");
});

it("a record's words reach the page as text, never as markup, in every state it draws", () => {
  // The drawing's fleet, and the same all Joel's own, which draws the fold.
  const systems = [slySystem(fleetTold()), slySystem(fleetTold().map(own))];
  let said = 0;
  for (const system of systems) {
    for (const path of STATES) {
      const noted = { under: path.at(-1) ?? ACROSS, words: SLY };
      const drawn = outline(system, path, NOW, { noted });
      for (const raw of ["<b ", 'data-x="', "onclick='"]) {
        assert.ok(
          !drawn.includes(raw),
          `with ${path.join(" > ")} open a record's ${raw} reached the page as markup: ` +
            drawn.slice(Math.max(0, drawn.indexOf(raw) - 120), drawn.indexOf(raw) + 40),
        );
      }
      said += drawn.split("&#60;b data-x=").length - 1;
    }
  }
  assert.ok(said > 1000, `only ${said} of the records' words were drawn at all, so few were tried`);
  const keyed = outline(systems[0] ?? slySystem([]), [SLY_KEY], NOW);
  assert.match(
    keyed,
    pattern(String.raw`data-id="machine:&#60;b data-x=&#34;1&#34; onclick=&#39;x&#39;&#62;"`),
    "the machine whose key carries markup wasn't drawn, so its key was never tried",
  );
  assert.match(
    outline(systems[0] ?? slySystem([]), ["machine:finch"], NOW),
    pattern(String.raw`an unknown time, &#60;b data-x=`),
    "the update's step that carries markup wasn't said, so it was never tried",
  );
  const empty = outline(systemTold([], { says: `${SLY}no machine` }), [], NOW);
  assert.doesNotMatch(empty, pattern(String.raw`<b `), "the part's own why reached it as markup");
  assert.match(empty, pattern(String.raw`&#60;b data-x=`));
});

it("leads a machine shown by a plain name to the map and to its own address by its node's", () => {
  const key = "machine:kite%E2%80%8B";
  const kite = { ...machineTold("kite", { address: null }), key, called: "kite\u200b" };
  const alike = [kite, machineTold("kite")];
  const drawn = outline(systemTold([machineTold("kestrel"), ...alike]), [key], NOW);
  assert.equal(
    drawn.split('<span class="name" translate="no">kite</span>').length - 1,
    2,
    "two machines shown by one plain name weren't a row each",
  );
  assert.equal(
    outline(systemTold(alike, { here: "kite" }), [], NOW).split("this machine").length - 1,
    1,
    "a machine shown alike was said to be this one, which only the one its node named so is",
  );
  assert.match(
    drawn,
    pattern(String.raw`<a class="line" href="#machine=kite%E2%80%8B"`),
    "its own address went by the name it is shown by",
  );
  assert.match(
    drawn,
    pattern(String.raw`href="\.\./mycelium/#machine=kite%E2%80%8B" data-way="m"`),
    "the way to the map went by the name it is shown by, which is another machine's there",
  );
  const cloud = { ...cloudTold("000001", { cells: [1, 0] }), called: `${CLOUD}000001\u200b` };
  assert.match(
    outline(systemTold([machineTold("kestrel"), cloud]), [WORK, cloud.key], NOW),
    pattern(String.raw`href="\.\./mycelium/#machine=${CLOUD}000001%E2%80%8B" data-way="m"`),
    "a cloud machine's way to the map went by the name it is shown by",
  );
});

it("leads the builders' way to the first builder its node named, by that name", () => {
  const builder = (key: string, name: string, more: object = {}) => ({
    key: `builder:${key}`,
    kind: "builder",
    name,
    health: "good",
    says: "answers",
    side: [],
    ...more,
  });
  const builders = [
    builder("#1", "unnamed", { health: "bad", says: "isn't answering" }),
    builder("kite%E2%80%8B", "kite", { called: "kite\u200b" }),
    builder("heron", "heron"),
  ];
  // A machine of a builder's name is another thing, by its kind: a row, and no builder more.
  const machines = [machineTold("kestrel"), machineTold("heron")];
  const drawn = outline(systemTold(machines, { builders }), [ACROSS], NOW);
  assert.match(drawn, pattern(String.raw`data-id="machine:heron"`));
  assert.match(drawn, pattern(String.raw`>Builders</span>.*<span class="num">3</span>`));
  assert.match(
    drawn,
    pattern(String.raw`href="\.\./mycelium/#builder=kite%E2%80%8B" data-way="b"`),
    "the builders' way led by a nameless builder's shown name, or a named one's plain name",
  );
  assert.doesNotMatch(drawn, pattern(String.raw`#builder=unnamed`));
});

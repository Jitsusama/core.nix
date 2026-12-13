// Every word a record gave is drawn as words. The page writes its rows as
// markup, so a name anyone on the Wi-Fi chose, or a sentence net built round
// one, must be made safe wherever it is set: in an element, or in an
// attribute a pointer rests on. Here every word of every record is hostile
// at once, and each state of the outline is drawn from them.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline, type Shown } from "../draw.ts";
import { myceliumOf } from "../mycelium.ts";
import { idOf, LINE_IN } from "../outline.ts";
import { beforeEero, changed, IDS, reading, records, type Told } from "./house.ts";

/** Words that close an attribute and an element, open one of their own and end on an entity. */
const HOSTILE = '"><img src=x onerror=1><b>&amp;';
/** The same words made safe, as they must stand wherever they are drawn. */
const SAFE = "&quot;&gt;&lt;img src=x onerror=1&gt;&lt;b&gt;&amp;amp;";

/** The fields naming a record, a kind or another record, which net writes and no device chooses. */
const KEPT = new Set([
  "key",
  "kind",
  "id",
  "roles",
  "state",
  "medium",
  "concern",
  "device",
  "other",
  "through",
  "a",
  "b",
]);

/** `value` with every word in it hostile, whatever holds it. */
function hostile(value: unknown, field = ""): unknown {
  if (KEPT.has(field)) {
    // A link's ends name their devices, and say a radio or a port in words of their own.
    return (field === "a" || field === "b") && typeof value === "object" && value !== null
      ? Object.fromEntries(Object.entries(value).map(([name, each]) => [name, hostile(each, name)]))
      : value;
  }
  if (typeof value === "string") {
    return HOSTILE;
  }
  if (Array.isArray(value)) {
    return value.map((each) => hostile(each));
  }
  if (typeof value === "object" && value !== null) {
    return Object.fromEntries(
      Object.entries(value).map(([name, each]) => [name, hostile(each, name)]),
    );
  }
  return value;
}

/** The house with every word of every record hostile, a source's own name apart. */
function hostileHouse(these: readonly Told[] = records): readonly Told[] {
  return these.map((record) =>
    record.kind === "source"
      ? { ...record, reason: record["reason"] === null ? null : HOSTILE }
      : (hostile(record) as Told),
  );
}

/** The machine mycelium runs on, named as every device of the hostile house is. */
const MYCELIUM = myceliumOf(
  [{ key: "cell:ONE", name: "ONE", type: "session", machine: HOSTILE, standing: "needs-you" }],
  [{ key: "machine:one", name: HOSTILE }],
);

const SHUT: Shown = { path: [], query: "" };

function drawn(shown: Partial<Shown>, these: readonly Told[]): string {
  return outline(reading(these, MYCELIUM), { ...SHUT, ...shown });
}

/** Every state of the outline: at rest, each storey and each device in it open, the line in, a find. */
function everyState(these: readonly Told[]): string[] {
  const { house } = reading(these, MYCELIUM);
  const storeys = house.storeys.flatMap((storey) => {
    const id = idOf("storey", storey.point.id);
    return [[id], ...storey.devices.map((device) => [id, idOf("device", device.id)])];
  });
  return [
    drawn({}, these),
    ...storeys.map((path) => drawn({ path }, these)),
    drawn({ path: [LINE_IN] }, these),
    drawn({ query: "img" }, these),
    drawn({ query: "onerror=1><b" }, these),
    drawn({ query: "no device is named like this" }, these),
  ];
}

/** What stands of the hostile words wherever they are drawn, made safe or not. */
const DRAWN = /img src=x|onerror=1/u;

/**
 * What `markup` holds of the hostile words that isn't made safe: a tag of theirs, or any of
 * them left once each whole safe drawing is taken out, as where a quote, which ends an
 * attribute, was left as it came.
 */
function unsafe(markup: string): string[] {
  const without = markup.replaceAll(SAFE, "");
  // A find marks what it matched inside the words, each side of the mark made safe by itself.
  const pieces = without.replaceAll(/<\/?mark>/gu, "");
  const left = markup.replaceAll(/<\/?mark>/gu, "").replaceAll(SAFE, "");
  return [
    ...(pieces.includes("<img") ? ["an element of the record's own"] : []),
    ...(pieces.includes("<b>") ? ["a tag of the record's own"] : []),
    ...(pieces.includes("onerror=1>") ? ["the record's words, cut short of safe"] : []),
    ...(DRAWN.test(left) ? ["the record's words, made safe only in part"] : []),
  ];
}

it("with every word of every record hostile, each state of the outline draws them as words", () => {
  const house = hostileHouse();
  const states = everyState(house);
  assert.equal(states.length, 15, "the house's states weren't all drawn");
  for (const markup of states) {
    assert.deepEqual(unsafe(markup), [], markup);
    assert.ok(!markup.includes(HOSTILE), `the record's words stand as they came: ${markup}`);
  }
  const whole = states.join("");
  assert.ok(whole.split(SAFE).length > 100, "the hostile words were hardly drawn, proving little");
});

it("words safe but for their quote, which ends an attribute, are caught", () => {
  // The brackets made safe and the quote left is the one way out of an attribute, and holds
  // no tag for the other checks to see.
  const quoted = SAFE.replace("&quot;", '"');
  assert.deepEqual(unsafe(`<p class="kid worth" title="${quoted}">x</p>`), [
    "the record's words, made safe only in part",
  ]);
  assert.deepEqual(unsafe(`<p class="kid worth" title="${SAFE}">x</p>`), []);
});

it("a sentence of net's that a pointer rests on is safe in its attribute", () => {
  // net builds a concern's sentence round the device's own name, and the row says it whole
  // where the pointer rests: on the storey's gold words, on the device's and on its own row.
  const states = everyState(hostileHouse());
  const titles = states.flatMap((markup) =>
    [...markup.matchAll(/ title="(?<said>[^"]*)"/gu)].map((each) => each.groups?.["said"] ?? ""),
  );
  assert.ok(titles.length > 10, "no row said net's sentence where a pointer rests");
  for (const title of titles) {
    assert.ok(!(title.includes("<") || title.includes(">")), title);
  }
  // Every attribute the outline writes closes where it was meant to: none holds a tag's end.
  for (const markup of states) {
    const attributes = [...markup.matchAll(/ [a-z-]+="(?<value>[^"]*)"/gu)];
    const broken = attributes.filter((each) => (each.groups?.["value"] ?? "").includes(">"));
    assert.deepEqual(
      broken.map(([whole]) => whole),
      [],
    );
  }
});

it("what a silent source says of itself, and a modem's of its place, are words too", () => {
  const stopped = hostileHouse(
    changed("source:eero", (record) => ({ ...record, state: "unreachable", reason: "said" })),
  );
  const stale = drawn({}, stopped);
  assert.ok(stale.includes("The house is as eero last read it"), stale);
  assert.deepEqual(unsafe(stale), []);
  const unanswered = hostileHouse(
    changed("source:modem", (record) => ({ ...record, state: "unreachable", reason: "said" })),
  ).filter((record) => record.key !== "device:modem");
  const line = drawn({ path: [LINE_IN] }, unanswered);
  assert.ok(line.includes("no answer"), line);
  assert.deepEqual(unsafe(line), []);
  assert.ok(!(line.includes(HOSTILE) || stale.includes(HOSTILE)));
  // Before eero has written, its reason stands in the house's place, over the line in.
  const unhoused = drawn({}, hostileHouse(beforeEero()));
  assert.ok(
    unhoused.startsWith(`<p class="empty">eero isn't answering, so no device is drawn: ${SAFE}.`),
    unhoused,
  );
  assert.deepEqual(unsafe(unhoused), []);
  assert.ok(!unhoused.includes(HOSTILE), unhoused);
});

it("a name anyone on the Wi-Fi chose is drawn as words, never as markup", () => {
  const main = idOf("storey", IDS.main);
  for (const markup of [
    drawn({ path: [main, idOf("device", IDS.tv)] }, records),
    drawn({ query: "den" }, records),
    drawn({ query: "<b>" }, records),
  ]) {
    assert.ok(!markup.includes("<b>"), markup);
    assert.ok(markup.includes("&lt;b&gt;"), markup);
  }
});

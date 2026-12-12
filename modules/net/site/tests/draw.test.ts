// The outline as markup: the house's rows, each opened in place, a device's
// trace and facts, the line in, those at rest and what a find shows, with
// every name a record gave set as words.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline, type Shown } from "../draw.ts";
import { myceliumOf } from "../mycelium.ts";
import { AT_REST, idOf, LINE_IN, MORE_AT_REST } from "../outline.ts";
import { changed, IDS, NOW, reading, records, type Told } from "./house.ts";

const SHUT: Shown = { path: [], unfolded: new Set(), query: "" };
const UPSTAIRS = idOf("storey", IDS.upstairs);
const DAY = 86_400;

/** The machine kestrel as mycelium sees it, with two cells, one waiting on Joel. */
const MYCELIUM = myceliumOf(
  [
    { key: "cell:SKIFF1", name: "SKIFF1", type: "session", machine: "kestrel", standing: "moving" },
    {
      key: "cell:TERN01",
      name: "TERN01",
      type: "session",
      machine: "kestrel",
      standing: "needs-you",
    },
  ],
  [{ key: "machine:kestrel", name: "kestrel" }],
);

// What each case reads the markup by.
const ROW_ID = /data-id="(?<id>[^"]*)"/u;
const ROW_LINE = /<(?<tag>a|button) [^>]*class="(?:line|kid)"[^>]*>(?<cells>.*?)<\/\k<tag>>/u;
const ROW_CLASSES = /^(?<classes>[a-z -]*)"/u;
const ROW_LEVEL = /aria-level="(?<level>\d)"/u;
const LIT_STOREY = /class="node floor[^"]* lit[ "]/u;

function drawn(shown: Partial<Shown> = {}, these: readonly Told[] = records): string {
  return outline(reading(these, MYCELIUM), { ...SHUT, ...shown });
}

/** Each row `markup` draws, by its id: its markup up to the next row's. */
function rows(markup: string): Map<string, string> {
  const found = new Map<string, string>();
  for (const part of markup.split('<div class="node ').slice(1)) {
    const id = ROW_ID.exec(part)?.groups?.["id"] ?? "";
    found.set(id.replaceAll("&quot;", '"'), part);
  }
  return found;
}

/** The row named `id` in `markup`, which the case expects drawn. */
function row(markup: string, id: string): string {
  const found = rows(markup).get(id);
  assert.ok(found, `the outline drew no row ${id}`);
  return found;
}

/** The words `markup` draws, its marks and tags left out, a space where a tag stood. */
function words(markup: string): string {
  return markup
    .replaceAll(/<svg[\s\S]*?<\/svg>/gu, "")
    .replaceAll(/<[^>]*>/gu, " ")
    .replaceAll(/\s+/gu, " ")
    .trim();
}

/** What the row `part` says on its own line, the link or button pressed to open it. */
function said(part: string): string {
  const line = ROW_LINE.exec(part);
  assert.ok(line, `the row has no line of its own: ${part.slice(0, 80)}`);
  return words(line.groups?.["cells"] ?? "");
}

/** What the row `part` holds once open: the markup of its own block, to that block's end. */
function held(part: string): string {
  const from = part.indexOf('role="group">');
  assert.notEqual(from, -1, `the row holds nothing: ${part.slice(0, 80)}`);
  let depth = 1;
  for (const each of part.slice(from).matchAll(/<div\b|<\/div>/gu)) {
    depth += each[0] === "</div>" ? -1 : 1;
    if (depth === 0) {
      return part.slice(from, from + each.index);
    }
  }
  return part.slice(from);
}

/** The rows of `markup` that open nothing, each by its words: what is worth a look, a figure. */
function plainRows(markup: string): string[] {
  return [...markup.matchAll(/<p class="kid[^"]*"[^>]*>(?<cells>.*?)<\/p>/gu)].map((each) =>
    words(each.groups?.["cells"] ?? ""),
  );
}

/** A fact's pairs as the markup lists them. */
function pairs(markup: string): string[][] {
  return [...markup.matchAll(/<dt>(?<label>[^<]*)<\/dt><dd>(?<value>.*?)<\/dd>/gu)].map((each) => [
    each.groups?.["label"] ?? "",
    words(each.groups?.["value"] ?? ""),
  ]);
}

it("at rest the outline is the house: a storey a row, the line in, then those at rest", () => {
  const markup = drawn();
  assert.deepEqual(
    [...rows(markup).keys()],
    [UPSTAIRS, idOf("storey", IDS.main), idOf("storey", IDS.basement), LINE_IN, AT_REST],
  );
  assert.ok(!markup.includes('role="group"'), "a row was drawn open before anything opened it");
});

it("a storey's row is its drawing, its name, its few words and one figure", () => {
  const upstairs = row(drawn(), UPSTAIRS);
  assert.ok(upstairs.startsWith('floor wifi" role="treeitem"'), upstairs.slice(0, 60));
  assert.ok(upstairs.includes('aria-level="1" aria-expanded="false" aria-selected="false"'));
  assert.ok(upstairs.includes('<button type="button" class="line" tabindex="-1">'));
  assert.ok(upstairs.includes('<span class="name"><span translate="no">Upstairs</span></span>'));
  assert.ok(upstairs.includes('<span class="when">42.7 Mb/s now</span>'));
  assert.equal(said(upstairs), "Upstairs 3 devices \u00b7 its 2.4 GHz radio is busy 42.7 Mb/s now");
  // The top storey wears the roof and its diamond, and the basement lies under the ground.
  assert.ok(upstairs.includes("M1 3 40 -19 79 3") && upstairs.includes('class="worth"'));
  const basement = row(drawn(), idOf("storey", IDS.basement));
  assert.ok(basement.includes('class="earth"') && !basement.includes('class="worth"'));
  assert.ok(basement.startsWith('floor wire" role="treeitem"'));
});

it("what is worth a look is said in gold after its diamond, net's sentence a rest away", () => {
  const upstairs = row(drawn(), UPSTAIRS);
  assert.ok(
    upstairs.includes(
      '<span class="asks" title="Upstairs\' 2.4 GHz radio is busy 55% of the time. Hall printer has',
    ),
    upstairs,
  );
  assert.ok(upstairs.includes('<svg class="dia"'));
});

it("a storey opens in place to what is worth a look there, its devices and its facts", () => {
  const markup = drawn({ path: [UPSTAIRS] });
  const upstairs = row(markup, UPSTAIRS);
  assert.ok(upstairs.startsWith('floor wifi open deepest" role="treeitem"'), upstairs.slice(0, 60));
  assert.ok(upstairs.includes('aria-expanded="true"'));
  assert.ok(upstairs.includes('<div class="in" role="group"><p class="kid worth"'));
  assert.deepEqual([...rows(markup).keys()].slice(0, 4), [
    UPSTAIRS,
    idOf("device", IDS.printer),
    idOf("device", IDS.kestrel),
    idOf("device", IDS.display),
  ]);
  assert.deepEqual(plainRows(markup), ["2.4 GHz radio busy 55%"]);
  assert.deepEqual(pairs(markup), [
    ["reaches", "Main floor , by Wi-Fi on channel 36"],
    ["address", "192.168.4.3"],
  ]);
});

it("a device's row is its mark, its name, its band and one figure, and a link to its address", () => {
  const markup = drawn({ path: [UPSTAIRS] });
  const printer = row(markup, idOf("device", IDS.printer));
  assert.ok(printer.startsWith('device" role="treeitem"'));
  assert.ok(printer.includes('aria-level="2" aria-expanded="false"'));
  assert.ok(printer.includes('<a class="kid" href="#device=hall-printer" tabindex="-1">'));
  assert.equal(said(printer), "Hall printer 2.4 GHz \u00b7 faint, \u221278 dBm idle");
  assert.ok(printer.includes('<span class="asks" title="Hall printer has a weak signal'));
  assert.ok(!printer.includes('class="dia"'), "a device's own row wore the storey's diamond");
});

it("a device opened inside its storey shows its trace, its facts and its ways out", () => {
  const path = [UPSTAIRS, idOf("device", IDS.kestrel)];
  const markup = drawn({ path });
  const kestrel = row(markup, idOf("device", IDS.kestrel));
  assert.ok(kestrel.startsWith('device open deepest" role="treeitem"'));
  assert.ok(!row(markup, UPSTAIRS).startsWith("floor wifi lit open deepest"));
  const stops = [...kestrel.matchAll(/<li class="hop (?<join>[a-z]*)">(?<stop>.*?)<\/li>/gu)].map(
    (each) => [each.groups?.["join"], words(each.groups?.["stop"] ?? "")],
  );
  assert.deepEqual(stops, [
    ["wifi", "kestrel Wi-Fi, 5 GHz 866 Mb/s"],
    ["wifi", "Upstairs Wi-Fi"],
    ["wire", "Main floor wire 1 Gb/s"],
    ["wire", "Basement wire 1 Gb/s"],
    ["wire", "Modem cable 940 Mb/s"],
    ["", "Example ISP"],
  ]);
  assert.deepEqual(pairs(held(kestrel)), [
    ["signal", "\u221252 dBm, strong"],
    ["address", "192.168.4.61"],
    ["channel", "36"],
    ["heard", "a moment ago, by eero"],
    ["joined", "12 days ago"],
    ["in the mycelium", "2 cells, 1 waiting"],
  ]);
  assert.ok(
    kestrel.includes(
      '<p class="ways"><i>open in</i> <a href="../mycelium/#machine=kestrel" data-way="m">the mycelium map <kbd>m</kbd></a></p>',
    ),
    kestrel,
  );
});

it("a hop with no measured rate draws nothing where its rate would stand", () => {
  const kestrel = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.kestrel)] }),
    idOf("device", IDS.kestrel),
  );
  assert.ok(
    kestrel.includes(
      '<span class="what" translate="no">Upstairs</span><span class="says">Wi-Fi</span><span class="num"></span></li>',
    ),
    kestrel,
  );
});

it("the traced device's way lights each join it runs along", () => {
  const lit = (path: readonly string[]): string[] =>
    [...rows(drawn({ path })).values()]
      .filter((each) => each.startsWith("floor"))
      .map((each) => (ROW_CLASSES.exec(each)?.groups?.["classes"] ?? "").trim());
  assert.deepEqual(lit([UPSTAIRS, idOf("device", IDS.kestrel)]), [
    "floor wifi lit open",
    "floor wire lit",
    "floor wire lit",
    "floor line-in",
    "floor fold group",
  ]);
  assert.deepEqual(lit([idOf("storey", IDS.main), idOf("device", IDS.tern)]), [
    "floor wifi",
    "floor wire lit open",
    "floor wire lit",
    "floor line-in",
    "floor fold group",
  ]);
  assert.deepEqual(lit([UPSTAIRS])[0], "floor wifi open deepest", "an open storey lit a path");
});

it("a device heard with no known way out opens to no trace, and says so first", () => {
  const path = [idOf("storey", IDS.basement), idOf("device", IDS.wren)];
  const markup = drawn({ path });
  const wren = row(markup, idOf("device", IDS.wren));
  assert.ok(!wren.includes('class="trace"'), "a device with no way out was traced");
  assert.deepEqual(pairs(held(wren)), [
    ["way out", "not known"],
    ["signal", "\u221255 dBm, strong"],
    ["address", "192.168.4.63"],
    ["channel", "36"],
    ["heard", "a moment ago, by eero"],
  ]);
  assert.ok(!LIT_STOREY.test(markup), "a device with no way out lit a path through the house");
  assert.ok(!wren.includes('class="ways"'), "a device that is no machine was given a way out");
});

it("only the row open deepest shows its ways out", () => {
  const opened = drawn({ path: [UPSTAIRS, idOf("device", IDS.kestrel)] });
  assert.equal(opened.split('class="ways"').length - 1, 1);
});

it("the line in says its provider and what is worth a look, and opens to its channels", () => {
  const shut = row(drawn(), LINE_IN);
  assert.equal(
    said(shut),
    "The line in Example ISP \u00b7 one channel is losing data 50.2 Mb/s now",
  );
  assert.ok(shut.startsWith('floor line-in" role="treeitem"'));
  const line = row(drawn({ path: [LINE_IN] }), LINE_IN);
  const inside = held(line);
  assert.deepEqual(plainRows(inside), [
    "Channel 16, down data lost past mending, in 12 days 878",
    "Down 47.2 Mb/s",
    "Up 3.00 Mb/s",
    "Last tested 2 hours ago 940 \u2193 38 \u2191",
  ]);
  assert.ok(
    inside.includes(
      'role="img" aria-label="8 channels down, channel 16 losing data, 1 with no reading"',
    ),
  );
  assert.ok(inside.includes('role="img" aria-label="4 channels up, 1 with no reading"'));
  assert.ok(inside.includes('<span class="num" title="940 Mb/s down, 38.0 Mb/s up">'));
  assert.deepEqual(pairs(line), [
    ["the modem", "192.168.100.1 , on for 12 days"],
    ["the router", "by wire from its port wan, 1 Gb/s"],
    ["read", "a moment ago, from the modem's own pages"],
  ]);
});

it("the strip draws one bar a channel: the one losing data gold, one with no reading hollow", () => {
  const line = row(drawn({ path: [LINE_IN] }), LINE_IN);
  const [down, up] = [...line.matchAll(/<svg class="chan".*?<\/svg>/gu)].map(([strip]) =>
    [...strip.matchAll(/<rect class="(?<state>[a-z]*)"/gu)].map((each) => each.groups?.["state"]),
  );
  assert.deepEqual(down, ["ok", "ok", "ok", "bad", "ok", "none", "ok", "ok"]);
  assert.deepEqual(up, ["ok", "ok", "ok", "none"]);
});

it("the modem's page is a way out only where its address is one a browser opens", () => {
  assert.ok(!drawn({ path: [LINE_IN] }).includes('class="ways"'), "a masked address was linked");
  const reachable = changed("device:modem", (record) => ({
    ...record,
    modem: { ...(record["modem"] as object), address: "192.168.100.1" },
  }));
  assert.ok(
    drawn({ path: [LINE_IN] }, reachable).includes(
      '<a href="http://192.168.100.1/" data-way="o">the modem\'s page <kbd>o</kbd></a>',
    ),
  );
});

it("a house whose modem gave no channels still says when the line was last tested", () => {
  const bare = changed("device:modem", (record) => ({ ...record, modem: undefined }));
  const still = bare.map((record) => ({ ...record, speed: undefined }));
  const line = row(drawn({ path: [LINE_IN] }, still), LINE_IN);
  assert.ok(!line.includes('class="chan"'));
  assert.ok(line.includes("Last tested"));
});

it("those at rest are one row, and opened, rows at its own level, the last heard first", () => {
  const shut = drawn();
  assert.equal(said(row(shut, AT_REST)), "At rest 3 devices, the last heard 3 hours ago");
  assert.ok(row(shut, AT_REST).includes('aria-expanded="false"'));
  const opened = drawn({ unfolded: new Set([AT_REST]) });
  assert.ok(row(opened, AT_REST).startsWith('floor fold group open" role="treeitem"'));
  const resting = [...rows(opened).entries()].slice(5);
  assert.deepEqual(
    resting.map(([id, markup]) => [id, said(markup), ROW_LEVEL.exec(markup)?.groups?.["level"]]),
    [
      [idOf("device", IDS.gull), "gull last on Main floor 3h", "1"],
      [idOf("device", IDS.porch), "Porch light last on Basement 5h", "1"],
      [idOf("device", IDS.tablet), "Spare tablet", "1"],
    ],
  );
});

it("a device at rest opens to where and when it was last heard, with no trace", () => {
  const markup = drawn({ unfolded: new Set([AT_REST]), path: [idOf("device", IDS.gull)] });
  const gull = row(markup, idOf("device", IDS.gull));
  assert.ok(gull.startsWith('floor resting open deepest" role="treeitem"'));
  assert.ok(gull.includes('<a class="line" href="#device=gull" tabindex="-1">'));
  assert.ok(!gull.includes('class="trace"'));
  assert.deepEqual(pairs(held(gull)), [
    ["last on", "Main floor"],
    ["last heard", "3 hours ago"],
    ["address", "192.168.4.70"],
    ["joined", "40 days ago"],
  ]);
});

/** Ten more clients at rest, heard from ten days ago back, a day apart. */
const MORE: readonly Told[] = Array.from({ length: 10 }, (_unused, at) => ({
  key: `device:rest:${at}`,
  kind: "device",
  id: `rest:${at}`,
  name: `Lamp ${at}`,
  roles: ["client"],
  detail: { eero: { last_active: new Date((NOW - (at + 10) * DAY) * 1000).toISOString() } },
}));

it("past the first nine at rest, the rest stand behind a row of their own", () => {
  const crowd = [...records, ...MORE];
  const first = drawn({ unfolded: new Set([AT_REST]) }, crowd);
  assert.equal([...rows(first).keys()].length, 5 + 9 + 1);
  assert.equal(said(row(first, MORE_AT_REST)), "and 4 more, the longest away 19 days");
  const whole = drawn({ unfolded: new Set([AT_REST, MORE_AT_REST]) }, crowd);
  assert.equal([...rows(whole).keys()].length, 5 + 13);
  assert.ok(!rows(whole).has(MORE_AT_REST));
});

it("a find makes the outline the devices that match, wherever they are, and counts them", () => {
  const markup = drawn({ query: "print", path: [UPSTAIRS] });
  assert.deepEqual([...rows(markup).keys()], [idOf("device", IDS.printer)]);
  const printer = row(markup, idOf("device", IDS.printer));
  assert.ok(printer.startsWith('floor resting found" role="treeitem"'));
  assert.ok(!printer.includes("aria-expanded"), "a found row said it opens in place");
  assert.ok(printer.includes('<span class="name" translate="no">Hall <mark>print</mark>er</span>'));
  assert.equal(
    said(printer),
    "Hall print er Upstairs \u00b7 2.4 GHz \u00b7 faint, \u221278 dBm now",
  );
  assert.ok(markup.endsWith('<p class="fact more">1 of 10 devices</p>'));
});

it("a find shows a device at rest as at rest, and what it matched by when not its name", () => {
  const rested = row(drawn({ query: "gull" }), idOf("device", IDS.gull));
  assert.equal(said(rested), "gull at rest \u00b7 last on Main floor 3h");
  const byAddress = row(drawn({ query: "4.61" }), idOf("device", IDS.kestrel));
  assert.equal(said(byAddress), "kestrel Upstairs \u00b7 5 GHz \u00b7 192.168. 4.61 now");
  assert.ok(byAddress.includes("192.168.<mark>4.61</mark>"));
});

it("a find that matches nothing says so, the words it held set as words", () => {
  assert.equal(
    drawn({ query: "<i>x" }),
    '<p class="empty">No device is named like <span translate="no">&lt;i&gt;x</span>.</p>',
  );
});

it("a name anyone on the Wi-Fi chose is drawn as words, never as markup", () => {
  const main = idOf("storey", IDS.main);
  for (const markup of [
    drawn({ path: [main, idOf("device", IDS.tv)] }),
    drawn({ query: "den" }),
    drawn({ query: "<b>" }),
  ]) {
    assert.ok(!markup.includes("<b>"), markup);
    assert.ok(markup.includes("&lt;b&gt;"), markup);
  }
});

it("a house with no modem and no line read draws no line in, and one at rest by none no fold", () => {
  const bare = records.filter(
    (record) =>
      record.key !== "device:modem" && record.kind !== "internet" && record.kind !== "concern",
  );
  const heard = bare.filter(
    (record) => ![IDS.gull, IDS.porch, IDS.tablet].includes(record["id"] as never),
  );
  assert.deepEqual(
    [...rows(drawn({}, heard)).keys()],
    [UPSTAIRS, idOf("storey", IDS.main), idOf("storey", IDS.basement)],
  );
});

it("a house with no record draws nothing, which the page says in its own words", () => {
  assert.equal(drawn({}, []), "");
});

// The outline as markup: the house's rows, each opened in place, a device's
// trace and facts, and what a find shows. The line in, and what the outline
// says on the reads net tells only now and then, are line-drawn.test.ts's;
// that every word a record gave is set as words is markup.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { idOf, LINE_IN } from "../outline.ts";
import {
  drawn,
  held,
  LIT_STOREY,
  pairs,
  plainRows,
  ROW_CLASSES,
  row,
  rows,
  said,
  UPSTAIRS,
  words,
} from "./drawn.ts";
import { ago } from "../words.ts";
import { changed, IDS, NOW, records } from "./house.ts";

const DAY = 86_400;
const AWAY_LINE = /<p class="away">.*?<\/p>/u;

const MARK = /<svg[\s\S]*?<\/svg>/gu;
const TAG = /<[^>]*>/gu;

/** The line of consoles off the network `markup` draws, or nothing. */
function awayIn(markup: string): string {
  return AWAY_LINE.exec(markup)?.[0] ?? "";
}

/** The text `markup` holds as a reader, a copy or a find meets it: its tags read as nothing. */
function textOf(markup: string): string {
  return markup.replaceAll(MARK, "").replaceAll(TAG, "");
}

it("at rest the outline is the house: a storey a row, then the line in", () => {
  const markup = drawn();
  assert.deepEqual(
    [...rows(markup).keys()],
    [UPSTAIRS, idOf("storey", IDS.main), idOf("storey", IDS.basement), LINE_IN],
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
      '<span class="asks" title="Upstairs\' 2.4 GHz radio, on channel 6, is busy 55% of the time. Hall printer has',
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
    idOf("device", IDS.office),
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
    ["heard", "a moment ago , by eero"],
    ["joined", "12 days ago"],
    ["in the mycelium", "2 cells, 1 waiting"],
  ]);
  // Each age holds its moment, so the page tells it again in place.
  assert.ok(
    kestrel.includes(`<dd><span class="age" data-at="${NOW}">a moment ago</span>, by eero</dd>`),
    kestrel,
  );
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
  ]);
  assert.deepEqual(lit([idOf("storey", IDS.main), idOf("device", IDS.tern)]), [
    "floor wifi",
    "floor wire lit open",
    "floor wire lit",
    "floor line-in",
  ]);
  assert.deepEqual(lit([UPSTAIRS])[0], "floor wifi open deepest", "an open storey lit a path");
});

it("a device heard with no known way out opens to no trace, and says so first", () => {
  // Wren is heard now and eero names no node for it, so net gives it no link and no way out.
  const path = [idOf("storey", IDS.basement), idOf("device", IDS.wren)];
  const markup = drawn({ path });
  const wren = row(markup, idOf("device", IDS.wren));
  assert.equal(said(wren), "wren 5 GHz 800 kb/s");
  assert.ok(!wren.includes('class="trace"'), "a device with no way out was traced");
  assert.deepEqual(pairs(held(wren)), [
    ["way out", "not known"],
    ["address", "192.168.4.63"],
    ["heard", "a moment ago , by eero"],
    ["joined", "15 days ago"],
  ]);
  assert.ok(!LIT_STOREY.test(markup), "a device with no way out lit a path through the house");
  assert.ok(!wren.includes('class="ways"'), "a device that is no machine was given a way out");
});

it("a storey open over a device says no ways out of its own: the device's are the only", () => {
  const opened = drawn({ path: [UPSTAIRS, idOf("device", IDS.kestrel)] });
  assert.equal(opened.split('class="ways"').length - 1, 1);
  assert.ok(row(opened, idOf("device", IDS.kestrel)).includes('class="ways"'));
  assert.ok(!drawn({ path: [UPSTAIRS] }).includes('class="ways"'), "a storey had a way out");
});

it("a find makes the outline the devices that match, wherever they are, and counts them", () => {
  const markup = drawn({ query: "print", path: [UPSTAIRS] });
  assert.deepEqual([...rows(markup).keys()], [idOf("device", IDS.printer)]);
  const printer = row(markup, idOf("device", IDS.printer));
  assert.ok(printer.startsWith('floor found" role="treeitem"'));
  assert.ok(!printer.includes("aria-expanded"), "a found row said it opens in place");
  assert.ok(printer.includes('<span class="name" translate="no">Hall <mark>print</mark>er</span>'));
  assert.equal(
    said(printer),
    "Hall print er Upstairs \u00b7 2.4 GHz \u00b7 faint, \u221278 dBm now",
  );
  assert.ok(markup.endsWith('<p class="fact more">1 of 7 devices</p>'));
});

it("a find holding only spaces finds nothing: the outline is the house", () => {
  assert.equal(drawn({ query: "   ", path: [UPSTAIRS] }), drawn({ path: [UPSTAIRS] }));
});

it("a find shows what it matched by when that isn't the device's name", () => {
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

it("what a find matched is marked where it stands in the name, whatever lowering does", () => {
  // A dotted capital I lowers to two letters, which moved the mark a letter on.
  const named = changed(`device:${IDS.tv}`, (record) => ({ ...record, name: "\u0130stanbul TV" }));
  const tv = row(drawn({ query: "tv" }, named), idOf("device", IDS.tv));
  assert.ok(
    tv.includes('<span class="name" translate="no">\u0130stanbul <mark>TV</mark></span>'),
    tv,
  );
});

it("a console off is a quiet line under the storeys: its mark unlit, name, when last on", () => {
  const markup = drawn();
  const away = awayIn(markup);
  const lastOn = `last on ${ago(NOW - 2 * DAY, NOW)}`;
  assert.equal(words(away), `&lt;b&gt;Deck&lt;/b&gt; ${lastOn}`);
  assert.ok(away.includes('class="mk"'), `a console off wore no mark: ${away}`);
  assert.ok(!away.includes("lit"), `a console off wore a lit mark: ${away}`);
  for (const worth of ['class="asks"', 'class="dia"']) {
    assert.ok(!away.includes(worth), `a console off was drawn worth a look: ${away}`);
  }
  // Its time is an age the page tells again each minute in place, not words that stand.
  const aged = `<span class="age" data-at="${NOW - 2 * DAY}">`;
  assert.ok(away.includes(aged), `a console off's last on isn't told again: ${away}`);
  const [above = "", below = ""] = markup.split(away);
  assert.deepEqual(
    [[...rows(above).keys()], [...rows(below).keys()]],
    [[UPSTAIRS, idOf("storey", IDS.main), idOf("storey", IDS.basement)], [LINE_IN]],
    "the consoles off aren't one line between the storeys and the line in",
  );
  const timeless = changed(`away:${IDS.deck}`, (record) => ({ ...record, since: null }));
  assert.equal(words(awayIn(drawn({}, timeless))), "&lt;b&gt;Deck&lt;/b&gt;");
  const none = records.filter((record) => record.kind !== "away");
  assert.equal(awayIn(drawn({}, none)), "", "a line was drawn for no console off");
});

it("the line of consoles off reads apart, name from when and console from console", () => {
  const deck = records.find((record) => record.key === `away:${IDS.deck}`);
  assert.ok(deck !== undefined, "the house holds no console off");
  const other = { ...deck, key: "away:mac:51", id: "mac:51", name: "Switch", since: NOW - DAY };
  const away = awayIn(drawn({}, [...records, other]));
  const deckOn = `&lt;b&gt;Deck&lt;/b&gt; last on ${ago(NOW - 2 * DAY, NOW)}`;
  assert.equal(
    textOf(away),
    `Switch last on ${ago(NOW - DAY, NOW)} ${deckOn}`,
    "the line of consoles off read run together",
  );
});

it("a house with no modem and no line read draws no line in", () => {
  const bare = records.filter(
    (record) =>
      record.key !== "device:modem" && record.kind !== "internet" && record.kind !== "concern",
  );
  assert.deepEqual(
    [...rows(drawn({}, bare)).keys()],
    [UPSTAIRS, idOf("storey", IDS.main), idOf("storey", IDS.basement)],
  );
});

it("a house with no record draws nothing, which the page says in its own words", () => {
  assert.equal(drawn({}, []), "");
});

// The line in as markup, and what the outline says on the reads net tells
// only now and then: the modem's channels as strips, its page as a way
// out, a read where eero counted no speed, eero not answering, and the
// modem's pages not answering.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { idOf, LINE_IN } from "../outline.ts";
import { drawn, held, pairs, plainRows, row, rows, said, UPSTAIRS, words } from "./drawn.ts";
import { beforeEero, changed, IDS, NOW, records, silent, uncounted } from "./house.ts";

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
  assert.ok(inside.includes('role="img" aria-label="8 channels down, channel 16 losing data"'));
  assert.ok(inside.includes('role="img" aria-label="4 channels up"'));
  assert.ok(inside.includes('<span class="num" title="940 Mb/s down, 38.0 Mb/s up">'));
  assert.deepEqual(pairs(line), [
    ["the modem", "192.168.100.1 , on for 12 days"],
    ["the router", "by wire from its port 1, 1 Gb/s"],
    ["read", "a moment ago , from the modem's own pages"],
  ]);
});

/** Each strip `markup` draws, a bar by how it is drawn and how wide. */
function strips(markup: string): (readonly [string | undefined, string | undefined])[][] {
  return [...markup.matchAll(/<svg class="chan".*?<\/svg>/gu)].map(([strip]) =>
    [...strip.matchAll(/<rect class="(?<state>[a-z]*)"[^>]* width="(?<wide>[\d.]+)"/gu)].map(
      (each) => [each.groups?.["state"], each.groups?.["wide"]] as const,
    ),
  );
}

it("the strip draws a bar a channel in use: the one losing data gold, a wide one wider", () => {
  const [down, up] = strips(row(drawn({ path: [LINE_IN] }), LINE_IN));
  assert.deepEqual(
    down?.map(([state]) => state),
    ["ok", "ok", "ok", "bad", "ok", "ok", "ok", "ok"],
  );
  // The wide channel down, told with no number, stands last and twice as wide.
  assert.deepEqual(
    down?.map(([, wide]) => wide),
    ["2.6", "2.6", "2.6", "2.6", "2.6", "2.6", "2.6", "6.6"],
  );
  // The modem tells six channels up and has two switched off: four bars, none hollow.
  assert.deepEqual(up, [
    ["ok", "2.6"],
    ["ok", "2.6"],
    ["ok", "2.6"],
    ["ok", "2.6"],
  ]);
});

it("a channel in use that the modem gave no reading for is drawn hollow, and said", () => {
  const unread = changed("device:modem", (record) => {
    const modem = record["modem"] as { downstream: object[] };
    const [first, ...rest] = modem.downstream;
    return { ...record, modem: { ...modem, downstream: [{ ...first, snr_db: null }, ...rest] } };
  });
  const line = row(drawn({ path: [LINE_IN] }, unread), LINE_IN);
  assert.equal(strips(line)[0]?.[0]?.[0], "none");
  assert.ok(
    line.includes('aria-label="8 channels down, channel 16 losing data, 1 with no reading"'),
  );
});

it("the modem's page is a way out at the address net read its pages at, whatever they say", () => {
  // The house's modem says its place on its provider's network, 100.64.0.98/20, which no
  // browser in the house opens: the way out is to where its pages answer.
  const way = '<a href="http://192.168.100.1/" data-way="o">the modem\'s page <kbd>o</kbd></a>';
  assert.ok(drawn({ path: [LINE_IN] }).includes(way), "the modem's page wasn't offered");
  // A modem that says a bare address there, or a whole one, is offered the same way out.
  for (const address of ["100.64.0.98", "https://modem.example/sign-in", null]) {
    const saying = changed("device:modem", (record) => ({
      ...record,
      modem: { ...(record["modem"] as object), address },
    }));
    const line = row(drawn({ path: [LINE_IN] }, saying), LINE_IN);
    assert.ok(line.includes(way), `a modem saying ${address} of itself was linked elsewhere`);
    assert.equal(line.split("<a ").length - 1, 1, "the line in offered a second way out");
  }
  // One net tells no address for in the house is offered none.
  const nowhere = changed("device:modem", (record) => ({ ...record, addresses: [] }));
  assert.ok(!drawn({ path: [LINE_IN] }, nowhere).includes('class="ways"'));
});

it("a modem read by a source named like something every object has is said read by it", () => {
  // net names the source itself, so this is a net saying something false, which still draws.
  const odd = changed("device:modem", (record) => ({ ...record, source: "constructor" }));
  const line = row(drawn({ path: [LINE_IN] }, odd), LINE_IN);
  assert.deepEqual(pairs(line).at(-1), ["read", "a moment ago , from constructor"]);
});

it("a house whose modem gave no channels still says when the line was last tested", () => {
  const bare = changed("device:modem", (record) => ({ ...record, modem: undefined }));
  const still = bare.map((record) => ({ ...record, speed: undefined }));
  const line = row(drawn({ path: [LINE_IN] }, still), LINE_IN);
  assert.ok(!line.includes('class="chan"'));
  assert.ok(line.includes("Last tested"));
});

it("on a read where eero counted no speed, no row says idle: the line in alone says so", () => {
  const markup = drawn({ path: [UPSTAIRS] }, uncounted());
  assert.ok(!markup.includes("idle"), "a device eero counted nothing of was said to be idle");
  assert.equal(said(row(markup, UPSTAIRS)), "Upstairs 3 devices \u00b7 its 2.4 GHz radio is busy");
  assert.equal(
    said(row(markup, idOf("device", IDS.printer))),
    "Hall printer 2.4 GHz \u00b7 faint, \u221278 dBm",
  );
  assert.equal(
    said(row(markup, LINE_IN)),
    "The line in Example ISP \u00b7 one channel is losing data not counted",
  );
  const line = held(row(drawn({ path: [LINE_IN] }, uncounted()), LINE_IN));
  assert.deepEqual(plainRows(line).slice(1, 3), ["Down", "Up"]);
});

it("while eero isn't answering, one line under the house says from when, and why", () => {
  const why =
    "eero's record stopped being written at its last read; see systemctl --user status eero-daemon";
  const markup = drawn({}, silent("eero", why));
  const stale = `<p class="fact more">The house is as eero last read it, <span class="age" data-at="${NOW - 900}">15 minutes ago</span>: eero's record stopped being written at its last read; see systemctl --user status eero-daemon.</p>`;
  assert.equal(markup.split(stale).length - 1, 1, markup);
  // It stands last, under the house it speaks of, and no figure is said as now.
  assert.ok(markup.endsWith(stale), "it stood elsewhere than under the house");
  assert.equal(
    said(row(markup, UPSTAIRS)),
    "Upstairs 3 devices \u00b7 its 2.4 GHz radio is busy 42.7 Mb/s",
  );
  assert.ok(!words(markup).includes(" now"), "a figure eero last counted was said as now");
  assert.ok(
    !drawn().includes('class="fact more"'),
    "an answering eero's house was said to be stale",
  );
  // A device found is as eero last read it too, so it isn't said to be heard now.
  const found = row(drawn({ query: "print" }, silent("eero", why)), idOf("device", IDS.printer));
  assert.equal(said(found), "Hall print er Upstairs \u00b7 2.4 GHz \u00b7 faint, \u221278 dBm");
});

it("while the modem's pages don't answer, the line in says so, for how long and why", () => {
  // net tells no modem then, and nothing it last said of the line.
  const unanswered = silent("modem", "its system page didn't answer").filter(
    (record) => record.key !== "device:modem" && !record.key.startsWith("concern:lost"),
  );
  assert.equal(
    said(row(drawn({}, unanswered), LINE_IN)),
    "The line in Example ISP \u00b7 the modem isn't answering 50.2 Mb/s now",
  );
  const line = row(drawn({ path: [LINE_IN] }, unanswered), LINE_IN);
  assert.ok(!line.includes('class="chan"'), "channels were drawn for a modem net didn't read");
  assert.deepEqual(pairs(held(line)), [
    ["the modem", "no answer for 15 minutes : its system page didn't answer"],
  ]);
  assert.ok(line.includes(`<span class="age" data-at="${NOW - 900}" data-for>15 minutes</span>`));
  assert.ok(!line.includes('class="ways"'), "the page of a modem that isn't answering was offered");
  // Its trace still ends on the modem and the provider, by the router's cable.
  const kestrel = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.kestrel)] }, unanswered),
    idOf("device", IDS.kestrel),
  );
  assert.ok(kestrel.includes('<span class="what" translate="no">Modem</span>'), kestrel);
  assert.ok(kestrel.includes('<span class="what" translate="no">Example ISP</span>'), kestrel);
});

it("in the round before eero has written, the house's place says why, over the line in", () => {
  // net tells the modem and the switch alone then, and no storey to draw either on.
  const markup = drawn({}, beforeEero());
  const why =
    "<p class=\"empty\">eero isn't answering, so no device is drawn: eero hasn't written what it read; see systemctl --user status eero-daemon.</p>";
  assert.ok(markup.startsWith(why), markup.slice(0, 240));
  assert.equal(markup.split('class="empty"').length - 1, 1, "it was said more than once");
  assert.deepEqual([...rows(markup).keys()], [LINE_IN]);
  assert.equal(
    said(row(markup, LINE_IN)),
    "The line in the modem \u00b7 one channel is losing data",
  );
  assert.ok(
    !markup.includes('class="fact more"'),
    "a house eero never told was said to be as eero last read it",
  );
  // A house eero told says nothing in its place, answering or not.
  assert.ok(!drawn().includes('class="empty"'));
  assert.ok(!drawn({}, silent("eero", "timed out")).includes('class="empty"'));
});

it("while the page isn't live no figure is said as now, on a row of the house or one found", () => {
  // While net is stopped or the sites' server gone the records stand as they last were,
  // eero's source still saying it answers: what was counted then isn't now's.
  const stopped = drawn({}, records, false);
  assert.ok(!words(stopped).includes(" now"), "a figure read before the feed stopped said now");
  assert.equal(
    said(row(stopped, UPSTAIRS)),
    "Upstairs 3 devices \u00b7 its 2.4 GHz radio is busy 42.7 Mb/s",
  );
  assert.equal(
    said(row(stopped, LINE_IN)),
    "The line in Example ISP \u00b7 one channel is losing data 50.2 Mb/s",
  );
  const found = row(drawn({ query: "print" }, records, false), idOf("device", IDS.printer));
  assert.equal(said(found), "Hall print er Upstairs \u00b7 2.4 GHz \u00b7 faint, \u221278 dBm");
  // Live, each says now.
  const live = row(drawn({ query: "print" }), idOf("device", IDS.printer));
  assert.equal(said(live), "Hall print er Upstairs \u00b7 2.4 GHz \u00b7 faint, \u221278 dBm now");
});

it("while the modem's pages don't answer, the router's storey still says it reaches the modem", () => {
  const basement = idOf("storey", IDS.basement);
  // A storey's facts stand after its devices, and with it alone open they are the only ones.
  const reaches = (these = records): string[] | undefined =>
    pairs(drawn({ path: [basement] }, these)).find(([label]) => label === "reaches");
  assert.deepEqual(reaches(), ["reaches", "the modem , by wire"]);
  // net tells no modem then, and the router's cable still names it.
  const unanswered = silent("modem", "its system page didn't answer").filter(
    (record) => record.key !== "device:modem" && !record.key.startsWith("concern:lost"),
  );
  assert.deepEqual(reaches(unanswered), ["reaches", "the modem , by wire"]);
});

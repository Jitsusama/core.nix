// The outline's markup as the kit's walk reads it: a row a device, opened in
// place to its controls, facts and way to the network, a control to its
// values, each carrying the line a press copies; every word of a record
// drawn as words; and why there is no row where the house holds none.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Record } from "../../../local-sites/kit/records.ts";
import { opens, outline, UNTOLD, unlinedSaid } from "../draw.ts";
import { dial, screen } from "../marks.ts";
import {
  CONSOLES,
  DECK,
  DEN,
  HALL,
  house,
  LIVING,
  mended,
  NOW,
  played,
  RECORDS,
  renamed,
  SWITCH,
} from "./house.ts";

// A value's id as the outline writes it, the mode the thermostat is in, the TV's standby, and
// the dial's lit run.
const ID = /data-id="(?<id>[^"]*)"/gu;
const STANDING = /data-id="mac:02:00:00:00:00:0d mode heat"[^>]*>/u;
const STANDBY = /data-id="mac:02:00:00:00:00:90 power standby".*?<\/div>/u;
const DOTS = /<div class="[^"]*"[^>]*data-id="mac:02:00:00:00:00:90 apps \.\.".*?<\/div>/u;
const RUN = /<path class="run [a-z]+" d="(?<d>[^"]*)"/u;
// A row's opening, with the classes it was drawn with.
const OPENING = /<div class="(?<classes>[^"]*)"[^>]*data-id="(?<id>[^"]*)"/gu;
// What a press on an app net can't name says.
const UNNAMED_SAID = "Net can't name that app in a line, as its id isn't one net takes.";
// Words a device might choose that are markup, in both quotes.
const HOSTILE = `<b>"x'</b>`;

/** Say that `html` holds `part` word for word. */
function holds(html: string, part: string): void {
  assert.ok(html.includes(part), `${part} isn't drawn in ${html}`);
}

/** How many times `html` holds `part`. */
function count(html: string, part: string): number {
  return html.split(part).length - 1;
}

/** The outline drawn from the made-up house, opened along `path`. */
function drawn(path: readonly string[] = [], read = house()): string {
  return outline({ house: read, now: NOW, shown: { path } });
}

/** What a press on the row `id` in `html` says, read from the classes it was drawn with. */
function pressed(html: string, id: string): string {
  const opening = [...html.matchAll(OPENING)].find((each) => each.groups?.["id"] === id);
  assert.ok(opening !== undefined, `${id} isn't drawn in ${html}`);
  const classes = (opening.groups?.["classes"] ?? "").split(" ");
  return unlinedSaid({ contains: (token) => classes.includes(token) });
}

/** Each value in `html` the outline names by its data-id. */
function ids(html: string): readonly string[] {
  return [...html.matchAll(ID)].map((each) => each.groups?.["id"] ?? "");
}

it("draws a row for each device in the house and nothing open at rest", () => {
  const html = drawn();
  assert.deepEqual(ids(html), [HALL, LIVING]);
  assert.equal(count(html, 'aria-expanded="false"'), 2);
  assert.ok(!html.includes('role="group"'));
  assert.ok(!html.includes(DEN), "an eero is the network's, not the house's");
});

it("opens a device in place to its controls, its facts and its entry on the network", () => {
  const html = drawn([HALL]);
  assert.deepEqual(ids(html), [HALL, `${HALL} mode`, `${HALL} heat`, `${HALL} cool`, LIVING]);
  holds(html, 'class="node place thermostat heating open deepest"');
  holds(html, "<dt>Humidity</dt><dd>47\u00a0%</dd>");
  holds(html, "<dt>Kitchen</dt><dd>22.4\u00a0\u00b0C, someone there</dd>");
  // When it was read its row says, once.
  holds(html, "<dt>Read</dt><dd>from the thermostat itself</dd>");
  holds(html, 'class="node control"');
  holds(html, 'href="../network/#device=hall" data-way="n"');
});

it("opens a control to its values, each with the line that sets it shown and carried", () => {
  const html = drawn([HALL, `${HALL} mode`]);
  holds(
    html,
    'data-id="mac:02:00:00:00:00:0d mode cool" aria-level="3" data-line="home devices Hall mode cool"',
  );
  holds(html, '<code class="code" translate="no">home devices Hall mode cool</code>');
  assert.match(html, STANDING);
  const standing = STANDING.exec(html)?.[0] ?? "";
  assert.ok(!standing.includes("data-line"), "the mode it's in sets nothing");
  holds(html, 'role="img" aria-label="where it stands"');
});

it("says where a control stands once: on its own line shut, by the value marked open", () => {
  const standing = '<span class="says"><span translate="no">22.0\u00a0\u00b0C</span></span>';
  holds(drawn([HALL]), standing);
  const html = drawn([HALL, `${HALL} heat`]);
  assert.ok(!html.includes(standing), "the open set point said where it stands twice");
  holds(html, '<span class="what"><span translate="no">22.0\u00a0\u00b0C</span></span>');
});

it("says where an open control stands on its own line when no value offered is it", () => {
  const read = house(mended(HALL, "thermostat", { target_c: 22.3 }));
  const html = drawn([HALL, `${HALL} heat`], read);
  holds(html, '<span class="says"><span translate="no">22.3\u00a0\u00b0C</span></span>');
  assert.ok(!html.includes('class="node value chosen'), "a value off where it stands was marked");
});

it("counts a TV's apps once, on its Apps control", () => {
  const html = drawn([LIVING]);
  assert.equal(count(html, "3 it has"), 1);
  assert.ok(!html.includes("<dt>Apps</dt>"));
});

it("carries a line with quotes in it whole, made safe in its attribute", () => {
  const read = house(renamed(LIVING, "Joel's TV"));
  const html = drawn([LIVING, `${LIVING} remote`], read);
  assert.ok(html.includes("data-line=\"home devices 'Joel'\\''s TV' press mute\""), html);
});

it("draws every word a device chose as words", () => {
  const read = house(renamed(LIVING, '<img src=x onerror="alert(1)">'));
  const html = drawn([LIVING, `${LIVING} power`], read);
  assert.ok(!html.includes("<img"));
  holds(html, "&lt;img src=x onerror=&quot;alert(1)&quot;&gt;");
});

// Every string a record carries that the page draws, hostile at once, in every state it opens.
it("draws every word of every record as words, in every control opened", () => {
  const thermostat = mended(HALL, "thermostat", {
    mode: HOSTILE,
    running: HOSTILE,
    sensors: [{ name: HOSTILE, temperature_c: 20, occupied: true }],
  });
  const on = (record: Record): Record => ({
    ...record,
    addresses: [HOSTILE],
    television: {
      ...(record["television"] as object),
      app: { id: HOSTILE, name: HOSTILE },
      apps: [
        { id: HOSTILE, name: HOSTILE },
        { id: "2", name: HOSTILE.repeat(2) },
      ],
    },
  });
  const both = thermostat.map((each) => (each.key === `device:${LIVING}` ? on(each) : each));
  const lit = { ...CONSOLES[0], name: HOSTILE, model: HOSTILE, addresses: [HOSTILE] };
  const gone = { key: `away:${HOSTILE}`, kind: "away", id: HOSTILE, name: HOSTILE, since: NOW };
  const read = house([...renamed(HALL, HOSTILE, both), lit as Record], [gone]);
  const odd = house(mended(LIVING, "television", { power: HOSTILE }));
  const shown = [
    drawn([HALL, `${HALL} mode`], read),
    drawn([HALL, `${HALL} heat`], read),
    drawn([LIVING, `${LIVING} apps`], read),
    drawn([LIVING, `${LIVING} remote`], read),
    drawn([LIVING, `${LIVING} power`], odd),
    drawn([SWITCH], read),
    drawn([HOSTILE], read),
  ];
  for (const html of shown) {
    assert.ok(!html.includes("<b>"), html);
  }
  holds(shown[2] ?? "", "&lt;b&gt;&quot;x'&lt;/b&gt;");
  holds(shown[5] ?? "", '<dt>Model</dt><dd><span translate="no">&lt;b&gt;&quot;x\'&lt;/b&gt;');
  holds(shown[6] ?? "", 'data-id="&lt;b&gt;&quot;x\'&lt;/b&gt;"');
});

// A TV that doesn't say it's on may be on or not, so no line is sure to put it in standby.
it("says a silent TV's standby is out of reach, not where it stands, and no reading of it", () => {
  const silent = house(mended(LIVING, "television", { answering: false }));
  const html = drawn([LIVING, `${LIVING} power`], silent);
  const standby = STANDBY.exec(html)?.[0] ?? "";
  assert.match(html, STANDBY);
  assert.ok(standby.includes("no line is sure to reach it now"), standby);
  assert.ok(!standby.includes("where it stands"), standby);
  assert.ok(!html.includes("<dt>Read</dt>"), "eero's moment was said as the TV's reading");
});

it("says in the outline's place that net hasn't told the house", () => {
  assert.ok(UNTOLD.startsWith('<p class="empty">net hasn\'t told this page the house yet'));
});

it("says why there is no row where the house holds no device net asks itself", () => {
  const html = drawn([], house(RECORDS.filter((each) => each.key === `device:${DEN}`)));
  assert.ok(
    html.startsWith(
      '<p class="empty">No thermostat, TV, printer or lock in the house has answered net yet',
    ),
  );
});

it("lights the dial's arc from the house to where it heads only while it runs", () => {
  const heating = dial({ doing: "heating", temperatureC: 20, points: [22] });
  holds(heating, 'class="run heating"');
  assert.equal(count(heating, 'class="tick"'), 1);
  const idle = dial({ doing: "idle", temperatureC: 22, points: [20, 25] });
  assert.ok(!idle.includes('class="run'));
  assert.equal(count(idle, 'class="tick"'), 2);
  const unread = dial({ doing: "silent", temperatureC: undefined, points: [] });
  assert.ok(!unread.includes("circle"), "no dot where no temperature was read");
});

// A thermostat runs on a little past its point, and in auto the next point up is cooling's.
it("heads an auto thermostat's arc for its own end, run on past it or not", () => {
  const run = (drawing: string) => RUN.exec(drawing)?.groups?.["d"];
  const heating = dial({ doing: "heating", temperatureC: 20.2, points: [20, 25] });
  assert.match(heating, RUN);
  assert.equal(run(heating), run(dial({ doing: "heating", temperatureC: 20.2, points: [20] })));
  const cooling = dial({ doing: "cooling", temperatureC: 24.8, points: [20, 25] });
  assert.match(cooling, RUN);
  assert.equal(run(cooling), run(dial({ doing: "cooling", temperatureC: 24.8, points: [25] })));
  assert.notEqual(run(heating), run(dial({ doing: "heating", temperatureC: 20.2, points: [25] })));
});

// The thermostat's last ask is exactly two minutes old in the made-up house, the TV's a minute.
it("says a row's age once its reading is two minutes old, and none under", () => {
  const html = drawn();
  holds(html, '<span class="age" data-at="1699999880" data-aged>2 minutes ago</span>');
  holds(html, '<span class="age" data-at="1699999940" data-aged></span>');
  assert.equal(count(html, "2 minutes ago"), 1, "the fresh TV took the thermostat's age");
});

it("draws a game console as its pad, its name, one light word and how old eero's word is", () => {
  const html = drawn([], played());
  assert.deepEqual(ids(html), [HALL, LIVING, SWITCH, DECK]);
  holds(html, 'class="node place console on"');
  holds(html, 'class="node place console away"');
  holds(html, 'class="drawing pad on"');
  holds(html, 'class="drawing pad away"');
  // The name is all that tells two consoles apart, on or away.
  holds(html, '<span class="name"><span translate="no">Switch</span></span>');
  holds(html, '<span class="name"><span translate="no">Steam Deck</span></span>');
  holds(html, '<span class="says">away</span><span class="when"></span>');
  // The console and the TV, in eero's read of a minute ago, are fresh, as a live page is unless
  // it says otherwise.
  const fresh =
    '<span class="when"><span class="age" data-at="1699999940" data-aged></span></span>';
  holds(html, `<span class="says">on</span>${fresh}`);
  holds(html, `<span class="says">on · Netflix</span>${fresh}`);
  assert.ok(!html.includes("Last on"), "when it was last on is said only once it's opened");
  // net gives every device of one eero read that read's time, so the console's age grows only
  // as the whole read does.
  const stale = [...RECORDS, ...CONSOLES].map((record) => ({ ...record, read_at: 1_699_999_700 }));
  holds(
    drawn([], house(stale)),
    '<span class="says">on</span><span class="when"><span class="age" data-at="1699999700" data-aged>5 minutes ago',
  );
});

it("opens a console on to its model, address, who read it and way, one away to its last on", () => {
  const on = drawn([SWITCH], played());
  holds(on, '<dt>Model</dt><dd><span translate="no">Switch OLED</span></dd>');
  holds(on, '<dt>Address</dt><dd><code class="code" translate="no">10.0.0.47</code></dd>');
  holds(on, "<dt>Read</dt><dd>from eero</dd>");
  holds(on, '<a href="../network/#device=switch" data-way="n">');
  assert.ok(!on.includes('class="node control"'), "a console offered a control");
  // A place away handed a model and an address, which the house never gives one, to show the
  // drawing's own rule leaves them out.
  const read = played();
  const deck = read.places.find((each) => each.id === DECK);
  assert.ok(deck !== undefined, "the console away wasn't a place");
  const is = { ...deck.is, model: "Steam Deck", readAt: 1_699_999_700 };
  const held = { ...deck, addresses: ["10.0.0.48"], is };
  const places = read.places.map((each) => (each.id === DECK ? held : each));
  const away = drawn([DECK], { ...read, places });
  holds(away, '<dt>Last on</dt><dd><span class="age" data-at="1699989200">3 hours ago</span>');
  assert.ok(!away.includes("10.0.0.48"), "a console away gave an address");
  assert.ok(!away.includes("<dt>Model</dt>"), "a console away gave a model");
  assert.ok(!away.includes("<dt>Read</dt>"), "a console away said eero read it on");
  assert.ok(!away.includes('data-way="n"'), "a console away led to an entry it has none of");
});

// net gives a device no read_at where eero's record holds no time it can parse
// (src/sources/eero.rs), so a console on says on with no age, and no reading of it.
it("says a console on unread by any moment is on, with no age and no reading", () => {
  const unread = CONSOLES.map((record) => ({ ...record, read_at: null }));
  const read = house([...RECORDS, ...unread]);
  holds(drawn([], read), '<span class="says">on</span><span class="when"></span>');
  const opened = drawn([SWITCH], read);
  holds(opened, '<dt>Model</dt><dd><span translate="no">Switch OLED</span></dd>');
  assert.ok(!opened.includes("<dt>Read</dt>"), "eero was said to have read it at no moment");
});

// net gives a console away no time where eero's last_active won't parse.
it("offers no opening on a console away never seen on, as it holds nothing", () => {
  const never = house(RECORDS, [{ key: `away:${DECK}`, kind: "away", id: DECK, name: "Deck" }]);
  for (const path of [[], [DECK]]) {
    const row = drawn(path, never).split(`data-id="${DECK}"`)[1] ?? "";
    assert.ok(row !== "", "the console away wasn't drawn");
    assert.ok(!row.includes("aria-expanded"), `it offered to open on ${path.join()}: ${row}`);
    assert.ok(!row.includes('role="group"'), `it opened to nothing on ${path.join()}: ${row}`);
  }
  // A press or an address asks the same rule before opening a device, so neither opens it.
  const holding = never.places.filter((each) => opens(never, each, NOW)).map((each) => each.id);
  assert.deepEqual(
    holding,
    never.places.map((each) => each.id).filter((id) => id !== DECK),
    "what opens isn't every device but the console never seen on",
  );
});

// An id net won't take stays so, so the row says why it has no line, never that a wait mends
// it or that nothing is left to do, and still marks the app on screen.
it("says net can't name an app on screen whose id it wouldn't take, still marked", () => {
  const read = house(
    mended(LIVING, "television", {
      app: { id: "..", name: "Dots" },
      apps: [
        { id: "111299001912", name: "YouTube" },
        { id: "..", name: "Dots" },
      ],
    }),
  );
  const html = drawn([LIVING, `${LIVING} apps`], read);
  const row = DOTS.exec(html)?.[0] ?? "";
  assert.match(html, DOTS);
  holds(row, 'class="node value chosen unnamed"');
  holds(row, '<span class="says">net can\'t name it in a line</span>');
  holds(row, 'aria-label="where it stands"');
  assert.ok(!row.includes("data-line"), "an app net wouldn't take gave a line");
  assert.ok(!row.includes("no line is sure to reach it now"), "it said a wait would mend it");
  holds(html, "apps open YouTube");
});

// The page reads a press's reason back from the row's classes, so each reason is held here from
// the drawing itself; an app net can't name says so whether it's on screen or not.
it("says on a press why a value has no line, as its row was drawn to say", () => {
  const odd = house(
    mended(LIVING, "television", {
      app: { id: "..", name: "Dots" },
      apps: [
        { id: "..", name: "Dots" },
        { id: "../apps", name: "Odd" },
      ],
    }),
  );
  const html = drawn([LIVING, `${LIVING} apps`], odd);
  assert.equal(pressed(html, `${LIVING} apps ..`), UNNAMED_SAID, "of the app on screen");
  assert.equal(pressed(html, `${LIVING} apps ../apps`), UNNAMED_SAID, "of an app off screen");
  const away = html.split(`data-id="${LIVING} apps ../apps"`)[1]?.split("</div>")[0] ?? "";
  holds(away, '<span class="says">net can\'t name it in a line</span>');
  const mode = drawn([HALL, `${HALL} mode`]);
  assert.equal(pressed(mode, `${HALL} mode heat`), "It stands there already.");
  const silent = house(mended(LIVING, "television", { answering: false }));
  const power = drawn([LIVING, `${LIVING} power`], silent);
  assert.equal(pressed(power, `${LIVING} power standby`), "No line is sure to reach that now.");
});

it("draws a TV's standby light only while it waits in standby", () => {
  holds(screen("standby"), 'class="light"');
  assert.ok(!screen("on").includes('class="light"'));
});

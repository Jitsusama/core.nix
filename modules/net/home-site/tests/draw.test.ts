// The outline's markup as the kit's walk reads it: a row a device, opened in
// place to its controls, facts and way to the network, a control to its
// values, each carrying the line a press copies; every word of a record
// drawn as words; and why there is no row where the house holds none.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { dial, screen } from "../marks.ts";
import { DEN, HALL, house, LIVING, NOW, RECORDS, renamed } from "./house.ts";

// A value's id as the outline writes it, and the mode the thermostat is in.
const ID = /data-id="(?<id>[^"]*)"/gu;
const STANDING = /data-id="mac:02:00:00:00:00:0d mode heat"[^>]*>/u;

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

it("says why there is no row where the house holds no thermostat or TV", () => {
  const html = drawn([], house(RECORDS.filter((each) => each.key === `device:${DEN}`)));
  assert.ok(
    html.startsWith('<p class="empty">No thermostat or TV in the house has answered net yet'),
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

it("draws a TV's standby light only while it waits in standby", () => {
  holds(screen("standby"), 'class="light"');
  assert.ok(!screen("on").includes('class="light"'));
});

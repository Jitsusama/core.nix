// How the network page says its figures, times and names.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test as it } from "node:test";
import {
  age,
  ageless,
  ago,
  dbm,
  escaped,
  lasted,
  linkSpeed,
  listed,
  rank,
  rate,
  slug,
  underGround,
} from "../words.ts";

const HOUR = 3600;
const DAY = 24 * HOUR;

it("a measured rate reads as net says it, in three figures", () => {
  // net's figures_tests.rs reads the same cases, so the page and net's
  // concerns can't round one rate two ways.
  const cases: { mbps: number; says: string }[] = JSON.parse(
    readFileSync(new URL("rates.json", import.meta.url), "utf8"),
  );
  assert.ok(cases.length > 0, "the shared cases are there");
  assert.deepEqual(
    cases.map((c) => rate(c.mbps)),
    cases.map((c) => c.says),
  );
});

it("a rate of no number is none", () => {
  assert.deepEqual([Number.NaN, Number.POSITIVE_INFINITY].map(rate), ["0 b/s", "0 b/s"]);
});

it("a link's speed is a name, said with only the digits it has", () => {
  assert.deepEqual([1000, 2500, 10_000, 866, 1201, 2402, 72, 72.2, 100, 999.999].map(linkSpeed), [
    "1 Gb/s",
    "2.5 Gb/s",
    "10 Gb/s",
    "866 Mb/s",
    "1201 Mb/s",
    "2402 Mb/s",
    "72 Mb/s",
    "72.2 Mb/s",
    "100 Mb/s",
    "1 Gb/s",
  ]);
});

it("a span says its largest unit alone", () => {
  assert.deepEqual([42, 600, 3 * HOUR + 120, 30 * HOUR, 50 * HOUR, 12 * DAY].map(lasted), [
    "1 minute",
    "10 minutes",
    "3 hours",
    "30 hours",
    "2 days",
    "12 days",
  ]);
});

it("a long span is said as a person would: in months from two of them, in years from two", () => {
  assert.deepEqual(
    [60, 61, 300, 400, 730, 731, 1096, 2200].map((days) => lasted(days * DAY)),
    ["60 days", "2 months", "9 months", "13 months", "23 months", "2 years", "3 years", "6 years"],
  );
});

it("a time just past is a moment ago, so its words move at most once a minute", () => {
  const now = 1_700_000_000;
  assert.deepEqual(
    [now + 5, now - 30, now - 119, now - 120, now - 2 * HOUR, now - 12 * DAY].map((at) =>
      ago(at, now),
    ),
    ["a moment ago", "a moment ago", "a moment ago", "2 minutes ago", "2 hours ago", "12 days ago"],
  );
  // As eero says when it first saw a device, which can be years back.
  assert.equal(ago(now - 2200 * DAY, now), "6 years ago");
});

it("an age holds its moment, so the page tells it again without drawing anything else", () => {
  const now = 1_700_000_000;
  assert.equal(
    age(now - 2 * HOUR, now),
    `<span class="age" data-at="${now - 2 * HOUR}">2 hours ago</span>`,
  );
  assert.equal(
    age(now - 900, now, "for"),
    `<span class="age" data-at="${now - 900}" data-for>15 minutes</span>`,
  );
});

it("two drawings that differ only in what their ages say are one drawing without them", () => {
  const now = 1_700_000_000;
  const drawn = (at: number): string => `<dd>${age(now - 60, at)}, by eero</dd><dd>12</dd>`;
  assert.notEqual(drawn(now), drawn(now + 600), "ten minutes on, the age said the same");
  assert.equal(ageless(drawn(now)), ageless(drawn(now + 600)));
  assert.equal(
    ageless(drawn(now)),
    `<dd><span class="age" data-at="${now - 60}"></span>, by eero</dd><dd>12</dd>`,
  );
  assert.notEqual(
    ageless(`<dd>${age(now - 60, now)}</dd>`),
    ageless(`<dd>${age(now - 90, now)}</dd>`),
    "two ages told from different moments read as one",
  );
});

it("a signal's minus is a minus sign, and a list ends on and", () => {
  assert.deepEqual([dbm(-78), dbm(0)], ["\u221278", "0"]);
  assert.deepEqual(
    [listed([]), listed(["eero"]), listed(["eero", "the modem"]), listed(["a", "b", "c"])],
    ["", "eero", "eero and the modem", "a, b and c"],
  );
});

it("a name becomes an address's fragment", () => {
  assert.equal(slug("Joel's Café TV"), "joel-s-cafe-tv");
});

it("a floor's place comes from the words in its point's name, and so does the ground", () => {
  assert.deepEqual(["Attic", "Kitchen", "Den", "Basement"].map(rank), [0, 1, 2, 3]);
  assert.deepEqual(["Upstairs", "Main floor", "Basement", "Cellar"].map(underGround), [
    false,
    false,
    true,
    true,
  ]);
});

it("a record's words are made safe for markup, in an element or an attribute", () => {
  assert.equal(
    escaped('<b>Den</b> "TV" & more'),
    "&lt;b&gt;Den&lt;/b&gt; &quot;TV&quot; &amp; more",
  );
});

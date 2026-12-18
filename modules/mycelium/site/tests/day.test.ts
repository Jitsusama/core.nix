// The scale of the day: where a moment stands on it, which moment a place
// on it names, where a step by key goes from now and from an earlier
// moment, and what it says of a moment. What the scale hears, a drag and
// the slider's keys, is the live test's.
//
// Each time is made by the clock of whoever runs the cases, so the day
// begins at their midnight in any zone.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  dayStartOf,
  heightOf,
  momentAt,
  momentWords,
  PITCH,
  pitchAcross,
  stepped,
} from "../day.ts";

/** The time `hours` and `minutes` into the day the cases are told of, by the runner's clock. */
const at = (hours: number, minutes = 0, seconds = 0): number =>
  new Date(2026, 11, 12, hours, minutes, seconds).getTime();

const NOW = at(14, 7, 30);

it("stands a moment as far up as the day has run, eight px an hour from midnight", () => {
  assert.equal(PITCH, 8);
  assert.equal(dayStartOf(NOW), at(0));
  assert.equal(heightOf(at(0), NOW), 0);
  assert.equal(heightOf(at(6), NOW), 48);
  assert.equal(heightOf(at(14), NOW), 112);
  assert.equal(heightOf(null, NOW), heightOf(NOW, NOW), "now is its head");
  assert.equal(Math.round(heightOf(null, at(23, 59, 59))), 192, "a whole day is the scale's 192");
});

it("names the moment a place on it stands for, on the ten minutes, and now past the last", () => {
  assert.equal(momentAt(48, NOW), at(6));
  assert.equal(momentAt(48 + 8 / 6, NOW), at(6, 10));
  assert.equal(momentAt(49, NOW), at(6, 10), "the nearest ten minutes");
  assert.equal(momentAt(0, NOW), at(0));
  assert.equal(momentAt(-40, NOW), at(0), "below its foot is still midnight");
  assert.equal(momentAt(heightOf(at(14), NOW), NOW), at(14), "the last stop before now");
  assert.equal(momentAt(heightOf(null, NOW), NOW), null, "its head is now");
  assert.equal(momentAt(400, NOW), null, "and so is anywhere over it");
});

it("steps ten minutes a time: from now to the last ten minutes, and on from there", () => {
  assert.equal(stepped(null, -1, NOW), at(14), "a step earlier from now");
  assert.equal(stepped(null, -6, NOW), at(13, 10), "an hour earlier from now");
  assert.equal(stepped(at(14), -1, NOW), at(13, 50));
  assert.equal(stepped(at(13, 50), 1, NOW), at(14));
  assert.equal(stepped(at(14), 1, NOW), null, "a step past the last stop is now");
  assert.equal(stepped(at(13, 30), 6, NOW), null, "however far past");
  assert.equal(stepped(null, 1, NOW), null, "and now steps no later");
  assert.equal(stepped(null, 6, NOW), null);
});

it("steps no earlier than the day's midnight, and counts a step from now on the ten minutes", () => {
  assert.equal(stepped(at(0, 20), -6, NOW), at(0));
  assert.equal(stepped(at(0), -1, NOW), at(0));
  // Now on the ten minutes exactly: the last stop is the one before it.
  assert.equal(stepped(null, -1, at(14, 10)), at(14));
  assert.equal(stepped(at(14), 1, at(14, 10)), null);
  assert.equal(momentAt(heightOf(null, at(14, 10)), at(14, 10)), null);
});

it("says a moment by the clock to the minute, and now as now", () => {
  assert.equal(momentWords(null), "now");
  assert.equal(momentWords(at(14, 10)), "14:10");
  assert.equal(momentWords(at(0)), "00:00");
  assert.equal(momentWords(at(9, 50)), "09:50");
});

// A phone's scale lies across its foot, where a thumb reaches it: a day as wide as the
// window lets it be, so ten minutes are as far apart as a finger can tell, and each hour a
// whole number of px, so every hair is sharp.
it("lays a phone's day across its window, a whole px an hour, and reads a place by that", () => {
  assert.equal(pitchAcross(390), 15, "between the edges a phone's ground keeps, 12 px a side");
  assert.equal(pitchAcross(320), 12);
  assert.equal(pitchAcross(639), 25);
  assert.equal(heightOf(at(6), NOW, 15), 90);
  assert.equal(heightOf(null, at(23, 59, 59), 15) <= 390 - 24, true, "a whole day fits");
  assert.equal(momentAt(90, NOW, 15), at(6));
  assert.equal(momentAt(90 + 15 / 6, NOW, 15), at(6, 10), "ten minutes are 2.5 px apart");
  assert.equal(momentAt(-20, NOW, 15), at(0));
  assert.equal(momentAt(heightOf(null, NOW, 15), NOW, 15), null, "its head is now");
  assert.equal(momentAt(15 * 24, NOW, 15), null, "and so is the rest of the day's room");
});

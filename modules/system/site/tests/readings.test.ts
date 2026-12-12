// What the outline reads of one machine: its readings on one scale and which of them a look
// names, each look's own tone, the digits a cloud machine goes by and the part their names
// share, and when those out of reach were last heard, counted by the day, the days of 23 and
// 25 hours among them.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { asksOf, goldOf, heardOf, readingsOf, sharedOf, tailOf } from "../readings.ts";
import { CLOUD, cloudFigures, GB, inZone, NEARLY_FULL, thingOf } from "./told.ts";

it("puts a machine's readings on one scale, none to all", () => {
  const thing = thingOf({ figures: cloudFigures([0.4, 0.25, 0.96]) });
  const { processor, memory, disk } = readingsOf(thing);
  assert.equal(processor, 0.4);
  assert.ok(Math.abs((memory ?? 0) - 0.25) < 0.01, `memory in use read as ${memory}`);
  assert.ok(Math.abs((disk ?? 0) - 0.96) < 0.01, `disk full read as ${disk}`);
  const over = thingOf({
    figures: { lent: true, cpu_busy: 3, disk: GB, disk_free: 2 * GB, charge: 5000 },
  });
  assert.deepEqual(
    readingsOf(over),
    { processor: 1, memory: undefined, disk: 0, battery: 1 },
    "a share is held to the scale, the battery's too, and one its node didn't say is none",
  );
  assert.equal(readingsOf(thingOf({ figures: { lent: true, charge: 9 } })).battery, 0.09);
  assert.equal(readingsOf(thing).battery, undefined, "a machine with no battery read as one");
});

it("draws in a look's tone the reading its words name, and only that one", () => {
  const full = thingOf({ health: "bad", side: [NEARLY_FULL.side], looks: [NEARLY_FULL] });
  assert.deepEqual([...goldOf(full)], [["disk", "trouble"]]);
  const low = thingOf({
    health: "watch",
    side: ["on battery at 9%", "booted 2 hours ago after a firmware error"],
    looks: [
      { side: "on battery at 9%", matters: "It stops.", health: "watch" },
      { side: "booted 2 hours ago after a firmware error", matters: "", health: "watch" },
    ],
  });
  assert.deepEqual([...goldOf(low)], [["battery", "look"]], "a look naming no reading drew one");
  assert.equal(asksOf(low)[1]?.reading, undefined);
  const away = thingOf({ health: "bad", side: ["out of reach"], reached: false });
  assert.deepEqual(asksOf(away), [], "being out of reach is said by the row, not as a look");
});

it("a look's own health is the daemon's word for it, and its machine's where it says none", () => {
  const looking = (health: unknown) => {
    const looks = [{ side: "code failing", matters: "", health }];
    return asksOf(thingOf({ health: "watch", side: ["code failing"], looks }))[0];
  };
  assert.equal(looking("bad")?.tone, "trouble");
  assert.equal(looking("watch")?.tone, "look");
  for (const odd of ["odd", "", 7, null]) {
    assert.equal(looking(odd)?.tone, "look", `a look said ${String(odd)} wasn't its machine's`);
  }
});

it("a cloud machine goes by the last six digits of its name", () => {
  assert.deepEqual(tailOf(`${CLOUD}417287`), { said: "417287", cut: true });
  assert.deepEqual(tailOf("417287"), { said: "417287", cut: false }, "nothing came before");
  assert.deepEqual(tailOf("harbour"), { said: "harbour", cut: false }, "a short name is whole");
  assert.deepEqual(
    tailOf("harbour-in-the-far-cloud"),
    { said: "-the-far-cloud", cut: true },
    "a long name with no digits is cut to its end",
  );
});

it("says the part every name shares once, short of the digits shown", () => {
  const names = ["417287", "531904"].map((digits) => `${CLOUD}${digits}`);
  assert.deepEqual(sharedOf(names), { lead: CLOUD, whole: true });
  assert.deepEqual(
    sharedOf(["nest-a-1796417287", "nest-a-1795531904"]),
    { lead: "nest-a-179", whole: false },
    "digits between the shared part and those shown aren't said to be shown",
  );
  assert.deepEqual(
    sharedOf(["nest-a-417287", "nest-a-417287"]),
    { lead: "nest-a-", whole: true },
    "the shared part ran into the digits shown",
  );
  assert.equal(sharedOf([`${CLOUD}417287`]), undefined, "one name shares with none");
  assert.equal(sharedOf(["a-111111", "b-222222"]), undefined, "names that share nothing");
  assert.equal(sharedOf(["harbour", "harbour-two"]), undefined, "names not told by digits");
});

it("counts when those out of reach were last heard by the day, today last", () => {
  const now = new Date(2026, 11, 12, 2, 47).getTime();
  const at = (day: number, hour = 12): string => new Date(2026, 11, day, hour).toISOString();
  const heardOn = [4, 5, 5, 9, 12].map((day) => thingOf({ reached: false, heardAt: at(day) }));
  const never = thingOf({ reached: false });
  const heard = heardOf([...heardOn, never], now);
  assert.deepEqual(heard.days, [1, 2, 0, 0, 0, 1, 0, 0, 1], "a bar a day from the oldest to today");
  assert.equal(heard.from, new Date(2026, 11, 4).getTime());
  assert.equal(heard.oldest, Date.parse(at(4)));
  assert.deepEqual([heard.never, heard.earlier], [1, false], "one never heard is counted apart");
  const long = heardOf([thingOf({ reached: false, heardAt: at(1, 0) }), ...heardOn], now);
  assert.equal(long.days.length, 12, "twelve days back drew other than twelve bars");
  assert.ok(!long.earlier, "twelve days fit, so none is earlier than the first");
  const older = heardOf([thingOf({ reached: false, heardAt: "2026-10-01T12:00:00Z" })], now);
  assert.deepEqual(
    [older.days.length, older.days[0], older.earlier],
    [14, 1, true],
    "one heard before the fourteen days drawn isn't counted on the first of them",
  );
  assert.deepEqual(heardOf([never], now).days, [], "none heard draws no bar");
});

it("counts a day of 23 hours and one of 25 as a bar each, a machine on the day it was heard", () => {
  inZone("America/Toronto", () => {
    const heard = (...times: readonly string[]) =>
      times.map((heardAt) => thingOf({ reached: false, heardAt }));
    // 8 March 2026 runs 23 hours there: its start is 05:00Z and the 9th's is 04:00Z.
    const spring = heardOf(
      heard("2026-03-07T17:00:00Z", "2026-03-08T04:30:00Z", "2026-03-09T03:30:00Z"),
      Date.parse("2026-03-10T16:00:00Z"),
    );
    assert.deepEqual(
      spring.days,
      [2, 1, 0, 0],
      "23:30 on the 7th and 23:30 on the 8th fell on other days than their own",
    );
    assert.equal(spring.from, Date.parse("2026-03-07T05:00:00Z"), "the first bar isn't the 7th");
    // 1 November 2026 runs 25 hours: its start is 04:00Z and the 2nd's is 05:00Z.
    const autumn = heardOf(
      heard("2026-10-31T16:00:00Z", "2026-11-02T04:30:00Z", "2026-11-02T05:30:00Z"),
      Date.parse("2026-11-03T17:00:00Z"),
    );
    assert.deepEqual(
      autumn.days,
      [1, 1, 1, 0],
      "23:30 on the 1st and 00:30 on the 2nd fell on other days than their own",
    );
    assert.equal(autumn.from, Date.parse("2026-10-31T04:00:00Z"), "the first bar isn't the 31st");
  });
});

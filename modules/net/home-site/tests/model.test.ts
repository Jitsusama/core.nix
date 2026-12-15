// net's device records read into the house: each thermostat, TV and game
// console a place with the figures its own block gives, then each console
// away, every device kept for telling them apart, and a device record the
// page couldn't read counted, not drawn.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Record } from "../../../local-sites/kit/records.ts";
import {
  AWAY,
  CONSOLES,
  DECK,
  DEN,
  HALL,
  house,
  LIVING,
  mended,
  place,
  played,
  RECORDS,
  SWITCH,
} from "./house.ts";

it("makes a place of each thermostat and TV alone, in the order net tells them", () => {
  const read = house();
  assert.deepEqual(
    read.places.map((each) => each.id),
    [HALL, LIVING],
  );
  assert.equal(read.devices.length, 4);
  assert.ok(read.devices.some((each) => each.id === DEN));
  assert.equal(read.unread, 0);
});

it("reads a thermostat's figures in degrees Celsius, its sensors with them", () => {
  const { is } = place(HALL);
  assert.equal(is.kind, "thermostat");
  if (is.kind !== "thermostat") {
    return;
  }
  assert.equal(is.temperatureC, 21.9);
  assert.equal(is.mode, "heat");
  assert.equal(is.targetC, 22);
  assert.equal(is.readAt, 1_699_999_880);
  assert.deepEqual(
    is.sensors.map((each) => [each.name, each.temperatureC, each.occupied]),
    [
      ["Bedroom", 20.5, false],
      ["Kitchen", 22.4, true],
    ],
  );
});

it("reads a TV's power, the app on screen and its apps, read when its device was", () => {
  const { is } = place(LIVING);
  assert.equal(is.kind, "television");
  if (is.kind !== "television") {
    return;
  }
  assert.equal(is.power, "on");
  assert.deepEqual(is.app, { id: "3201907018807", name: "Netflix" });
  assert.deepEqual(
    is.apps.map((each) => each.name),
    ["Netflix", "YouTube", "Prime Video"],
  );
  assert.equal(is.readAt, 1_699_999_940);
});

it("keeps a TV net told no apps of with none, as one before its apps head does", () => {
  const read = house(mended(LIVING, "television", { apps: undefined, app: undefined }));
  const { is } = place(LIVING, read);
  assert.ok(is.kind === "television" && is.apps.length === 0 && is.app === undefined);
});

it("drops a sensor or an app it can't read, and reads the rest", () => {
  const read = house(
    mended(LIVING, "television", { apps: [{ id: "1" }, { id: "2", name: "Two" }, "three"] }),
  );
  const { is } = place(LIVING, read);
  assert.ok(is.kind === "television");
  assert.deepEqual(is.apps, [{ id: "2", name: "Two" }]);
});

it("counts a record with no id or name as unread, and draws no place of it", () => {
  const read = house([...RECORDS, { key: "device:x", kind: "device", thermostat: {} }]);
  assert.equal(read.unread, 1);
  assert.equal(read.places.length, 2);
});

it("takes a thermostat that didn't answer as not answering, whatever its block lacks", () => {
  const read = house(mended(HALL, "thermostat", { answering: "yes" }));
  const { is } = place(HALL, read);
  assert.ok(is.kind === "thermostat" && !is.answering);
});

// net's watch hears records in key order, which may put a console before a thermostat or between
// it and a TV, so the places on the network keep the order told, whatever their kinds.
it("keeps the places on the network in the order net tells them, whatever their kinds", () => {
  const hall = RECORDS.filter((each) => each["id"] === HALL);
  const others = RECORDS.filter((each) => each["id"] !== HALL);
  assert.equal(hall.length, 1, "the made-up house holds no Hall");
  const first = house([...CONSOLES, ...RECORDS], AWAY);
  assert.deepEqual(
    first.places.map((each) => each.id),
    [SWITCH, HALL, LIVING, DECK],
    "a console told first was put after the thermostat and TV",
  );
  const between = house([...hall, ...CONSOLES, ...others], AWAY);
  assert.deepEqual(
    between.places.map((each) => each.id),
    [HALL, SWITCH, LIVING, DECK],
    "a console told between them was put after both",
  );
});

it("makes a game console on the network a place by its role, after it those away", () => {
  const read = played();
  assert.deepEqual(
    read.places.map((each) => each.id),
    [HALL, LIVING, SWITCH, DECK],
  );
  assert.equal(place(SWITCH, read).name, "Switch", "the console on wasn't named by its record");
  assert.deepEqual(place(SWITCH, read).is, {
    kind: "console",
    on: true,
    lastOn: undefined,
    readAt: 1_699_999_700,
    model: "Switch OLED",
  });
  // net's record of one away carries its model and hardware addresses, which the sites' feed
  // never passes the page, so none is read here either.
  assert.equal(AWAY[0]?.["model"], "Steam Deck", "the made-up record lost what it holds");
  const away = place(DECK, read);
  assert.equal(away.name, "Steam Deck", "one away was named by something but its name");
  assert.deepEqual(away.is, {
    kind: "console",
    on: false,
    lastOn: 1_699_989_200,
    readAt: undefined,
    model: undefined,
  });
  assert.deepEqual(away.addresses, []);
  // The made-up record holds hardware addresses, so a house that took them would differ here.
  const macs = AWAY[0]?.["macs"];
  assert.ok(Array.isArray(macs) && macs.length > 0, "the made-up record holds no macs");
  assert.deepEqual(
    read.devices.find((each) => each.id === DECK),
    { id: DECK, name: "Steam Deck", addresses: [], macs: [], away: true },
    "one away isn't told apart by its id and name alone",
  );
});

// A watch holds its records in the order it first heard each, so one put away later comes last.
it("lists the consoles away the one last on first, and any never seen on after", () => {
  const deck = AWAY[0] ?? { key: "" };
  const away = (id: string, since: number | null): Record => ({
    ...deck,
    key: `away:${id}`,
    id,
    since,
  });
  const read = house(RECORDS, [away("old", 1_699_000_000), away("never", null), ...AWAY]);
  assert.deepEqual(
    read.places.map((each) => each.id),
    [HALL, LIVING, DECK, "old", "never"],
  );
  // Two last on at once, or never, stood in the order the watch heard them, so a reload
  // turned them about: they go by name, then by id where the name is one.
  const tied = [
    { ...away("b", null), name: "Alpha" },
    { ...away("a", null), name: "Beta" },
    away("d", 9),
    away("c", 9),
  ];
  for (const heard of [tied, [...tied].reverse()]) {
    assert.deepEqual(
      house([], heard).places.map((each) => each.id),
      ["c", "d", "b", "a"],
      `ties stood as heard: ${heard.map((each) => each["id"]).join()}`,
    );
  }
});

it("keeps a console the devices hold on, and drops one away it can't name", () => {
  const twice = house([...RECORDS, ...CONSOLES], [...AWAY, { ...AWAY[0], id: SWITCH }]);
  assert.equal(twice.places.filter((each) => each.id === SWITCH).length, 1);
  const { is } = place(SWITCH, twice);
  assert.ok(is.kind === "console" && is.on);
  // Docked, a console is on by its dock's address and net adds the Wi-Fi one it left to its
  // own, while a watch a moment behind still holds it away by that Wi-Fi address.
  const docked = CONSOLES.map((each) => ({
    ...each,
    macs: ["02:00:00:00:00:0f", "02:00:00:00:00:1F"],
  }));
  const left = { ...AWAY[0], key: "away:mac:02:00:00:00:00:1f", id: "mac:02:00:00:00:00:1f" };
  const once = house([...RECORDS, ...docked], [left]);
  assert.deepEqual(
    once.places.map((each) => each.id),
    [HALL, LIVING, SWITCH],
    "a docked console was drawn away by the address it left",
  );
  const nameless = house(RECORDS, [{ key: "away:x", kind: "away", id: "x" }]);
  assert.deepEqual(
    nameless.places.map((each) => each.id),
    [HALL, LIVING],
  );
});

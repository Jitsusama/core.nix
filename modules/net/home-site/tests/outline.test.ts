// What each device's row says, and its controls where they stand, each
// value with the line `home devices` takes to set it (modules/net's
// src/home/commands.rs): a thermostat's mode and set points, a TV's power,
// apps and remote keys.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test as it } from "node:test";
import { type Control, controlsOf, levels, placeSaid } from "../outline.ts";
import { DECK, HALL, house, LIVING, mended, place, played, renamed, SWITCH } from "./house.ts";

/** The control `name` of the place `id`, in the house `these` make. */
function controlOf(id: string, name: string, read = house()): Control {
  const found = controlsOf(read, place(id, read)).find((each) => each.name === name);
  if (found === undefined) {
    throw new Error(`${id} has no control ${name}`);
  }
  return found;
}

/** Each value of `control` as its name and its line, the one standing marked. */
function lines(control: Control): readonly string[] {
  return control.values.map((each) => `${each.chosen ? "* " : ""}${each.name}: ${each.line}`);
}

it("says what a thermostat is doing and where it's set, its dial's points with it", () => {
  const said = placeSaid(place(HALL));
  assert.equal(said.doing, "heating");
  assert.equal(said.says, "21.9\u00a0\u00b0C \u00b7 heating \u00b7 heat to 22.0\u00a0\u00b0C");
  assert.deepEqual(said.points, [22]);
  assert.equal(said.readAt, 1_699_999_880);
});

it("says a thermostat keeping a range by both its ends, and one off by its mode alone", () => {
  const auto = placeSaid(place(HALL, house(mended(HALL, "thermostat", { mode: "auto" }))));
  assert.ok(auto.says.endsWith("kept 20.0\u00a0\u00b0C to 25.0\u00a0\u00b0C"), auto.says);
  assert.deepEqual(auto.points, [20, 25]);
  const off = placeSaid(place(HALL, house(mended(HALL, "thermostat", { mode: "off" }))));
  assert.equal(off.doing, "off");
  assert.equal(off.says, "21.9\u00a0\u00b0C \u00b7 off");
  assert.deepEqual(off.points, []);
});

it("says a device that stopped answering so, first, drawing it silent", () => {
  const read = house(mended(HALL, "thermostat", { answering: false }));
  const said = placeSaid(place(HALL, read));
  assert.equal(said.doing, "silent");
  assert.ok(said.says.startsWith("not answering \u00b7 21.9"));
  const tv = placeSaid(place(LIVING, house(mended(LIVING, "television", { answering: false }))));
  assert.deepEqual([tv.doing, tv.says], ["silent", "not answering"]);
});

it("says a TV on with its app, and one in standby without it", () => {
  assert.equal(placeSaid(place(LIVING)).says, "on \u00b7 Netflix");
  const standby = house(mended(LIVING, "television", { power: "standby" }));
  assert.deepEqual(
    [placeSaid(place(LIVING, standby)).doing, placeSaid(place(LIVING, standby)).says],
    ["standby", "standby"],
  );
});

it("offers each mode but the one it's in, each by the line that sets it", () => {
  assert.deepEqual(lines(controlOf(HALL, "Mode")), [
    "Off: home devices Hall mode off",
    "* Heat: undefined",
    "Cool: home devices Hall mode cool",
    "Auto: home devices Hall mode auto",
  ]);
});

it("offers set points on the half degree round where one stands, inside its bounds", () => {
  const heat = controlOf(HALL, "Heat To");
  assert.equal(heat.standing, "22.0\u00a0\u00b0C");
  assert.equal(heat.values.length, 13);
  assert.equal(heat.values[0]?.line, "home devices Hall heat 19");
  assert.equal(heat.values[6]?.chosen, true);
  assert.equal(heat.values[6]?.line, undefined);
  assert.equal(heat.values[7]?.line, "home devices Hall heat 22.5");
  // In heat mode the cool set point is the range's end, as the thermostat keeps it.
  assert.equal(controlOf(HALL, "Cool To").standing, "25.0\u00a0\u00b0C");
  assert.deepEqual(levels(34).at(-1), 35);
  assert.deepEqual(levels(5)[0], 5);
});

it("names the device in each line by the word that finds it again", () => {
  const read = house(renamed(HALL, "Den"));
  assert.equal(
    controlOf(HALL, "Mode", read).values[0]?.line,
    "home devices mac:02:00:00:00:00:0d mode off",
  );
  assert.equal(
    controlOf(LIVING, "Power").values[1]?.line,
    "home devices 'Living Room' press power",
  );
});

it("offers a TV on its standby by its power key, and one in standby its wake", () => {
  assert.deepEqual(lines(controlOf(LIVING, "Power")), [
    "* On: undefined",
    "Standby: home devices 'Living Room' press power",
  ]);
  const standby = house(mended(LIVING, "television", { power: "standby" }));
  assert.deepEqual(lines(controlOf(LIVING, "Power", standby)), [
    "On: home devices 'Living Room' wake",
    "* Standby: undefined",
  ]);
});

it("offers each app open, and the one on screen closed", () => {
  assert.deepEqual(lines(controlOf(LIVING, "Apps")), [
    "* Netflix: home devices 'Living Room' apps close Netflix",
    "YouTube: home devices 'Living Room' apps open YouTube",
    "Prime Video: home devices 'Living Room' apps open 'Prime Video'",
  ]);
});

it("names an app two of the TV's share by its id", () => {
  const read = house(
    mended(LIVING, "television", {
      apps: [
        { id: "11101200001", name: "Netflix" },
        { id: "3201907018807", name: "Netflix" },
      ],
    }),
  );
  assert.deepEqual(
    controlOf(LIVING, "Apps", read).values.map((each) => each.line),
    [
      "home devices 'Living Room' apps open 11101200001",
      "home devices 'Living Room' apps close 3201907018807",
    ],
  );
});

it("offers a TV's remote keys as it takes them, and nothing but power while it's silent", () => {
  assert.deepEqual(
    controlOf(LIVING, "Remote").values.map((each) => each.line),
    ["volume-up", "volume-down", "mute", "play", "pause"].map(
      (key) => `home devices 'Living Room' press ${key}`,
    ),
  );
  const silent = house(mended(LIVING, "television", { answering: false }));
  const controls = controlsOf(silent, place(LIVING, silent));
  assert.deepEqual(
    controls.map((each) => each.name),
    ["Power"],
  );
  assert.deepEqual(lines(controls[0] as Control), [
    "On: home devices 'Living Room' wake",
    "Standby: undefined",
  ]);
});

// net refuses an app opened, or a key pressed, on a TV in standby, so neither is offered then.
it("offers a TV answering in standby its power alone", () => {
  const standby = house(mended(LIVING, "television", { power: "standby" }));
  const names = controlsOf(standby, place(LIVING, standby)).map((each) => each.name);
  assert.deepEqual(names, ["Power"]);
});

// net's finder takes an id before a name, and a word opening with a dash reads as an option.
it("names an app by its id where its name is another's id or reads as an option", () => {
  const read = house(
    mended(LIVING, "television", {
      app: { id: "111299001912", name: "YouTube" },
      apps: [
        { id: "111299001912", name: "YouTube" },
        { id: "3201512006785", name: "111299001912" },
        { id: "3201907018807", name: "--json" },
      ],
    }),
  );
  assert.deepEqual(
    controlOf(LIVING, "Apps", read).values.map((each) => each.line),
    [
      "home devices 'Living Room' apps close YouTube",
      "home devices 'Living Room' apps open 3201512006785",
      "home devices 'Living Room' apps open 3201907018807",
    ],
  );
});

// A control character inside quotes is still a key to a terminal that doesn't bracket a paste,
// and net takes an app by an id of letters, digits, dots and underscores alone.
it("names an app by its id where its name doesn't draw as written, and none by an odd id", () => {
  const read = house(
    mended(LIVING, "television", {
      app: { id: "111299001912", name: "YouTube" },
      apps: [
        { id: "111299001912", name: "YouTube" },
        { id: "3201512006785", name: "Prime\u0007Video" },
        { id: "3201907018807", name: "Disney\u200b+" },
        { id: "a1", name: "Line\nBreak" },
        { id: "a2", name: "Esc\u001b[201~" },
        { id: "a3", name: "Csi\u009b" },
        { id: "a4", name: "Two  Spaces" },
        { id: "a5", name: " Leading" },
        { id: "a6", name: "No\u00a0Break" },
        { id: "../apps", name: "Odd\u0007" },
        { id: "..", name: "Dots\u0007" },
      ],
    }),
  );
  assert.deepEqual(
    controlOf(LIVING, "Apps", read).values.map((each) => each.line),
    [
      "home devices 'Living Room' apps close YouTube",
      "home devices 'Living Room' apps open 3201512006785",
      "home devices 'Living Room' apps open 3201907018807",
      ...["a1", "a2", "a3", "a4", "a5", "a6"].map(
        (id) => `home devices 'Living Room' apps open ${id}`,
      ),
      undefined,
      undefined,
    ],
  );
});

// The ids net takes and refuses, from the one list net's own case reads too
// (src/television/apps_tests.rs), so the two rules can't drift with both green: capitals,
// which net takes at any place in an id, words a shell takes plain but net doesn't, letters a
// case-blind match would fold into a to z, controls, and more that open well and go wrong later.
const { taken: TAKEN, refused: REFUSED }: { taken: string[]; refused: string[] } = JSON.parse(
  readFileSync(new URL("app-ids.json", import.meta.url), "utf8"),
);

// Every app net can't name is marked so, on screen or not, so none says a wait would mend it.
it("names an app by an id only where net takes the id, as net's own rule does", () => {
  const ids = [...TAKEN, ...REFUSED];
  // Each name rings a bell, so each app is named by its id where it's named at all.
  const apps = ids.map((id, at) => ({ id, name: `app ${at}\u0007` }));
  const read = house(mended(LIVING, "television", { app: undefined, apps }));
  assert.deepEqual(
    controlOf(LIVING, "Apps", read).values.map((each) => [each.line, each.unnamed]),
    [
      ...TAKEN.map((id) => [`home devices 'Living Room' apps open ${id}`, undefined]),
      ...REFUSED.map(() => [undefined, true]),
    ],
  );
});

it("gives no line for an app whose id net wouldn't take, however well it's named", () => {
  const read = house(
    mended(LIVING, "television", {
      app: { id: "../apps", name: "Odd" },
      apps: [
        { id: "111299001912", name: "YouTube" },
        { id: "../apps", name: "Odd" },
      ],
    }),
  );
  const apps = controlOf(LIVING, "Apps", read);
  assert.equal(apps.standing, "Odd", "the app on screen went unsaid");
  assert.deepEqual(
    apps.values.map((each) => [each.name, each.chosen, each.line, each.unnamed]),
    [
      ["YouTube", false, "home devices 'Living Room' apps open YouTube", undefined],
      ["Odd", true, undefined, true],
    ],
  );
});

// One on is never asked, so how old eero's word of it is goes with it; one away has none.
it("says a game console on or away in one word, eero's reading's age if on, no control", () => {
  const read = played();
  for (const [id, doing, readAt] of [
    [SWITCH, "on", 1_699_999_700],
    [DECK, "away", undefined],
  ] as const) {
    const said = placeSaid(place(id, read));
    assert.deepEqual([said.doing, said.says, said.readAt, said.points], [doing, doing, readAt, []]);
    assert.deepEqual(controlsOf(read, place(id, read)), []);
  }
});

it("offers no apps of a TV that told none", () => {
  const read = house(mended(LIVING, "television", { apps: [] }));
  const names = controlsOf(read, place(LIVING, read)).map((each) => each.name);
  assert.deepEqual(names, ["Power", "Remote"]);
});

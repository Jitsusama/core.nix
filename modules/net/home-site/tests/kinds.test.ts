// The printer, the box and the locks, from net's records to the markup:
// each read into the house where net's home/ puts it, its row's words as
// `home devices` says them, its controls with the line and the ask each
// value sets it by, the word a line names it by, and its drawing and
// facts.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { padlock, printer } from "../marks.ts";
import { type Control, controlsOf, placeSaid } from "../outline.ts";
import { found, fragmentOf, lockFound, naming } from "../words.ts";
import {
  BACK,
  BOX,
  FRONT,
  fitted,
  HALL,
  house,
  LIVING,
  LOCKS,
  lockMended,
  NOW,
  OTHERS,
  PRINTER,
  place,
  RECORDS,
  renamed,
} from "./house.ts";

/** The control `name` of the place `id` in the house `read`. */
function controlOf(id: string, name: string, read = fitted()): Control {
  const control = controlsOf(read, place(id, read)).find((each) => each.name === name);
  assert.ok(control !== undefined, `${id} has no control ${name}`);
  return control;
}

/** Say that `html` holds `part` word for word. */
function holds(html: string, part: string): void {
  assert.ok(html.includes(part), `${part} isn't drawn in ${html}`);
}

it("reads the printer and the box as places, and the locks last, as home devices lists them", () => {
  const read = fitted();
  assert.deepEqual(
    read.places.map((each) => each.id),
    [HALL, LIVING, PRINTER, BOX, FRONT, BACK],
  );
  assert.deepEqual(
    read.devices.filter((each) => each.lock === true).map((each) => each.id),
    [FRONT, BACK],
  );
  assert.equal(read.unread, 0);
});

it("reads a printer's state, ink, pages and model, and one without its block as silent", () => {
  const { is } = place(PRINTER, fitted());
  assert.deepEqual(is, {
    kind: "printer",
    answering: true,
    readAt: 1_699_999_940,
    state: ["ready"],
    ink: [
      { colour: "black", leftPercent: 8, state: "very low" },
      { colour: "colour", leftPercent: 55, state: "ok" },
    ],
    pages: 1234,
    model: "Inkwell 100",
  });
  const [printerRecord, box] = OTHERS;
  assert.ok(printerRecord !== undefined && box !== undefined);
  const silent = fitted([...RECORDS, { ...printerRecord, printer: undefined }, box]);
  const said = placeSaid(place(PRINTER, silent));
  assert.deepEqual([said.doing, said.says, said.readAt], ["silent", "not answering", undefined]);
});

it("reads a device that answered AirPlay as a box, before any role it holds", () => {
  const [, box] = OTHERS;
  assert.ok(box !== undefined);
  const read = fitted([...RECORDS, { ...box, roles: ["printer"] }]);
  assert.equal(place(BOX, read).is.kind, "box");
  const bare = fitted([...RECORDS, { ...box, detail: { eero: {} } }]);
  assert.ok(!bare.places.some((each) => each.id === BOX), "a box no AirPlay answered was drawn");
});

it("reads a lock's figures whole, and counts one with no id or name unread", () => {
  assert.deepEqual(place(FRONT, fitted()).is, {
    kind: "lock",
    answering: true,
    readAt: 1_699_999_900,
    bolt: "locked",
    battery: "medium",
    mode: "normal",
    muted: false,
    autoLockS: 30,
    reason: undefined,
  });
  const nameless = fitted(RECORDS, [...LOCKS, { key: "lock:x", kind: "lock", id: "x" }]);
  assert.equal(nameless.unread, 1);
});

it("says a printer's state and each cartridge it judges low, as net's row does", () => {
  assert.equal(placeSaid(place(PRINTER, fitted())).says, "ready, black ink low");
});

it("says a box's power isn't known, as it's asked only as it's set", () => {
  const said = placeSaid(place(BOX, fitted()));
  assert.deepEqual([said.doing, said.says], ["unknown", "power unknown"]);
});

it("says a lock's bolt and a low battery, one not answering first", () => {
  const front = placeSaid(place(FRONT, fitted()));
  assert.deepEqual([front.doing, front.says], ["locked", "locked"]);
  const back = placeSaid(place(BACK, fitted()));
  assert.deepEqual(
    [back.doing, back.says],
    ["silent", "not answering \u00b7 unlocked \u00b7 battery low"],
  );
  const open = fitted(RECORDS, lockMended(FRONT, { bolt: "unlocked", battery: "critical" }));
  const said = placeSaid(place(FRONT, open));
  assert.deepEqual([said.doing, said.says], ["unlocked", "unlocked \u00b7 battery critical"]);
  const jammed = placeSaid(place(FRONT, fitted(RECORDS, lockMended(FRONT, { bolt: "jammed" }))));
  assert.equal(jammed.doing, "jammed");
});

it("offers a printer no control", () => {
  const read = fitted();
  assert.deepEqual(controlsOf(read, place(PRINTER, read)), []);
});

it("offers a box both powers by the line that sets each outright, and the keys net presses", () => {
  const power = controlOf(BOX, "Power");
  assert.equal(power.standing, undefined);
  assert.deepEqual(
    power.values.map((each) => [each.chosen, each.line, each.ask]),
    [
      [
        false,
        "home devices Bedroom power on",
        { do: "set", device: BOX, control: "power", to: "on" },
      ],
      [
        false,
        "home devices Bedroom power standby",
        { do: "set", device: BOX, control: "power", to: "standby" },
      ],
    ],
  );
  const remote = controlOf(BOX, "Remote");
  assert.deepEqual(
    remote.values.map((each) => [each.name, each.ask]),
    [
      ["Louder", { do: "press", device: BOX, key: "volume-up" }],
      ["Quieter", { do: "press", device: BOX, key: "volume-down" }],
      ["Play", { do: "press", device: BOX, key: "play" }],
      ["Pause", { do: "press", device: BOX, key: "pause" }],
    ],
  );
  assert.equal(
    controlsOf(fitted(), place(BOX, fitted())).some((each) => each.name === "Apps"),
    false,
  );
});

it("offers a lock's other bolt by its line and ask, an unlock asked twice and unmarked", () => {
  const bolt = controlOf(FRONT, "Bolt");
  assert.equal(bolt.standing, "Locked");
  assert.deepEqual(bolt.values, [
    { id: `${FRONT} bolt locked`, name: "Locked", chosen: true },
    {
      id: `${FRONT} bolt unlocked`,
      name: "Unlocked",
      chosen: false,
      line: "home devices 'Front Door' unlock",
      ask: { do: "set", device: FRONT, control: "bolt", to: "unlocked" },
      twice: true,
    },
  ]);
  const back = controlOf(BACK, "Bolt");
  assert.deepEqual(
    back.values.map((each) => [each.name, each.line, each.twice]),
    [
      ["Locked", "home devices 'Back Door' lock", undefined],
      ["Unlocked", undefined, undefined],
    ],
  );
  const jammed = controlOf(FRONT, "Bolt", fitted(RECORDS, lockMended(FRONT, { bolt: "jammed" })));
  assert.equal(jammed.standing, "Jammed");
  assert.ok(jammed.values.every((each) => each.line !== undefined && !each.chosen));
});

it("gives every thermostat and TV value its ask beside its line, and Mute only its line", () => {
  const read = house();
  const asks = controlsOf(read, place(HALL, read))
    .flatMap((control) => control.values)
    .filter((value) => value.line !== undefined);
  assert.ok(asks.every((value) => value.ask?.device === HALL));
  assert.deepEqual(controlOf(HALL, "Mode", read).values.find((each) => each.name === "Cool")?.ask, {
    do: "set",
    device: HALL,
    control: "mode",
    to: "cool",
  });
  const keys = controlOf(LIVING, "Remote", read).values;
  assert.equal(keys.find((each) => each.name === "Mute")?.ask, undefined);
  assert.equal(
    keys.find((each) => each.name === "Mute")?.line,
    "home devices 'Living Room' press mute",
  );
  const apps = controlOf(LIVING, "Apps", read).values;
  assert.deepEqual(
    apps.map((each) => each.ask),
    [
      { do: "close", device: LIVING, app: "3201907018807" },
      { do: "open", device: LIVING, app: "111299001912" },
      { do: "open", device: LIVING, app: "3201512006785" },
    ],
  );
  const power = controlOf(LIVING, "Power", read).values;
  assert.deepEqual(
    power.map((each) => each.ask),
    [undefined, { do: "set", device: LIVING, control: "power", to: "standby" }],
  );
});

it("names a lock by its name only where net's lock finder takes it back to that lock", () => {
  const read = fitted();
  assert.equal(naming(read, place(FRONT, read)), "'Front Door'");
  // Net takes the first lock whose name folds the same, so the second is named by its id.
  const twins = fitted(RECORDS, lockMended(BACK, { name: "FRONT DOOR" }));
  assert.equal(naming(twins, place(FRONT, twins)), "'Front Door'");
  assert.equal(naming(twins, place(BACK, twins)), BACK);
  // A name that is another lock's Bluetooth address finds that lock first.
  const addressed = fitted(RECORDS, lockMended(BACK, { name: "02:00:00:00:00:0A" }));
  assert.equal(lockFound(addressed.devices, "02:00:00:00:00:0A")?.id, FRONT);
  assert.equal(naming(addressed, place(BACK, addressed)), BACK);
});

it("names a device sharing a lock's name by its id, as net finds the lock first", () => {
  const read = fitted(renamed(HALL, "front door"));
  assert.equal(naming(read, place(HALL, read)), HALL);
  assert.equal(naming(read, place(FRONT, read)), "'Front Door'");
  assert.equal(found(read.devices, "front door")?.id, HALL, "the device finder took a lock");
  assert.equal(found(read.devices, FRONT), undefined, "the device finder took a lock by its id");
});

it("gives a lock the fragment of its name where no device shares it", () => {
  const read = fitted();
  assert.equal(fragmentOf(read, place(FRONT, read)), "front-door");
  const shared = fitted(renamed(LIVING, "Front Door"));
  assert.equal(fragmentOf(shared, place(FRONT, shared)), FRONT);
  assert.equal(fragmentOf(shared, place(LIVING, shared)), "front-door", "a lock took a device's");
});

it("opens a printer to what it's doing, each cartridge, its pages and model, and its entry", () => {
  const html = outline({ house: fitted(), now: NOW, shown: { path: [PRINTER] } });
  holds(html, 'class="node place printer idle open deepest"');
  holds(html, "<dt>Doing</dt><dd>ready</dd>");
  holds(html, '<dt>Black ink</dt><dd><span class="low">8\u00a0% left, very low</span></dd>');
  holds(html, "<dt>Colour ink</dt><dd><span>55\u00a0% left, ok</span></dd>");
  holds(html, "<dt>Pages printed</dt><dd>1234</dd>");
  holds(html, "<dt>Read</dt><dd>from the printer itself</dd>");
  holds(html, `href="../network/#device=printer"`);
  holds(html, printer("idle"));
  assert.ok(!html.includes(`data-id="${PRINTER} `), "a printer offered a control");
});

it("opens a lock to its bolt and facts, with no entry on the network to lead to", () => {
  const html = outline({ house: fitted(), now: NOW, shown: { path: [BACK, `${BACK} bolt`] } });
  holds(html, 'class="node place lock silent open"');
  holds(html, "<dt>Battery</dt><dd>low</dd>");
  holds(html, "<dt>Keypad beeps</dt><dd>off</dd>");
  holds(html, "<dt>Auto-lock</dt><dd>off</dd>");
  holds(html, "<dt>Why</dt><dd>it didn't answer over Bluetooth</dd>");
  holds(html, '<dt>Bluetooth</dt><dd><code class="code" translate="no">02:00:00:00:00:0B</code>');
  holds(html, padlock("silent"));
  assert.ok(!html.includes("its entry on the network"), "a lock led to the network");
  holds(html, `data-line="home devices 'Back Door' lock"`);
  const front = outline({ house: fitted(), now: NOW, shown: { path: [FRONT, `${FRONT} bolt`] } });
  holds(front, "<dt>Auto-lock</dt><dd>after 30\u00a0s</dd>");
  assert.ok(!front.includes("<dt>Why</dt>"), "a lock answering said why it didn't");
});

it("keeps each value's ask on its row as JSON, and marks an unlock asked twice", () => {
  const html = outline({ house: fitted(), now: NOW, shown: { path: [FRONT, `${FRONT} bolt`] } });
  const ask = JSON.stringify({ do: "set", device: FRONT, control: "bolt", to: "unlocked" });
  holds(html, `data-ask="${ask.replaceAll('"', "&quot;")}" data-twice aria-selected="false"`);
  const hall = outline({ house: fitted(), now: NOW, shown: { path: [HALL, `${HALL} mode`] } });
  assert.ok(!hall.includes("data-twice"), "a thermostat's value was asked twice");
  holds(
    hall,
    `data-ask="${JSON.stringify({ do: "set", device: HALL, control: "mode", to: "off" }).replaceAll('"', "&quot;")}"`,
  );
});

/** A padlock's shackle, as its drawing writes it. */
const SHACKLE = /class="shackle" d="(?<d>[^"]*)"/u;

/** The shackle a padlock drawn `doing` is drawn with. */
function shackleOf(doing: "locked" | "unlocked" | "jammed"): string | undefined {
  return SHACKLE.exec(padlock(doing))?.groups?.["d"];
}

it("draws a padlock shut while locked or jammed and open while unlocked", () => {
  assert.equal(shackleOf("jammed"), shackleOf("locked"));
  assert.notEqual(shackleOf("unlocked"), shackleOf("locked"));
});

// What a device net asks itself says on its row and once open: a
// thermostat's temperature as its figure and one mark for what it's doing,
// its set point, humidity and sensors as facts; a TV's one mark, on or in
// standby; and either gone quiet, said in the page's own quiet words.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Device } from "../model.ts";
import { deviceSaid, idOf } from "../outline.ts";
import { houseOf } from "../storeys.ts";
import { drawn, pairs, row, said, UPSTAIRS } from "./drawn.ts";
import { changed, IDS, NOW, networkFrom, records, type Told } from "./house.ts";

const QUARTER_HOUR = 900;
const MAIN = idOf("storey", IDS.main);

/** The house with the thermostat's own block changed by `change`. */
function thermostat(change: { readonly [field: string]: unknown }): readonly Told[] {
  return changed(`device:${IDS.office}`, (record) => ({
    ...record,
    thermostat: { ...(record["thermostat"] as object), ...change },
  }));
}

/** The house with the TV's own block told as `television`. */
function television(told: { readonly [field: string]: unknown }): readonly Told[] {
  return changed(`device:${IDS.tv}`, (record) => ({ ...record, television: told }));
}

/** What the device `id` says on its row in the house `these` make. */
function saidOf(id: string, these: readonly Told[] = records) {
  const network = networkFrom(these);
  const device: Device | undefined = houseOf(network).byId.get(id);
  assert.ok(device, `the house holds ${id}`);
  return deviceSaid(device, network);
}

it("a thermostat's row says the temperature as its figure, what it's doing by one mark", () => {
  assert.deepEqual(saidOf(IDS.office), {
    says: "5 GHz",
    asks: "",
    whole: "",
    figure: "21.9\u00b0",
    doing: { mark: "heat", word: "heating" },
    quiet: undefined,
  });
  const by = (running: string, mode: string) =>
    saidOf(IDS.office, thermostat({ running, mode })).doing;
  assert.deepEqual(by("cooling", "cool"), { mark: "cool", word: "cooling" });
  assert.deepEqual(by("idle", "heat"), { mark: "heat-off", word: "resting" });
  assert.deepEqual(by("idle", "auto"), { mark: "heat-off", word: "resting" });
  // Resting while set to cool, its mark is the one it would cool by, unlit.
  assert.deepEqual(by("idle", "cool"), { mark: "cool-off", word: "resting" });
  assert.equal(by("defrosting", "heat"), undefined, "a word net doesn't know was drawn as one");
});

it("a thermostat that stopped answering says so with when it last did, and no figure", () => {
  const quiet = saidOf(IDS.office, thermostat({ answering: false, read_at: NOW - QUARTER_HOUR }));
  assert.deepEqual(
    [quiet.says, quiet.figure, quiet.doing, quiet.quiet],
    ["5 GHz", "", undefined, { since: NOW - QUARTER_HOUR }],
  );
  const office = row(
    drawn({ path: [UPSTAIRS] }, thermostat({ answering: false, read_at: NOW - QUARTER_HOUR })),
    idOf("device", IDS.office),
  );
  assert.equal(said(office), "Office no answer for 15 minutes \u00b7 5 GHz");
  assert.ok(!office.includes("asks"), "a thermostat gone quiet was said in gold");
});

it("a TV's row says on or standby by one mark beside its band", () => {
  assert.deepEqual(
    [saidOf(IDS.tv).says, saidOf(IDS.tv).doing],
    ["5 GHz", { mark: "screen-on", word: "on" }],
  );
  const standby = saidOf(IDS.tv, television({ power: "standby", answering: true }));
  assert.deepEqual(standby.doing, { mark: "screen-off", word: "standby" });
  const silent = saidOf(IDS.tv, television({ power: null, answering: false }));
  assert.deepEqual(
    [silent.says, silent.doing, silent.quiet],
    ["5 GHz", undefined, { since: undefined }],
  );
  // Answering with no word of its power, it is drawn as any other device.
  const unsaid = saidOf(IDS.tv, television({ power: null, answering: true }));
  assert.deepEqual([unsaid.says, unsaid.doing, unsaid.quiet], ["5 GHz", undefined, undefined]);
});

it("a thermostat's row draws its mark against its band, the mark saying its word", () => {
  const office = row(drawn({ path: [UPSTAIRS] }), idOf("device", IDS.office));
  assert.equal(said(office), "Office 5 GHz 21.9\u00b0");
  assert.ok(office.includes('role="img" aria-label="heating"'), office.slice(0, 600));
  assert.ok(office.includes('<span class="num">21.9\u00b0</span>'), office.slice(0, 600));
});

it("a thermostat opens to its target, the humidity and each sensor, as pairs", () => {
  const office = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.office)] }),
    idOf("device", IDS.office),
  );
  assert.deepEqual(pairs(office).slice(0, 4), [
    ["target", "heat to 22.0\u00b0"],
    ["humidity", "47%"],
    ["Bedroom", "20.5\u00b0, empty"],
    ["Kitchen", "22.4\u00b0, someone there"],
  ]);
  const auto = thermostat({ mode: "auto" });
  const ranged = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.office)] }, auto),
    idOf("device", IDS.office),
  );
  assert.deepEqual(pairs(ranged)[0], ["target", "auto, 20.0\u00b0 to 25.0\u00b0"]);
  const off = thermostat({ mode: "off" });
  const resting = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.office)] }, off),
    idOf("device", IDS.office),
  );
  assert.deepEqual(pairs(resting)[0], ["target", "off"]);
});

it("a thermostat opens to its place on the home page, named as this page names it", () => {
  const office = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.office)] }),
    idOf("device", IDS.office),
  );
  assert.ok(
    office.includes(
      '<a href="../home/#device=office" data-way="c">its controls on the home page <kbd>c</kbd></a>',
    ),
    office,
  );
});

it("a thermostat gone quiet opens to what it last read and when, ahead of the rest", () => {
  const quiet = thermostat({ answering: false, read_at: NOW - QUARTER_HOUR });
  const office = row(
    drawn({ path: [UPSTAIRS, idOf("device", IDS.office)] }, quiet),
    idOf("device", IDS.office),
  );
  assert.deepEqual(pairs(office).slice(0, 2), [
    ["temperature", "21.9\u00b0, read 15 minutes ago"],
    ["target", "heat to 22.0\u00b0"],
  ]);
});

it("a TV draws its one mark and opens to its power in words", () => {
  const tv = row(drawn({ path: [MAIN, idOf("device", IDS.tv)] }), idOf("device", IDS.tv));
  assert.equal(said(tv), "&lt;b&gt;Den&lt;/b&gt; TV 5 GHz");
  assert.ok(tv.includes('role="img" aria-label="on"'), tv.slice(0, 600));
  assert.deepEqual(pairs(tv)[0], ["power", "on"]);
  const quiet = television({ power: null, answering: false });
  const silent = row(drawn({ path: [MAIN] }, quiet), idOf("device", IDS.tv));
  assert.equal(said(silent), "&lt;b&gt;Den&lt;/b&gt; TV no answer \u00b7 5 GHz");
});

it("a TV opens to the app on its screen after its power, while it answers", () => {
  const netflix = { id: "3201907018807", name: "Netflix" };
  const showing = television({ power: "on", answering: true, app: netflix });
  const tv = row(drawn({ path: [MAIN, idOf("device", IDS.tv)] }, showing), idOf("device", IDS.tv));
  assert.deepEqual(pairs(tv).slice(0, 2), [
    ["power", "on"],
    ["on screen", "Netflix"],
  ]);
  const quiet = television({ power: null, answering: false, app: netflix });
  const silent = row(
    drawn({ path: [MAIN, idOf("device", IDS.tv)] }, quiet),
    idOf("device", IDS.tv),
  );
  assert.ok(!silent.includes("Netflix"), "a quiet TV opens to an old answer's app");
  const named = television({ power: "on", answering: true, app: { name: "<i>x</i>" } });
  const told = row(drawn({ path: [MAIN, idOf("device", IDS.tv)] }, named), idOf("device", IDS.tv));
  assert.deepEqual(pairs(told)[1], ["on screen", "&lt;i&gt;x&lt;/i&gt;"]);
  const unnamed = television({ power: "on", answering: true, app: { id: "111299001912" } });
  const bare = row(
    drawn({ path: [MAIN, idOf("device", IDS.tv)] }, unnamed),
    idOf("device", IDS.tv),
  );
  assert.ok(!bare.includes("on screen"), "a TV opens to an app net gave no name");
  const blank = television({ power: "on", answering: true, app: { name: "" } });
  const empty = row(drawn({ path: [MAIN, idOf("device", IDS.tv)] }, blank), idOf("device", IDS.tv));
  assert.ok(!empty.includes("on screen"), "a TV opens to an app with an empty name");
});

it("a device found by a find wears its mark beside its band", () => {
  const office = row(drawn({ query: "offi" }), idOf("device", IDS.office));
  assert.ok(office.includes('aria-label="heating"'), office.slice(0, 600));
  assert.equal(said(office), "Offi ce Upstairs \u00b7 5 GHz now");
});

it("only a device net asks itself wears a mark of what it's doing", () => {
  const upstairs = drawn({ path: [UPSTAIRS] });
  const kestrel = row(upstairs, idOf("device", IDS.kestrel));
  assert.ok(!kestrel.includes("mk doing"), "a device net asks nothing of wore a doing mark");
  const printer = row(upstairs, idOf("device", IDS.printer));
  assert.ok(!printer.includes("mk doing"), "a device net asks nothing of wore a doing mark");
});

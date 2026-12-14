// The marks as markup: a storey's windows, a device's signal, a meter and
// the modem's channels as a strip.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { stripOf } from "../line.ts";
import { doing, lineIn, meter, signal, stop, storey, strip } from "../marks.ts";
import type { Lit } from "../outline.ts";

/** Each of `mark`'s shapes of `tag`, by its attributes. */
function shapes(mark: string, tag: string): { [name: string]: string }[] {
  return [...mark.matchAll(new RegExp(`<${tag} ([^>]*)/>`, "gu"))].map(([, attributes]) =>
    Object.fromEntries(
      [...(attributes ?? "").matchAll(/(?<name>[a-z-]+)="(?<value>[^"]*)"/gu)].map((each) => [
        each.groups?.["name"] ?? "",
        each.groups?.["value"] ?? "",
      ]),
    ),
  );
}

const windows = (mark: string) => shapes(mark, "rect").filter((each) => each["class"] !== "wall");
const PLAIN = { roof: false, ground: undefined, worth: false } as const;

it("a storey draws a window for each device: lit, lit whole where busy, hollow where faint", () => {
  const drawn = windows(storey(["busy", "lit", "faint"], PLAIN));
  assert.deepEqual(
    drawn.map((each) => [each["class"], each["x"], each["y"], each["height"]]),
    [
      ["lit busy", "12.5", "16.5", "11"],
      ["lit", "20.7", "16.5", "11"],
      ["faint", "28.9", "16.5", "11"],
    ],
  );
});

it("eight to fourteen devices stand in two rows of seven, as the drawing sets them", () => {
  const drawn = windows(
    storey(
      Array.from({ length: 9 }, (): Lit => "lit"),
      PLAIN,
    ),
  );
  assert.deepEqual(
    drawn.map((each) => each["y"]),
    ["9", "9", "9", "9", "9", "9", "9", "23.5", "23.5"],
  );
  assert.equal(drawn[7]?.["x"], "12.5");
});

it("fifteen devices wrap to a third row of seven, every window inside the walls", () => {
  const drawn = windows(
    storey(
      Array.from({ length: 15 }, (): Lit => "lit"),
      PLAIN,
    ),
  );
  assert.equal(drawn.length, 15);
  const rows = [...new Set(drawn.map((each) => each["y"]))];
  assert.equal(rows.length, 3);
  assert.equal(drawn.filter((each) => each["y"] === rows[2]).length, 1);
  for (const each of drawn) {
    const [top, tall, left] = [Number(each["y"]), Number(each["height"]), Number(each["x"])];
    // The walls stand from 3 to 41 down and from 7 to 73 across.
    assert.ok(top > 3 && top + tall < 41, `a window at ${top} of ${tall} left the walls`);
    assert.ok(left > 7 && left + 5.8 < 73, `a window at ${left} left the walls`);
    assert.ok(tall >= 3, `a window ${tall} tall can't be told from a line`);
  }
});

it("forty devices still stand inside the walls", () => {
  const drawn = windows(
    storey(
      Array.from({ length: 40 }, (): Lit => "lit"),
      PLAIN,
    ),
  );
  assert.equal(drawn.length, 40);
  assert.ok(drawn.every((each) => Number(each["y"]) + Number(each["height"]) < 41));
});

it("the top storey wears the roof, the ground lies where it is told, and gold says worth a look", () => {
  const bare = storey([], PLAIN);
  assert.deepEqual(
    [bare.includes("M1 3 40 -19 79 3"), bare.includes("earth"), bare.includes("worth")],
    [false, false, false],
  );
  const top = storey([], { roof: true, ground: undefined, worth: true });
  assert.deepEqual([top.includes("M1 3 40 -19 79 3"), top.includes('class="worth"')], [true, true]);
  assert.ok(storey([], { ...PLAIN, ground: "top" }).includes('d="M0 3h7M73 3h7"'));
  assert.ok(storey([], { ...PLAIN, ground: "foot" }).includes('d="M0 41h7M73 41h7"'));
  assert.deepEqual(
    [lineIn(true).includes("worth"), lineIn(false).includes("worth")],
    [true, false],
  );
});

it("a device's mark lights as many arcs as it is heard by", () => {
  const lit = (mark: string): number =>
    shapes(mark, "path").filter((each) => each["class"] === "sig lit").length;
  assert.deepEqual([signal(0), signal(1), signal(2), signal(3)].map(lit), [0, 1, 2, 3]);
  assert.notEqual(signal("wired"), signal(0));
  assert.ok(signal(0).includes('<circle class="sig lit"'), "a device heard lost its dot");
});

it("every mark but the strip is hidden from a screen reader, since its row says it", () => {
  for (const mark of [storey(["lit"], PLAIN), lineIn(true), signal(2), meter(0.5), stop("roof")]) {
    assert.ok(mark.includes('aria-hidden="true"'), mark);
  }
});

it("what a device is doing is one mark that says its word, lit while it runs or is on", () => {
  const heating = doing({ mark: "heat", word: "heating" });
  assert.ok(heating.startsWith('<svg class="mk doing"'), heating);
  assert.ok(heating.includes('role="img" aria-label="heating"'), heating);
  assert.ok(!heating.includes("aria-hidden"), "the one mark a row says its state by was hidden");
  const lit = (mark: string) => shapes(mark, "path").map((each) => each["class"]);
  assert.deepEqual(lit(heating), ["sig lit"]);
  assert.deepEqual(lit(doing({ mark: "heat-off", word: "resting" })), ["sig"]);
  assert.ok(lit(doing({ mark: "cool", word: "cooling" })).every((each) => each === "sig lit"));
  assert.ok(lit(doing({ mark: "cool-off", word: "resting" })).every((each) => each === "sig"));
  const on = doing({ mark: "screen-on", word: "on" });
  assert.deepEqual(
    shapes(on, "rect").map((each) => each["class"]),
    ["sig lit glow"],
    "a TV that is on wasn't drawn with its screen lit",
  );
  const standby = doing({ mark: "screen-off", word: "standby" });
  assert.deepEqual(
    shapes(standby, "rect").map((each) => each["class"]),
    ["sig"],
  );
  assert.deepEqual(
    shapes(standby, "circle").map((each) => each["class"]),
    ["sig lit"],
    "a TV in standby wasn't drawn with its standby light",
  );
  assert.ok(doing({ mark: "heat", word: '<b>"x"</b>' }).includes("&lt;b&gt;&quot;x&quot;"));
});

it("a meter is filled as far as its share", () => {
  assert.deepEqual(
    shapes(meter(0.55), "rect").map((each) => [each["class"], each["width"]]),
    [
      ["rail", "60"],
      ["fill", "33"],
    ],
  );
});

/** A channel down in use, as the page reads one: numbered and narrow unless `more` says. */
const channel = (number: number | undefined, snrDb: number | undefined, more: object = {}) => ({
  channel: number,
  kind: "sc-qam",
  frequencyHz: undefined,
  powerDbmv: 2,
  snrDb,
  uncorrectable: 0,
  active: true,
  ...more,
});

it("a strip draws each channel's bar: the one losing data gold, one with no reading hollow", () => {
  const lossy = channel(16, 38);
  const bars = stripOf([channel(15, 40), lossy, channel(17, undefined)], "down", new Set([lossy]));
  const drawn = strip(bars, "3 channels down, channel 16 losing data");
  const rects = shapes(drawn, "rect");
  assert.deepEqual(
    rects.map((each) => each["class"]),
    ["ok", "bad", "none"],
  );
  const tall = rects.map((each) => Number(each["height"]));
  assert.ok((tall[1] ?? 0) > (tall[0] ?? 0), "the channel losing data didn't stand out");
  assert.ok(
    (tall[2] ?? 99) < (tall[0] ?? 0),
    "a channel with no reading stood as tall as one read",
  );
  // Every bar stands on the strip's foot, 16 units down.
  for (const each of rects.slice(0, 2)) {
    assert.equal(Number(each["y"]) + Number(each["height"]), 16);
  }
  assert.ok(drawn.includes('role="img" aria-label="3 channels down, channel 16 losing data"'));
  assert.ok(drawn.includes("--bars: 3"));
});

it("a wide channel's bar takes two narrow ones' room, and the strip is as wide as its bars", () => {
  const wide = (frequencyHz: number, snrDb: number | undefined) =>
    channel(undefined, snrDb, { kind: "ofdm", frequencyHz });
  const bars = stripOf(
    [channel(1, 40), wide(455_600_000, 43), wide(663_000_000, undefined)],
    "down",
  );
  const drawn = strip(bars, "3 channels down");
  assert.deepEqual(
    shapes(drawn, "rect").map((each) => [each["class"], each["x"], each["width"]]),
    [
      ["ok", "0", "2.6"],
      ["ok", "4", "6.6"],
      ["none", "12.3", "6"],
    ],
  );
  assert.ok(drawn.includes('viewBox="0 0 20 16"') && drawn.includes("--bars: 5"), drawn);
});

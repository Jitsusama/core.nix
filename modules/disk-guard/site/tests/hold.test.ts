// The hold as the disk's page draws it: each row stowed as a crate whose
// area is its share of the disk, and the drawing made of them, wide and
// narrow. The day drawn here is day.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { frameFor, HOLD, holdOf, stowed } from "../hold.ts";
import { GIB, nameless, read, since, theDay, told } from "./day.ts";

/** A hold as wide and as tall as the wide drawing's. */
const WIDE = 624;
const TALL = HOLD.tall;

/** The day's disk with `used` bytes in use. */
function using(used: number) {
  return read(told({ used_bytes: used, free_bytes: 952.9 * GIB - used }));
}

/** The load line's path, as the drawing writes it across a hold. */
const LOAD_LINE = /class="load-line" d="M[\d.]+ ([\d.]+)H/u;
/** The top of each crate's box, as the drawing writes it. */
const BOX_TOP = /<rect class="box" x="[\d.]+" y="([\d.]+)"/gu;

/** Where the load line is drawn across a wide hold, from its path. */
function lineAt(drawn: string): number {
  return Number(LOAD_LINE.exec(drawn)?.[1]);
}

/** Where the lower of the two lines of `name`'s label stands in a drawing, from its figure. */
function labelAt(drawn: string, name: string): number {
  const label = new RegExp(
    `y="([\\d.]+)">${name}</text><text class="note"[^>]* y="([\\d.]+)"`,
    "u",
  );
  return Number(label.exec(drawn)?.[2]);
}

/** What the open hold says of `what`, as the drawing writes it: where, then how much. */
function saidOf(what: string): RegExp {
  return new RegExp(
    `<text class="note" x="[\\d.]+" y="([\\d.]+)" text-anchor="middle">[^<]* <tspan class="name">${what}`,
    "u",
  );
}

/** The line the words for what has gone stand on in a drawing, or nothing where it says none. */
function goneAt(drawn: string): number | undefined {
  const y = saidOf("gone").exec(drawn)?.[1];
  return y === undefined ? undefined : Number(y);
}

/** The line the words for what's open stand on in a drawing that says them. */
function openAt(drawn: string): number {
  return Number(saidOf("open").exec(drawn)?.[1]);
}

/** Where the water stands in a drawing of `account`: the top of what the disk has in use. */
function waterOf(account: { readonly used: number; readonly size: number }): number {
  return HOLD.over + HOLD.tall * (1 - account.used / account.size);
}

/** The day's disk `full` of its size, Joel's line at `line` of it and the guard's at `budget`. */
function standing(full: number, line: number, budget = 0.25) {
  const day = theDay();
  const size = day["size_bytes"] as number;
  const marks: { readonly [on: string]: number } = { healthy: line, used: budget };
  const budgets = (day["budgets"] as { on: string }[]).map((held) => {
    const share = marks[held.on];
    return share === undefined ? held : { ...held, budget_bytes: share * size };
  });
  return read(told({ used_bytes: full * size, free_bytes: (1 - full) * size, budgets }));
}

/** Each line of words a drawing writes: its voice, the line it stands on, and what it says. */
const WORDS = /<text class="(name|note)"[^>]* y="([\d.]+)"[^>]*>([^<]*)/gu;
/** How far over its line the letters of each voice reach, as a browser boxes them. */
const REACH: { readonly [voice: string]: number } = { name: 14, note: 12 };

/** The top of the highest word in a drawing, with what it says. */
function highest(drawn: string): readonly [number, string] {
  const tops = [...drawn.matchAll(WORDS)].map(
    ([, voice = "", y, said = ""]): readonly [number, string] => [
      Number(y) - (REACH[voice] ?? 0),
      said,
    ],
  );
  return tops.reduce((one, other) => (other[0] < one[0] ? other : one));
}

/** Whether two measures agree to within a hundredth of a pixel. */
function near(one: number, other: number): boolean {
  return Math.abs(one - other) < 0.01;
}

it("each crate's area is its share of the disk, so the cargo is to scale", () => {
  const account = read();
  const crates = stowed(account, WIDE, TALL);
  const perByte = (WIDE * TALL) / account.size;
  const astray = crates.filter((crate) => !near(crate.wide * crate.tall, crate.holds * perByte));
  assert.deepEqual(astray, [], "every crate's area should be its bytes at the hold's scale");
  assert.equal(
    crates.length,
    account.cargo.filter((row) => row.holds > 0).length,
    "every row that holds anything should be a crate",
  );
});

it("the cargo stands from the keel up to where the disk's use is, inside the hold", () => {
  const account = read();
  const crates = stowed(account, WIDE, TALL);
  const top = Math.min(...crates.map((crate) => crate.y));
  assert.ok(
    near(top, TALL * (1 - account.used / account.size)),
    `the cargo's top should stand where the disk's use is, not at ${top}`,
  );
  const outside = crates.filter(
    (crate) =>
      crate.x < -0.01 || crate.x + crate.wide > WIDE + 0.01 || crate.y + crate.tall > TALL + 0.01,
  );
  assert.deepEqual(outside, [], "no crate should stand outside the hold");
});

it("once more has gone than the count knows, the cargo stands at the water and never over it", () => {
  const account = read(told(since(-100 * GIB)));
  const water = TALL * (1 - account.used / account.size);
  const crates = stowed(account, WIDE, TALL);
  const top = Math.min(...crates.map((crate) => crate.y));
  assert.ok(near(top, water), `the cargo's top should stand at the water, ${water}, not at ${top}`);
  const perByte = (WIDE * TALL) / account.size;
  const whole = crates.reduce((sum, crate) => sum + crate.wide * crate.tall, 0);
  assert.ok(
    near(whole, account.used * perByte),
    "the crates together should fill what the disk has in use, and no more",
  );
  const drawn = holdOf(account, 960, null);
  const tops = [...drawn.matchAll(BOX_TOP)].map((box) => Number(box[1]));
  const level = HOLD.over + water;
  assert.ok(
    tops.length === 20 && tops.every((y) => y >= level - 0.01),
    `no crate should be drawn over the water at ${level}, as one at ${Math.min(...tops)} is`,
  );
  assert.ok(
    drawn.includes('>100.0 GiB <tspan class="name">gone since the count</tspan>'),
    "the hold should say what has gone since the count",
  );
  assert.ok(
    !holdOf(read(), 960, null).includes("gone since"),
    "and say nothing of it while the count fits",
  );
});

it("the filesystem's own lies across the keel, and the largest class lowest over it", () => {
  const account = read();
  const [ballast, lowest] = stowed(account, WIDE, TALL);
  assert.deepEqual(
    [ballast?.ballast, ballast?.x, ballast && near(ballast.wide, WIDE)],
    [true, 0, true],
    "the ballast should span the hold at its foot",
  );
  assert.ok(
    ballast !== undefined && near(ballast.y + ballast.tall, TALL),
    "the ballast should rest on the keel",
  );
  assert.deepEqual(
    [lowest?.name, lowest && ballast && near(lowest.y + lowest.tall, ballast.y)],
    ["the yard's git store", true],
    "the class holding most should stand lowest, on the ballast",
  );
});

it("a crate says how much of it is past its own line, from nothing to all", () => {
  const account = read();
  const past = new Map(stowed(account, WIDE, TALL).map((crate) => [crate.name, crate.past]));
  assert.ok(near(past.get("rest of home") ?? 0, 79.2 / 91.2), "most of the rest of home is past");
  assert.equal(past.get("Nix store"), 0, "a class within its line has nothing past it");
  assert.equal(past.get("the filesystem's own"), 0, "what's held to no line has nothing past it");
});

it("the wide drawing says what's in the hold, what's open and Joel's line beside the hull", () => {
  const drawn = holdOf(read(), 960, null);
  for (const words of ["in the hold", "659.4 GiB", "293.5 GiB", "your line", "667.0 GiB · 70%"]) {
    assert.ok(drawn.includes(words), `the wide drawing should say ${words}`);
  }
  assert.ok(drawn.includes("the guard&#39;s budget"), "the guard's budget is said, quietly");
  assert.ok(drawn.includes('class="load-line"'), "Joel's line should be drawn across the hold");
  assert.equal(
    frameFor(960).narrow,
    false,
    "960 pixels is wide enough for figures beside the hull",
  );
});

it("the narrow drawing keeps Joel's line inside the hull and lets the other figures go", () => {
  const drawn = holdOf(read(), 358, null);
  assert.ok(drawn.includes("your line"), "the line keeps its name inside the open hold");
  assert.ok(
    !drawn.includes("in the hold"),
    "there's no room beside a narrow hull for the water's figure",
  );
  assert.ok(
    !drawn.includes("the guard&#39;s budget"),
    "the older mark keeps its tick and loses its words",
  );
  assert.ok(drawn.includes('class="old-line"'), "the older mark is still drawn");
  const frame = frameFor(358);
  assert.ok(
    frame.x - HOLD.skin >= 0 && frame.x + frame.wide + HOLD.skin <= 358,
    "the hull should stand inside the drawing at a phone's width",
  );
});

it("a crate's name is drawn only where it fits, and always as words", () => {
  // Short enough to fit the crate it names, so it is drawn, and as an attribute's value too.
  const hostile = '<b id="x">&</b>';
  const day = theDay();
  const classes = (day["classes"] as { name: string }[]).map((each) =>
    each.name === "swap files" ? { ...each, name: hostile } : each,
  );
  const drawn = holdOf(read(told({ classes })), 960, null);
  // A name as the words of a text element, which a crate's data-key is not.
  const named = (name: string): boolean => drawn.includes(`>${name}</text>`);
  assert.ok(named("the yard&#39;s git store"), "a name that fits its crate is drawn in it");
  assert.ok(drawn.includes('<text class="note"') && named("143.3"), "with what it holds");
  assert.ok(
    named("&lt;b id=&quot;x&quot;&gt;&amp;&lt;/b&gt;"),
    "a name that is markup is drawn too, as the words it is",
  );
  assert.ok(!drawn.includes("<b"), "a class's name should never be drawn as markup");
  assert.ok(
    !drawn.includes('id="x"'),
    "nor should its quote close the attribute a crate keeps its key in",
  );
  assert.ok(!named("package stores"), "a crate too small for its name has none");
  assert.ok(
    drawn.includes('data-key="class:package stores"'),
    "though it is still a crate, by its key",
  );
  const unnamed = holdOf(read(told(nameless(["rest of home"]))), 960, null);
  assert.ok(
    unnamed.includes(">a class</text>") && unnamed.includes(">not named</text>"),
    "a class told with no name is a crate under the page's words for it",
  );
});

it("the crate of the row the keys are on is marked, and only it", () => {
  const drawn = holdOf(read(), 960, "class:Nix store");
  assert.equal(drawn.match(/class="crate on"/gu)?.length, 1, "one crate should be marked");
  assert.ok(
    drawn.includes('<g class="crate on" data-key="class:Nix store">'),
    "the marked crate should be the cursor's",
  );
});

it("a disk held to no line is drawn with none", () => {
  const unheld = holdOf(read(told({ budgets: null, budgets_unread: true })), 960, null);
  assert.ok(!unheld.includes("load-line"), "with no line read, none is drawn");
});

it("the line's figure stands over the line, and under it where the water would cross it there", () => {
  const under = holdOf(read(), 960, null);
  assert.ok(
    labelAt(under, "your line") < lineAt(under),
    "with the water under the line, its figure stands over it",
  );
  // At 700 GiB the water stands some eight pixels over the line, where its waves would
  // run through a figure set over the line.
  const just = holdOf(using(700 * GIB), 960, null);
  assert.ok(
    labelAt(just, "your line") - 16 > lineAt(just),
    `a disk just past its line should have both lines of the figure under the line at ${lineAt(just)}`,
  );
  const well = holdOf(using(900 * GIB), 960, null);
  assert.ok(
    labelAt(well, "your line") < lineAt(well),
    "with the water well over the line, its figure stands over the line again",
  );
});

it("the guard's budget gives its words up to the water's where they would meet", () => {
  assert.ok(
    holdOf(read(), 960, null).includes("the guard&#39;s budget"),
    "far from the water, the older mark is named",
  );
  // The guard's budget is 233 GiB, so at 240 GiB the water's own figure stands where
  // the mark's words would.
  const close = holdOf(using(240 * GIB), 960, null);
  assert.ok(!close.includes("the guard&#39;s budget"), "near the water, its words give way");
  assert.ok(close.includes('class="old-line"'), "while its mark is still drawn");
});

it("no word of the wide drawing stands over the hull's rail, however full the disk", () => {
  // The room over the rail is the disks' row's, and past it is the head's.
  const rail = HOLD.over - HOLD.rail;
  for (const full of [0.5, 0.692, 0.85, 0.888, 0.89, 0.9, 0.95, 0.97, 0.995, 1]) {
    for (const line of [0.7, 0.85, 0.888, 0.89, 0.9, 0.95, 0.97, 1]) {
      // At the least width the figures stand beside the hull at, and at the column's.
      for (const wide of [HOLD.wide, 960]) {
        const drawn = holdOf(standing(full, line, 0.8), wide, null);
        const [top, said] = highest(drawn);
        assert.ok(
          top >= rail,
          `${full} full, the line at ${line}: "${said}" is ${top.toFixed(1)} px down, over the rail`,
        );
        for (const words of ["in the hold", "your line"]) {
          assert.ok(drawn.includes(words), `${full} full, the line at ${line}: ${words} is said`);
        }
      }
    }
  }
});

it("the water's figure stands under its swell where over the water it would pass the rail", () => {
  const low = standing(0.88, 0.7);
  assert.ok(
    labelAt(holdOf(low, 960, null), "in the hold") < waterOf(low),
    "while there is room under the rail, what's in the hold is said over the water",
  );
  for (const full of [0.95, 0.995, 1]) {
    const account = standing(full, 0.7);
    const drawn = holdOf(account, 960, null);
    // The swell's last line is 14 under the water's, and a name reaches 30 over its figure.
    assert.ok(
      labelAt(drawn, "in the hold") - 30 > waterOf(account) + 14,
      `at ${full} full, what's in the hold should be said under the swell`,
    );
    assert.ok(
      labelAt(drawn, "in the hold") < HOLD.over + HOLD.tall,
      "and inside the drawing, over the keel",
    );
  }
});

it("the line's figure stands under a line too high to write over, clear of the water", () => {
  // A line at 95% is 12 px under the deck: over it, its name would stand over the rail.
  const far = holdOf(standing(0.5, 0.95), 960, null);
  assert.equal(
    labelAt(far, "your line"),
    lineAt(far) + 34,
    "with the water far under it, the figure stands under the line",
  );
  // At 85% the water's waves run where words under the line would stand.
  const crossed = standing(0.85, 0.95);
  const under = holdOf(crossed, 960, null);
  assert.ok(
    labelAt(under, "your line") - 30 > waterOf(crossed) + 14,
    "with the water just under the line, the figure stands under the swell",
  );
  // Past the line, the water is over it and the figure under it, as on any day.
  const past = holdOf(standing(0.995, 0.97), 960, null);
  assert.equal(labelAt(past, "your line"), lineAt(past) + 34, "a disk past it says it under it");
});

it("the guard's budget gives its words up to the water's under the swell too", () => {
  // At 95% the water's figure is under its swell, from 20 to 53 px under the water.
  const level = waterOf(standing(0.95, 0.7));
  const share = (under: number): number => 1 - (level + under - HOLD.over) / HOLD.tall;
  const meets = holdOf(standing(0.95, 0.7, share(60)), 960, null);
  assert.ok(!meets.includes("the guard&#39;s budget"), "a mark 60 px under the water gives way");
  assert.ok(meets.includes('class="old-line"'), "while its mark is still drawn");
  const clear = holdOf(standing(0.95, 0.7, share(80)), 960, null);
  assert.ok(clear.includes("the guard&#39;s budget"), "and one 80 px under it is named");
});

it("what has gone since the count is said only where its words stand clear", () => {
  const day = theDay();
  const size = day["size_bytes"] as number;
  /** The day's disk with `share` of it in use, twenty GiB gone since the count. */
  const cleared = (share: number, more: { readonly [field: string]: unknown } = {}) =>
    read(
      told({
        used_bytes: share * size,
        free_bytes: (1 - share) * size,
        divided_bytes: (day["divided_bytes"] as number) - 20 * GIB,
        ...more,
      }),
    );
  // A hundred GiB gone leaves the water well under the line: the words stand between them.
  const far = holdOf(read(told(since(-100 * GIB))), 960, null);
  assert.ok((goneAt(far) ?? 0) - 12 > lineAt(far), "the first place is under your line");
  // Twenty GiB gone leaves it seven pixels under the line, where no line of words fits.
  const close = read(told(since(-20 * GIB)));
  const tight = holdOf(close, 960, null);
  const at = goneAt(tight) ?? Number.NaN;
  assert.ok(
    at + 4 < lineAt(tight) && at + 4 < waterOf(close),
    `with no room under the line, the words should stand over it and the water, not at ${at}`,
  );
  assert.ok(at > openAt(tight), "which is under what's open");
  // At 84% full the open hold has room for what's open and for nothing under or over it.
  const full = holdOf(cleared(0.84), 960, null);
  assert.ok(full.includes(">open<"), "a hold with thirty-seven pixels open says so");
  assert.equal(goneAt(full), undefined, "and says nothing of what has gone, with nowhere clear");
  // A line at 75% with the water sixteen pixels under it: under what's open would cross the
  // line, so the words stand over what's open; in a narrow hold the line's own words stand
  // there, and the hold says nothing.
  const budgets = (day["budgets"] as { on: string }[]).map((held) =>
    held.on === "healthy" ? { ...held, budget_bytes: 0.75 * size } : held,
  );
  const crossed = cleared(0.68, { budgets });
  const wide = holdOf(crossed, 960, null);
  assert.ok(
    (goneAt(wide) ?? Number.NaN) < openAt(wide),
    `where under what's open would cross the line, the words stand over it at ${openAt(wide)}`,
  );
  const narrow = holdOf(crossed, 358, null);
  assert.ok(narrow.includes(">open<") && narrow.includes("your line"), "a narrow hold says both");
  assert.equal(goneAt(narrow), undefined, "and never sets what has gone across the line's words");
});

it("what's open is said in the open hold only while the hold has room for the words", () => {
  assert.ok(holdOf(using(800 * GIB), 960, null).includes(">open<"), "an open hold says so");
  assert.ok(
    !holdOf(using(940 * GIB), 960, null).includes(">open<"),
    "a hold with three pixels open has no room for the words",
  );
  assert.ok(
    !holdOf(using(800 * GIB), 358, null).includes(">open<"),
    "nor has a narrow hold, where the words stand under the deck, with thirty-seven",
  );
});

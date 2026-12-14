// The balance drawn as a figure: its one short sentence, a line for each
// machine that takes work with its load, its cells and what is held of it,
// the machine over said once however many have room, a fleet's fifty
// machines kept to twelve lines with the rest counted, and the markup that
// draws it, every stranger's word made safe and each line said in words to
// a screen reader.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Now } from "../model.ts";
import { reading } from "./reading.ts";

// The figure is new to the page: where there is none, each case here says so.
const loads = await import("../loads.ts").catch(() => undefined);
const NONE = "the page draws no figure of the balance";

/** A machine's share of the work as the balance reads it: loaded as said, with room. */
const share = (load: number | null, more: object = {}) => ({
  busy: 3,
  idle: 1,
  load,
  over: false,
  room: true,
  ready: true,
  ...more,
});

/** A machine the balance reads. */
const machine = (name: string, load: number | null, more: object = {}) => ({
  name,
  state: "ready",
  share: share(load, more),
});

const LONG = "kestrel-long-name-0123456789";
const three = [
  machine("kestrel", 0.4),
  machine("osprey", 1.04, { busy: 9, idle: 4, over: true, room: false }),
  machine(LONG, 0.62, { busy: 1, idle: 12, room: false }),
];

/** A reading of `machines` whose balance holds `held`. */
const read = (machines: Now["machines"], held: readonly object[] = []): Now =>
  reading({
    machines,
    balance: { measures: "balance/2", at: "2026-12-12T00:11:00Z", imbalance: 0.3, held },
  });

/** A text made safe as the page makes one, told from one left as written. */
const safe = (words: string): string => words.replaceAll("<", "&lt;").replaceAll('"', "&quot;");

it("draws no figure where the balance service reads nothing", () => {
  assert.ok(loads, NONE);
  assert.equal(loads.loadsOf(reading({ machines: three })), null);
});

it("says an even balance in a word, with a line for each machine, the most loaded first", () => {
  assert.ok(loads, NONE);
  const figure = loads.loadsOf(read(three));
  assert.deepEqual([figure?.says, figure?.uneven, figure?.notes], ["even", false, []]);
  assert.deepEqual(
    figure?.loads.map((each) => [each.name, each.percent, each.busy, each.idle, each.over]),
    [
      ["osprey", 104, 9, 4, true],
      [LONG, 62, 1, 12, false],
      ["kestrel", 40, 3, 1, false],
    ],
  );
  assert.deepEqual(figure?.facts, ["read at 00:11"], "when it was read is said once, the last");
});

it("says what is uneven in the fewest words, never the flags joined", () => {
  assert.ok(loads, NONE);
  const hot = (name: string, cool: string) => ({ flag: "hot_while_cool", hot: name, cool });
  const said = (held: readonly object[]) => loads.loadsOf(read(three, held))?.says;
  assert.deepEqual(
    [
      said([hot("osprey", "kestrel")]),
      said([hot("osprey", "kestrel"), hot("osprey", LONG), hot(LONG, "kestrel")]),
      said([hot("osprey", "kestrel"), { flag: "stranded", machine: LONG, spent: "memory" }]),
      said([
        { flag: "stale", machine: "kestrel" },
        { flag: "stale", machine: LONG },
      ]),
      said([{ flag: "imbalanced" }, { flag: "imbalanced" }]),
      said([{ flag: "too_many_moves" }, hot("osprey", "kestrel")]),
    ],
    [
      "1 machine over its share",
      "2 machines over their share",
      "1 machine over its share, 1 stranded",
      "2 machines stale",
      "loads uneven",
      "1 machine over its share, too many moves",
    ],
  );
});

it("sets what is held of a machine under its line, a sentence a flag, the machine over said once", () => {
  assert.ok(loads, NONE);
  const figure = loads.loadsOf(
    read(three, [
      { flag: "hot_while_cool", hot: "osprey", cool: "kestrel" },
      { flag: "hot_while_cool", hot: "osprey", cool: LONG },
      { flag: "stranded", machine: LONG, spent: "memory" },
      { flag: "stale", machine: LONG },
      { flag: "stranded", machine: "kestrel", spent: "processor" },
      { flag: "imbalanced" },
      { flag: "stale", machine: "heron" },
    ]),
  );
  assert.deepEqual(
    figure?.loads.map((each) => [each.name, each.held]),
    [
      ["osprey", ["over while 2 machines have room"]],
      [
        LONG,
        [
          "its memory is nearly all used while its processors idle",
          "its facts are too old to place by",
        ],
      ],
      ["kestrel", ["its processors are spent while half its memory or more is free"]],
    ],
  );
  assert.deepEqual(
    figure?.notes,
    [
      "the machines' loads are uneven, so new work leans to the least loaded",
      "heron: its facts are too old to place by",
    ],
    "what is held of the realm, and of a machine with no line, stands under the lines",
  );
  const one = loads.loadsOf(read(three, [{ flag: "hot_while_cool", hot: "osprey", cool: LONG }]));
  assert.deepEqual(one?.loads[0]?.held, [`over while ${LONG} has room`]);
});

it("keeps a fleet's figure to twelve lines, the marked first, and counts the rest", () => {
  assert.ok(loads, NONE);
  const lent = Array.from({ length: 50 }, (_, at) =>
    machine(`tern-lent-for-an-hour-${String(at).padStart(2, "0")}`, at / 100),
  );
  const gone = [machine("gull", null, { ready: false, room: false })];
  const home = machine("skiff", 0.93, { over: true, room: false });
  const held = [
    ...lent.map(({ name }) => ({ flag: "hot_while_cool", hot: "skiff", cool: name })),
    { flag: "stale", machine: "tern-lent-for-an-hour-03" },
  ];
  const figure = loads.loadsOf(read([...lent, ...gone, home], held));
  assert.equal(figure?.says, "1 machine over its share, 1 stale");
  assert.deepEqual(
    figure?.loads.map((each) => [each.name.slice(-2), each.percent]),
    [
      ["ff", 93],
      ["03", 3],
      ...[49, 48, 47, 46, 45, 44, 43, 42, 41, 40].map((at) => [String(at), at]),
    ],
    "the machine over, then one held, then the most loaded, twelve in all",
  );
  assert.deepEqual(figure?.loads[0]?.held, ["over while 50 machines have room"]);
  assert.deepEqual(figure?.facts, [
    "39 more machines, none past 39%",
    "1 machine takes no work",
    "read at 00:11",
  ]);
});

it("draws a line for every machine marked, though more than twelve are", () => {
  assert.ok(loads, NONE);
  const many = Array.from({ length: 15 }, (_, at) => machine(`wren${at}`, 0.5));
  const held = many.map(({ name }) => ({ flag: "stale", machine: name }));
  const figure = loads.loadsOf(read([...many, machine("gull", 0.1)], held));
  assert.equal(figure?.loads.length, 15);
  assert.deepEqual(figure?.facts.slice(0, 1), ["1 more machine, none past 10%"]);
});

it("draws a machine that says no load with an empty bar and no figure for it", () => {
  assert.ok(loads, NONE);
  const figure = loads.loadsOf(read([machine("heron", null)]));
  assert.deepEqual(
    figure?.loads.map((each) => each.percent),
    [null],
  );
  const markup = loads.loadsDrawn(
    figure ?? { says: "", uneven: false, loads: [], notes: [], facts: [] },
    safe,
  );
  assert.ok(markup.includes('<span class="sr">heron, its load not said, 3 cells busy and 1 idle'));
  assert.ok(markup.includes('<path class="held" d="M0 2h0"/>'), markup);
  assert.ok(markup.includes('<span class="n"></span>'), markup);
});

it("draws each line a bar of its load against its room, its figures, and one word where it is over", () => {
  assert.ok(loads, NONE);
  const figure = loads.loadsOf(
    read(three, [{ flag: "hot_while_cool", hot: "osprey", cool: LONG }]),
  );
  assert.ok(figure);
  const markup = loads.loadsDrawn(figure, safe);
  const [over, quiet] = markup.split("</li>");
  assert.ok(over?.startsWith('<ul class="loads"><li class="load over">'), markup);
  assert.ok(
    over?.includes(
      '<span class="name code" translate="no">osprey</span>' +
        '<svg class="bar" viewBox="0 0 100 4" preserveAspectRatio="none">' +
        '<path d="M0 2h100"/><path class="held" d="M0 2h100"/></svg>',
    ),
    "a load past its room fills the bar and no more",
  );
  assert.ok(
    over?.includes(
      '<span class="n">104%</span><span class="n">9 <i>busy</i></span>' +
        '<span class="n">4 <i>idle</i></span><span class="word">over</span>',
    ),
    over,
  );
  assert.ok(quiet?.startsWith('<li class="load">'), "a machine that isn't over wears no mark");
  assert.ok(quiet?.includes('<path class="held" d="M0 2h62"/>'), quiet);
  assert.ok(quiet?.includes('<span class="word"></span>'), "nor any word");
  assert.equal(markup.split('class="word">over<').length - 1, 1, "one word, of the one over");
});

it("says each machine's line in words to a screen reader, and hides what is drawn of it", () => {
  assert.ok(loads, NONE);
  const figure = loads.loadsOf(
    read(three, [{ flag: "hot_while_cool", hot: "osprey", cool: LONG }]),
  );
  assert.ok(figure);
  const markup = loads.loadsDrawn(figure, safe);
  assert.ok(
    markup.includes(
      '<span class="sr">osprey, 104 of 100, over its share, 9 cells busy and 4 idle</span>' +
        '<span class="seen" aria-hidden="true">',
    ),
    markup,
  );
  assert.ok(markup.includes(`<span class="sr">${LONG}, 62 of 100, 1 cell busy and 12 idle</span>`));
  assert.ok(
    markup.includes(`</span><span class="why">over while ${LONG} has room</span></li>`),
    "what is held of it stands under its line, read as it is written",
  );
});

it("sets a machine's name and a flag's words as text, never as markup", () => {
  assert.ok(loads, NONE);
  const odd = '<b>tern</b>"';
  const figure = loads.loadsOf(
    read(
      [machine(odd, 0.2), machine("kestrel", 0.1)],
      [
        { flag: "hot_while_cool", hot: "kestrel", cool: odd },
        { flag: "<i>new</i>", machine: odd },
        { flag: "<u>realm</u>" },
      ],
    ),
  );
  assert.ok(figure);
  const markup = loads.loadsDrawn(figure, safe);
  for (const tag of ["<b>", "<i>new", "<u>", 'tern</b>"']) {
    assert.ok(!markup.includes(tag), `${tag} is written as markup: ${markup}`);
  }
  assert.ok(markup.includes('<li class="note">&lt;u>realm&lt;/u></li>'), markup);
  assert.ok(markup.includes("over while &lt;b>tern&lt;/b>&quot; has room"), markup);
});

it("draws a count of cells that is no number as none, never as markup", () => {
  assert.ok(loads, NONE);
  const odd = "<img src=x>";
  const figure = loads.loadsOf(read([machine("kestrel", 0.2, { busy: odd, idle: [odd] })]));
  assert.ok(figure);
  assert.deepEqual(
    figure.loads.map((each) => [each.busy, each.idle]),
    [[0, 0]],
    "a count a reading gives as text or a list is a stranger's word, and counts nothing",
  );
  const markup = loads.loadsDrawn(figure, safe);
  assert.ok(!markup.includes("<img"), `a count is written as markup: ${markup}`);
  assert.ok(markup.includes("kestrel, 20 of 100, 0 cells busy and 0 idle"), markup);
});

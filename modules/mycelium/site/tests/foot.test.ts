// The one small line at the map's foot: reaching until the web is drawn,
// then how many cells and pairs, how many need him and when it was read;
// and, only while it is so, a machine or a builder in trouble and that the
// realm is out of balance. The words are written out whole.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Standing } from "../../../local-sites/kit/feed.ts";
import { clockTime } from "../../../local-sites/kit/status.ts";
import { footOf, footWords, needsWords, type Told, troublesOf, troubleWords } from "../foot.ts";
import type { Now } from "../model.ts";
import { webOf } from "../web.ts";
import { realm } from "./realm.ts";

const drawn = realm();
const web = webOf(drawn.now);
assert.ok(web);

const SINCE = Date.parse("2026-12-12T00:10:00Z");
const live: Standing = { state: "live", since: SINCE };
const READ = `read ${clockTime(Date.parse(drawn.now.at))}`;

/** What the foot is told of a page drawn live, but for what `more` says. */
const told = (more: Partial<Told> = {}): Told => ({
  now: drawn.now,
  web,
  standing: live,
  home: undefined,
  unread: [],
  tieless: false,
  note: "",
  ...more,
});

it("says how many cells and pairs, how many need him, and when it was read", () => {
  const foot = footOf(told());
  assert.deepEqual(
    [foot.state, foot.lead, foot.pairs, foot.needs, foot.read],
    ["live", "243 cells", `${web.pairs.length} pairs talking`, 3, READ],
  );
  assert.equal(
    footWords(foot),
    `243 cells · ${web.pairs.length} pairs talking · 3 need you · ${READ}`,
    "the receptors and the husks aren't counted as cells",
  );
});

it("says it is reaching until the web is drawn, whose node once the page is told", () => {
  const reaching = footOf(told({ now: undefined, web: undefined, standing: undefined }));
  assert.deepEqual(
    [reaching.state, footWords(reaching)],
    ["connecting", "Reaching this machine's node."],
  );
  const unlaid = footOf(told({ web: undefined, home: "kestrel" }));
  assert.equal(footWords(unlaid), "Reaching kestrel's node.", "live, and the web not laid out yet");
});

it("says once, in plain words, that a node too old to tell its ties gives no map, and not that it is reaching", () => {
  const old = footOf(told({ web: undefined, tieless: true }));
  assert.deepEqual(
    [old.state, footWords(old)],
    ["broken", "No map can be drawn: this machine's node is too old to say who talks with whom."],
    "it has stopped, so it stands as broken, and says nothing of reaching",
  );
  assert.equal(
    footWords(footOf(told({ web: undefined, tieless: true, home: "kestrel" }))),
    "No map can be drawn: kestrel's node is too old to say who talks with whom.",
  );
  assert.equal(
    footWords(footOf(told({ tieless: true }))).includes("too old"),
    false,
    "a web already drawn is said as it stands",
  );
});

it("says why it isn't live, in the kit's words, drawn or not", () => {
  const stale: Standing = {
    state: "stale",
    since: SINCE,
    reason: "the sites' server can't be reached",
  };
  const since = clockTime(SINCE);
  const why = `Not live since ${since}: the sites' server can't be reached. This is how it stood then. Trying again.`;
  assert.equal(footWords(footOf(told({ now: undefined, web: undefined, standing: stale }))), why);
  const foot = footOf(told({ standing: stale }));
  assert.deepEqual([foot.state, foot.read], ["stale", why]);
  const broken: Standing = { state: "broken", since: SINCE, reason: "no node answers" };
  assert.equal(
    footOf(told({ standing: broken })).read,
    `Not live since ${since}: no node answers. This is how it stood then.`,
  );
});

it("says what the watches couldn't read, and what the page last had to say", () => {
  const foot = footOf(
    told({ unread: ["cell: a line that isn't JSON"], note: "Nothing above it." }),
  );
  assert.equal(foot.read, `${READ} Couldn't read: cell: a line that isn't JSON.`);
  assert.ok(footWords(foot).endsWith(" · Nothing above it."));
});

// With a machine that wants tending and a realm out of balance said, "Names hidden." after
// them ran a fleet's line to a second at a desk.
it("says what the page last had to say in the place of how many pairs talk", () => {
  const foot = footOf(told({ note: "Names hidden." }));
  assert.equal(foot.pairs, "", "a note stands beside how many pairs talk");
  assert.equal(footWords(foot), `243 cells · 3 need you · ${READ} · Names hidden.`);
  assert.equal(footOf(told()).pairs, `${web.pairs.length} pairs talking`, "and comes back after");
});

it("counts how many need him in the words its link says", () => {
  assert.deepEqual([needsWords(1), needsWords(3)], ["1 needs you", "3 need you"]);
  const none = footOf(told({ web: webOf({ ...drawn.now, cells: [], ties: [] }) }));
  assert.equal(footWords(none), `0 cells · 0 pairs talking · ${READ}`);
});

/** The realm with `machines`, `builders` and a balance holding `held`. */
const with_ = (more: Partial<Now>): Now => ({ ...drawn.now, ...more });

it("says nothing of machines and builders while none is in trouble", () => {
  const well = with_({
    machines: [{ name: "kestrel", state: "ready", pressure: { cpu: 90, memory: 10, io: 0 } }],
    builders: [
      { name: "tern", state: "running", systems: [], jobs: 4, lent: true, said: null },
      { name: "gull", state: "unknown", systems: [], jobs: 2, lent: false, said: null },
      { name: "wren", state: "not running", systems: [], jobs: 2, lent: true, said: null },
    ],
  });
  assert.deepEqual(troublesOf(well), []);
  assert.deepEqual(footOf(told({ now: well })).troubles, []);
});

/** A builder that didn't answer when last reached. */
const tern = {
  name: "tern",
  state: "not answering",
  systems: [],
  jobs: 16,
  lent: true,
  said: "timed out",
};

// "there is a ton of red text on the bottom": a lent machine's 37 characters and why, in the
// ink of trouble, were most of the foot. The line counts, and the row it leads to says why.
it("counts a machine that wants tending and a builder that didn't answer in one quiet phrase, each said with why where it is rested on", () => {
  const troubled = with_({
    machines: [
      { name: "kestrel", state: "ready" },
      { name: "osprey", state: "ready", over: ["cpu"], pressure: { cpu: 97, memory: 40, io: 2 } },
      {
        name: "gull",
        state: "ready",
        disk_band: "filling",
        power: { on_battery: true, charge: 64 },
      },
    ],
    builders: [tern],
  });
  assert.deepEqual(troublesOf(troubled), [
    { key: "m:osprey", name: "osprey", why: "cpu short" },
    { key: "b:tern", name: "tern", why: "a builder, not answering" },
  ]);
  const foot = footOf(told({ now: troubled }));
  const each = "osprey: cpu short; tern: a builder, not answering";
  assert.deepEqual(troubleWords(foot.troubles), [
    { key: "m:osprey", words: "2 want tending", each },
  ]);
  const words = footWords(foot);
  assert.ok(words.endsWith(`${READ} · 2 want tending`), words);
  assert.ok(!words.includes("osprey"), "the foot names no machine: its row does");
  const [machine] = troubleWords(foot.troubles.slice(0, 1));
  assert.deepEqual(
    machine,
    { key: "m:osprey", words: "1 wants tending", each: "osprey: cpu short" },
    "one is counted too, in no more words than its name and why were",
  );
  const [builder] = troubleWords(foot.troubles.slice(1));
  assert.deepEqual(
    [builder?.key, builder?.words],
    ["b:tern", "1 wants tending"],
    "and leads to its own row, a builder's",
  );
});

it("counts what wants tending in one phrase once more than two do, leading to the first", () => {
  const troubled = with_({
    machines: [
      { name: "osprey", state: "ready", over: ["cpu"], pressure: { cpu: 97, memory: 40, io: 2 } },
      {
        name: "wren",
        state: "ready",
        disk_band: "nearly-full",
        power: { on_battery: true, charge: 12 },
      },
    ],
    builders: [tern],
  });
  assert.deepEqual(troublesOf(troubled), [
    { key: "m:osprey", name: "osprey", why: "cpu short" },
    { key: "m:wren", name: "wren", why: "battery at 12%; disk nearly full" },
    { key: "b:tern", name: "tern", why: "a builder, not answering" },
  ]);
  const foot = footOf(told({ now: troubled }));
  const each =
    "osprey: cpu short; wren: battery at 12%; disk nearly full; tern: a builder, not answering";
  assert.deepEqual(
    troubleWords(foot.troubles),
    [{ key: "m:osprey", words: "3 want tending", each }],
    "three in trouble weren't said in one phrase that leads to the first of them",
  );
  assert.equal(troubleWords(foot.troubles.slice(0, 2))[0]?.words, "2 want tending");
  const words = footWords(foot);
  assert.ok(words.endsWith(`${READ} · 3 want tending`), words);
});

it("says nothing of a machine that isn't answering and holds no cell, however many there are", () => {
  const gone = Array.from({ length: 60 }, (_, at) => ({
    name: `skiff-${at}`,
    state: "unreachable",
  }));
  const troubled = with_({
    machines: [
      { name: "kestrel", state: "unreachable" },
      { name: "osprey", state: "ready" },
      ...gone,
    ],
  });
  assert.deepEqual(
    troublesOf(troubled),
    [{ key: "m:kestrel", name: "kestrel", why: "unreachable" }],
    "a machine holding his cells that isn't answering is trouble, and one holding none is not",
  );
  const words = footWords(footOf(told({ now: troubled })));
  assert.ok(words.endsWith(`${READ} · 1 wants tending`), words);
});

it("says an earlier moment as it stood then, and who needs him and which looks wait as of now", () => {
  // The web of a moment says nothing of then that is his to act on: none needs him in it.
  const quiet = drawn.now.cells.map((cell) => ({ ...cell, standing: "quiet" }));
  const then = webOf({ ...drawn.now, cells: quiet, looks: [] });
  assert.ok(then);
  const foot = footOf(told({ web: then, past: true, live: web }));
  assert.equal(foot.read, `as it stood at ${clockTime(Date.parse(drawn.now.at))}`);
  assert.equal(foot.needs, 3, "who needs him now is still said");
  assert.equal(foot.looks, footOf(told()).looks, "and the looks that wait on him");
  assert.equal(footOf(told({ web: then, past: true })).needs, 0, "of the web alone, told no other");
  assert.equal(footOf(told({ live: web })).read, READ, "and now is read by the clock");
});

it("says the realm is out of balance in one word, only while the balance holds a flag", () => {
  const balance = { measures: "", at: drawn.now.at, imbalance: 0.4, held: [] as unknown[] };
  assert.equal(footOf(told({ now: with_({ balance }) })).unbalanced, false);
  const held = { ...balance, held: [{ flag: "hot_while_cool", hot: "osprey", cool: "kestrel" }] };
  const foot = footOf(told({ now: with_({ balance: held }) }));
  assert.equal(foot.unbalanced, true);
  assert.ok(footWords(foot).endsWith(`${READ} · unbalanced`));
});

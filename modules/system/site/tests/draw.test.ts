// The outline's markup: a row for each machine at hand, the cloud's three rows and the parts
// across them, each row's children drawn only once it's opened, what each opens to, the ways
// out on the row open deepest, a machine the reader holds kept in its part and said so, what
// stands where no machine can be drawn, where a landing's
// note stands, and nothing said of what wasn't read but that it wasn't. What is worth a look
// is worth.test.ts's, the fold at hand fold.test.ts's and a record's words text.test.ts's.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { outline } from "../draw.ts";
import { ACROSS, AWAY, IDLE, listedOf, STOPPED, staysOf, WORK } from "../outline.ts";
import {
  all,
  CLOUD,
  cloudTold,
  fleetTold,
  machineTold,
  NEARLY_FULL,
  partTold,
  pattern,
  read,
  systemTold,
  type Told,
} from "./told.ts";

const NOW = new Date(2026, 11, 12, 2, 47).getTime();
const FULL = `machine:${CLOUD}417287`;
const FLEET = systemTold(fleetTold(new Date(2026, 11, 9, 12).toISOString()), {
  parts: [partTold("mycelium"), partTold("network", { holds: "12 devices" }), partTold("code")],
});

/** The ids of the rows `markup` draws, in order. */
function rows(markup: string): string[] {
  return all(markup, String.raw`role="treeitem" data-id="([^"]*)"`);
}

it("draws a hundred machines as five rows until one is opened", () => {
  const drawn = outline(FLEET, [], NOW);
  assert.deepEqual(rows(drawn), ["machine:kestrel", WORK, IDLE, AWAY, ACROSS]);
  assert.equal(all(drawn, String.raw`(role="group")`).length, 0, "a shut row drew what it holds");
  // A square a machine in the cloud, and kestrel's screen with its three bars.
  assert.equal(
    all(drawn, String.raw`(<rect class)`).length,
    15 + 32 + 59 + 4,
    "a square a machine",
  );
  assert.ok(drawn.length < 20_000, `107 machines at rest drew ${drawn.length} letters of markup`);
  assert.match(
    read(drawn),
    pattern(
      String.raw`At work in the cloud 15 machines · one disk nearly full 79 of the 300 cells ` +
        String.raw`they hold at most 79 cells`,
    ),
  );
  assert.match(
    read(drawn),
    pattern(
      String.raw`Idle in the cloud 32 ready, holding nothing none of the 640 cells they hold at most`,
    ),
  );
  assert.match(
    read(drawn),
    pattern(String.raw`Out of reach 59 machines · 6 still hold cells 11 cells`),
  );
});

it("draws no row for a part of the cloud that holds nothing", () => {
  const drawn = outline(systemTold([machineTold("kestrel"), machineTold("osprey")]), [], NOW);
  assert.deepEqual(rows(drawn), ["machine:kestrel", "machine:osprey", ACROSS]);
  assert.doesNotMatch(drawn, pattern(String.raw`in the cloud|Out of reach`));
});

it("opens the cloud at work to a row a machine under one line of heads", () => {
  const drawn = outline(FLEET, [WORK], NOW);
  assert.equal(rows(drawn).length, 5 + 15, "each machine at work wasn't a row inside");
  assert.equal(all(drawn, String.raw`(class="kid heads")`).length, 1);
  assert.deepEqual(all(drawn, String.raw`<i>(\w+)<\/i>`), ["processor", "memory", "disk"]);
  assert.equal(
    all(drawn, String.raw`(class="tri")`).length,
    16,
    "three columns a machine, and the heads",
  );
  assert.deepEqual(
    all(drawn, String.raw`class="what tail cut" translate="no">(\d+)<`).slice(0, 3),
    ["417287", "498213", "531904"],
    "a cloud machine goes by its last six digits, the rows by name",
  );
  assert.equal(
    all(drawn, String.raw`(class="trouble(?: near)?")`).length,
    1 + 1,
    "one reading in its look's tone",
  );
  assert.match(
    read(drawn),
    pattern(
      String.raw`each 96 cores, 378 GB of memory, a 492 GB disk named nest-cloud-k4t9wq-1796 and the digits shown`,
    ),
  );
  assert.match(
    drawn,
    pattern(String.raw`class="sr">processor 10% busy, memory 10% in use, disk 96% full<`),
  );
  assert.doesNotMatch(
    drawn,
    pattern(String.raw`class="ways"`),
    "a part of the cloud at work has no way out to draw",
  );
});

it("opens a cloud machine inside its row to its readings, whole name and ways out", () => {
  const drawn = outline(FLEET, [WORK, FULL], NOW);
  const inside = drawn.slice(drawn.indexOf('class="deep"'), drawn.indexOf("531904"));
  assert.deepEqual(all(inside, String.raw`class="what">(\w+)<`), [
    "Processor",
    "Memory",
    "Disk",
    "Cells",
  ]);
  assert.match(read(inside), pattern(String.raw`Disk of 492 GB · nearly full 20 GB free`));
  assert.match(
    read(inside),
    pattern(String.raw`whole name nest-cloud-k4t9wq-1796417287 system NixOS 26\.11`),
  );
  assert.deepEqual(all(inside, String.raw`data-way="(\w)"`), ["l", "m"]);
  assert.match(
    inside,
    pattern(String.raw`href="mycelium:machine\/nest-cloud-k4t9wq-1796417287\?from=system"`),
  );
  assert.match(
    inside,
    pattern(String.raw`href="\.\.\/mycelium\/#machine=nest-cloud-k4t9wq-1796417287"`),
  );
  assert.doesNotMatch(
    drawn,
    pattern(String.raw`<dt>each<\/dt>`),
    "what the row shares stood under a machine open in it",
  );
  assert.match(drawn, pattern(String.raw`class="node cloud trouble open deepest"`));
  assert.match(drawn, pattern(String.raw`class="node group open" role="treeitem" data-id="work"`));
});

it("opens the idle to nine machines named and the rest counted, keeping one opened past them", () => {
  const drawn = outline(FLEET, [IDLE], NOW);
  assert.equal(rows(drawn).length, 5 + 9);
  assert.match(read(drawn), pattern(String.raw`and 23 more, each ready and holding nothing`));
  assert.deepEqual(all(drawn, String.raw`data-way="(\w)"`), ["m"], "the rest are on the map");
  const last = `machine:${CLOUD}700031`;
  const kept = outline(FLEET, [IDLE, last], NOW);
  assert.equal(rows(kept).length, 5 + 10, "the machine opened past the nine wasn't drawn");
  assert.match(read(kept), pattern(String.raw`and 22 more, each ready`));
});

it("opens out of reach to those that still hold cells, and when the rest were heard", () => {
  const drawn = outline(FLEET, [AWAY], NOW);
  assert.equal(rows(drawn).length, 5 + 6, "only those still holding cells are named");
  assert.match(read(drawn), pattern(String.raw`900000 last heard 9 Dec, 12:00 5 cells`));
  assert.match(read(drawn), pattern(String.raw`Last heard a bar a day, 9 to 12 Dec 59`));
  assert.match(read(drawn), pattern(String.raw`53 of them hold nothing the oldest 9 Dec, 12:00`));
  assert.deepEqual(all(drawn, String.raw`class="chan" style="--days: (\d+)"`), ["4"]);
  assert.deepEqual(all(drawn, String.raw`data-way="(\w)"`), ["m"]);
  const opened = outline(FLEET, [AWAY, `machine:${CLOUD}900000`], NOW);
  const inside = opened.slice(opened.indexOf('class="deep"'));
  assert.equal(
    all(inside.slice(0, inside.indexOf("900001")), String.raw`(class="meter")`).length,
    0,
  );
  assert.match(
    read(inside),
    pattern(
      String.raw`whole name nest-cloud-k4t9wq-1796900000 system NixOS 26\.11 last heard 9 Dec, 12:00`,
    ),
  );
});

it("keeps a machine the reader holds in its part, and says so of the part it would have left", () => {
  const key = `machine:${CLOUD}000002`;
  const told = (how: Told) =>
    systemTold([machineTold("kestrel"), cloudTold("000001"), cloudTold("000002", how)]);
  const stays = staysOf(listedOf(told({})), [IDLE, key]);
  const busy = outline(told({ cells: [1, 0] }), [IDLE, key], NOW, { stays });
  assert.deepEqual(rows(busy), ["machine:kestrel", IDLE, `machine:${CLOUD}000001`, key, ACROSS]);
  assert.match(
    read(busy),
    pattern(String.raw`Idle in the cloud 1 ready, holding nothing 1 of the 40 cells they hold`),
    "a machine at work was counted among the idle, said to hold nothing",
  );
  assert.doesNotMatch(busy, pattern(String.raw`data-id="work"`), "and drawn a second time");
  const lost = told({ reached: false, health: "bad", side: ["out of reach"], cells: [0, 2] });
  const out = outline(lost, [IDLE], NOW, { stays: staysOf(listedOf(told({})), [IDLE, null, key]) });
  assert.match(
    read(out),
    pattern(
      String.raw`Idle in the cloud 1 ready, holding nothing · one out of reach still holds cells`,
    ),
    "the tab counts cells left on a machine kept in its part, and the part's row didn't say them",
  );
  assert.match(
    read(out),
    pattern(String.raw`000002 not heard here yet 2 cells`),
    "a machine out of reach kept in its part wasn't said out of reach on its own row",
  );
  assert.doesNotMatch(out, pattern(String.raw`data-id="away"`));
  const alone = outline(
    systemTold([machineTold("kestrel"), cloudTold("000002", { cells: [1, 0] })]),
    [IDLE],
    NOW,
    { stays: new Map([[key, IDLE]]) },
  );
  assert.match(
    read(alone),
    pattern(
      String.raw`Idle in the cloud one kept here while you have it 1 of the 20 cells they hold ` +
        String.raw`at most 1 cell`,
    ),
    "a part holding only what the reader keeps in it counted none ready",
  );
  const back = outline(told({}), [AWAY, key], NOW, { stays: new Map([[key, AWAY]]) });
  assert.match(
    read(back),
    pattern(String.raw`Out of reach one kept here while you have it`),
    "a machine back in reach kept among those out of reach was counted out of reach",
  );
  assert.doesNotMatch(read(back), pattern(String.raw`never heard here|Last heard`));
  assert.deepEqual(rows(back).slice(0, 4), ["machine:kestrel", IDLE, AWAY, key]);
});

it("says how many machines a part keeps where it lists only those the reader holds", () => {
  const keys = ["000001", "000002"].map((digits) => `machine:${CLOUD}${digits}`);
  const told = (cells: readonly [number, number]) =>
    systemTold([
      machineTold("kestrel"),
      cloudTold("000001", { cells }),
      cloudTold("000002", { cells }),
    ]);
  // One machine open and the cursor on the other, both idle, and then each takes a cell.
  const stays = staysOf(listedOf(told([0, 0])), [IDLE, ...keys]);
  const kept = outline(told([1, 0]), [IDLE, keys[0] ?? ""], NOW, { stays });
  assert.deepEqual(rows(kept).slice(0, 4), ["machine:kestrel", IDLE, ...keys]);
  assert.match(
    read(kept),
    pattern(
      String.raw`Idle in the cloud 2 kept here while you have them 2 of the 40 cells they hold ` +
        String.raw`at most 2 cells`,
    ),
    "a part holding only the two machines the reader keeps in it didn't say it keeps them",
  );
});

it("opens a machine at hand to a line a reading, and draws what asks in its tone", () => {
  const looks = [
    NEARLY_FULL,
    { side: "code failing", matters: "Builds there fail.", health: "bad" },
  ];
  const kestrel = machineTold("kestrel", {
    health: "bad",
    side: looks.map((look) => look.side),
    looks,
    cells: [6, 12],
    figures: { cores: 16, cpu_busy: 0.1, disk: 492e9, disk_free: 20e9, charge: 74 },
  });
  const drawn = outline(systemTold([kestrel]), ["machine:kestrel"], NOW);
  assert.deepEqual(all(drawn, String.raw`class="what">(\w+)<`).slice(0, 7), [
    "Processor",
    "Memory",
    "Disk",
    "Battery",
    "Cells",
    "Network",
    "Code",
  ]);
  assert.match(
    drawn,
    pattern(String.raw`<p class="kid trouble"><span class="g"><svg class="dia trouble"`),
  );
  assert.match(read(drawn), pattern(String.raw`Disk of 492 GB · nearly full 20 GB free`));
  assert.match(
    read(drawn),
    pattern(String.raw`Memory not read`),
    "a reading not read wasn't said so",
  );
  assert.match(
    drawn,
    pattern(String.raw`<p class="kid worth trouble">.*code failing .*Builds there fail\.`),
  );
  assert.match(
    read(drawn),
    pattern(String.raw`this machine · nearly full disk, 20 GB free, and 1 more 18 cells`),
  );
  assert.deepEqual(
    all(drawn, String.raw`data-way="(\w)"`),
    ["l", "m", "d"],
    "its own disk is a way out",
  );
});

it("says how many cells a dot stands for where a machine holds more than a row of dots", () => {
  const busy = machineTold("kestrel", { cells: [45, 100] });
  const drawn = read(outline(systemTold([busy]), ["machine:kestrel"], NOW));
  assert.ok(drawn.includes("Cells 45 busy, a dot for every 3 145"), `145 cells read as ${drawn}`);
  const few = machineTold("kestrel", { cells: [6, 12] });
  const plain = read(outline(systemTold([few]), ["machine:kestrel"], NOW));
  assert.ok(plain.includes("Cells 6 busy 18"), "a dot a cell needs no words");
});

it("names those stopped on purpose in one quiet line, opened to the map", () => {
  const kite = machineTold("kite", { reached: false, stopped: true });
  const drawn = outline(systemTold([machineTold("kestrel"), kite]), [STOPPED], NOW);
  assert.deepEqual(rows(drawn), ["machine:kestrel", STOPPED, ACROSS]);
  assert.match(read(drawn), pattern(String.raw`One machine stopped: kite \.`));
  assert.match(drawn, pattern(String.raw`data-way="m"`));
});

/** What stands in the outline where no row does, each line's words. */
function bare(markup: string): string[] {
  return all(markup, String.raw`<p class="empty">([^<]*)<`);
}

it("says why there are no machines to draw, and still draws the parts across them", () => {
  const why = (says: string) => bare(outline(systemTold([], { says }), [], NOW));
  assert.deepEqual(why("the node knows of no machine"), ["The node knows of no machine."]);
  assert.deepEqual(
    why("just now net status --json ended with 1: no route."),
    ["Just now net status --json ended with 1: no route."],
    "a why ending in its own mark didn't end once",
  );
  assert.deepEqual(why("is the modem on?"), ["Is the modem on?"]);
  assert.deepEqual(why(""), [], "a part that says nothing drew a full stop alone");
  const none = systemTold([]);
  assert.deepEqual(rows(outline(none, [], NOW)), [ACROSS]);
  assert.deepEqual(
    bare(outline({ ...none, parts: [] }, [], NOW)),
    ["Your machines haven&#39;t been told yet; they show once the system daemon reads them."],
    "a summary whose machines' part hasn't come didn't say so",
  );
  const [machines] = none.parts;
  assert.ok(machines, "the machines part is told");
  const awaited = { ...none, parts: [{ ...machines, machinesUntold: 2 }] };
  const [kestrel] = systemTold([machineTold("kestrel")]).parts;
  assert.ok(kestrel, "the machines part is told");
  const behind = { ...none, parts: [{ ...kestrel, machinesUntold: 1 }] };
  assert.ok(
    read(outline(behind, [], NOW)).includes("One more machine named, not read yet."),
    "a machine named a push before its record went unsaid beside those drawn",
  );
  assert.match(outline(awaited, [], NOW), pattern(String.raw`Two machines named, none read yet\.`));
  const unread = { ...none, parts: [{ ...machines, says: "mycelium machines gave no answer" }] };
  assert.match(outline(unread, [], NOW), pattern(String.raw`Mycelium machines gave no answer\.`));
});

it("is a machine's home, and links none the node gave no name", () => {
  const nameless = { ...machineTold("unnamed", { address: null }), key: "machine:#1" };
  const drawn = outline(systemTold([machineTold("kestrel"), nameless]), ["machine:#1"], NOW);
  assert.match(
    drawn,
    pattern(
      String.raw`data-home="system\/#machine=kestrel"><a class="line" href="#machine=kestrel"`,
    ),
  );
  assert.match(
    drawn,
    pattern(String.raw`data-id="machine:#1"[^>]*><button type="button" class="line"`),
  );
  assert.doesNotMatch(
    drawn,
    pattern(String.raw`#machine=unnamed`),
    "a nameless machine led to another on the map",
  );
  const elsewhere = machineTold("osprey", {
    address: "network/#device=mac%3A0b",
    ties: { acts: null },
  });
  const other = outline(systemTold([machineTold("kestrel"), elsewhere]), [elsewhere.key], NOW);
  assert.match(
    other,
    pattern(
      String.raw`data-id="machine:osprey"[^>]*aria-selected="false"><a class="line" href="#machine=osprey"`,
    ),
    "a machine the sites home elsewhere claimed this page as its home, or lost its address here",
  );
  assert.deepEqual(
    all(other, String.raw`data-way="(\w)"`),
    ["m"],
    "a machine whose record gives no act was offered the launcher",
  );
});

it("says a low battery once on its line, in its look's tone, its meter held to the scale", () => {
  const look = { side: "on battery at 9%", matters: "It stops.", health: "watch" };
  const low = machineTold("kestrel", {
    health: "watch",
    side: [look.side],
    looks: [look],
    figures: { on_battery: true, charge: 9 },
  });
  const drawn = outline(systemTold([low]), [low.key], NOW);
  assert.match(read(drawn), pattern(String.raw`Battery on battery 9% Cells`));
  assert.match(drawn, pattern(String.raw`<p class="kid look">(?:(?!<\/p>).)*Battery`));
  const over = machineTold("kestrel", { figures: { charge: 5000 } });
  assert.deepEqual(
    all(
      outline(systemTold([over]), [over.key], NOW),
      String.raw`<rect class="lit" x="0" y="1" width="([\d.]+)"`,
    ),
    ["60"],
    "a charge past full drew a meter wider than its rail",
  );
});

it("says of cells that weren't read only that they weren't", () => {
  const gone = { reached: false, health: "bad", side: ["out of reach"], cells: null };
  const system = systemTold([
    machineTold("kestrel", { cells: null }),
    ...["000001", "000002", "000003"].map((digits) => cloudTold(digits, gone)),
    ...Array.from({ length: 11 }, (_, at) =>
      cloudTold(`0001${String(at).padStart(2, "0")}`, { cells: null }),
    ),
  ]);
  for (const path of [[], [AWAY], [IDLE]]) {
    assert.doesNotMatch(
      read(outline(system, path, NOW)),
      pattern(String.raw`hold nothing|holding nothing|holds no`),
      `with ${path.join()} open a machine whose cells weren't read was said to hold none`,
    );
  }
  const away = read(outline(system, [AWAY], NOW));
  assert.match(away, pattern(String.raw`Out of reach 3 machines, their cells not read`));
  assert.match(away, pattern(String.raw`3 of them with cells not read`));
  assert.match(
    read(outline(system, [IDLE], NOW)),
    pattern(String.raw`and 2 more, each ready, their cells not read`),
  );
  const mixed = systemTold([
    machineTold("kestrel"),
    cloudTold("000001", gone),
    cloudTold("000002", { ...gone, cells: [0, 0] }),
    cloudTold("000003", { ...gone, cells: [0, 0] }),
  ]);
  assert.match(
    read(outline(mixed, [AWAY], NOW)),
    pattern(String.raw`2 of them hold nothing, one with cells not read`),
  );
});

it("says the parts across the machines aren't read yet where their records haven't come", () => {
  const untold = systemTold([machineTold("kestrel")]);
  const drawn = outline(untold, [ACROSS], NOW);
  assert.doesNotMatch(read(drawn), pattern(String.raw`nothing in them is worth a look`));
  assert.match(
    read(drawn),
    pattern(String.raw`Across them the mycelium, the network and your code not read yet`),
  );
  assert.equal(
    all(drawn, String.raw`(<circle class="unread" cx)`).length,
    3,
    "a part not told yet wasn't drawn hollow, as what wasn't read is",
  );
  assert.deepEqual(
    all(
      drawn,
      String.raw`class="what">(\w+)<\/span><span class="says"><span class="quiet">not read yet<`,
    ),
    ["Mycelium", "Network", "Code"],
  );
  assert.doesNotMatch(drawn, pattern(String.raw`class="ways"`), "a part not told led somewhere");
});

it("stands a landing's note under the line of the row it landed on, unheard there", () => {
  const words = "tern is out of reach & holds no cells.";
  const noted = outline(FLEET, [AWAY], NOW, { noted: { under: AWAY, words } });
  assert.match(
    noted,
    pattern(
      String.raw`data-id="away"[^>]*><button[^>]*class="line"(?:(?!<\/button>).)*<\/button><p class="empty landed" aria-hidden="true">tern is out of reach &#38; holds no cells\.<\/p><div class="in" role="group">`,
    ),
  );
  assert.equal(all(noted, String.raw`(class="empty landed")`).length, 1);
  const nowhere = outline(FLEET, [], NOW, { noted: { under: "machine:heron", words } });
  assert.ok(
    nowhere.startsWith('<p class="empty landed" aria-hidden="true">'),
    "a note for a row that isn't drawn didn't stand at the outline's top",
  );
  assert.doesNotMatch(outline(FLEET, [AWAY], NOW), pattern(String.raw`landed`));
});

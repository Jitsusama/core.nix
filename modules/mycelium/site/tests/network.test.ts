// The map opened on one network: what the page reads of a network's
// record, and of which records; which of its cells the map draws and
// where the keys then stand; the view fitted to those cells, every one of
// them in sight; what the foot says of it; the address that names it and
// is said of it; and the outline led by its cells, the rest standing
// back. Read off the made-up fleet, whose networks say more than the page
// is passed, and whose tree is named with a colon and slashes.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { addressed, landing, told } from "../address.ts";
import { footOf, footWords } from "../foot.ts";
import { laidOut, type Place } from "../layout.ts";
import { outlineOf } from "../outline.ts";
import { outline } from "../rows.ts";
import { onScreen, seen, type View, WHOLE } from "../view.ts";
import { bodiesOf, springsOf, webOf } from "../web.ts";
import { clearedAt, type Ground, spanOf } from "../zoom.ts";
import { FLEET, fleetAddress, MIDDLE_NETWORK, TREE_NETWORK } from "./fleet.ts";
import { fleet } from "./fleet-read.ts";
import { DESK, NARROW, PHONE } from "./fleet-said.ts";

const { now } = fleet();
const web = webOf(now);
assert.ok(web);

/** The fleet's dense middle, by address: the cells of its network of ties. */
const MIDDLE = Array.from({ length: FLEET.middle }, (_, index) => fleetAddress(index));

/**
 * The page's reader of a network's record, where the page has one. Before
 * the map could be opened on a network it had none, and a case that needs
 * it fails saying so, rather than the whole file failing to load.
 */
const reader = await import("../network.ts").catch(() => undefined);

/** That reader, which a case that needs it fails without. */
function network(): NonNullable<typeof reader> {
  assert.ok(reader, "the page reads no network's record: it has no network.ts");
  return reader;
}

/** How the view follows, read as the reader of a network is: it once fitted no view. */
const following = await import("../follow.ts");

/** The view fitted to a few marks, which the page fits to a network's cells. */
function fitted(on: Ground, places: readonly Place[]): View {
  assert.equal(typeof following.fitted, "function", "the page fits no view to a network's cells");
  return following.fitted(on, places);
}

/** What the map holds of the fleet's network named `name`. */
const held = (name: string | null) => network().holdingOf(now.networks, name, web);

it("reads a network's name, its title, its cells and its lead, and nothing else of it", () => {
  const networks = now.networks ?? [];
  assert.deepEqual(
    networks.map((each) => each.name),
    [MIDDLE_NETWORK, TREE_NETWORK, "machines"],
  );
  assert.deepEqual(networks[0], {
    name: MIDDLE_NETWORK,
    title: "Rig The Harbour Before The Autumn Gales Come In",
    cells: MIDDLE,
    lead: fleetAddress(0),
  });
  assert.equal(networks[2]?.lead, null, "a network that holds no session says no lead");
});

it("holds of a network the cells the map draws, and its lead only where that is one", () => {
  const middle = held(MIDDLE_NETWORK);
  assert.deepEqual([...(middle?.own ?? [])], MIDDLE);
  assert.equal(middle?.lead, fleetAddress(0), "the keys stand on its lead");
  const machines = held("machines");
  assert.deepEqual([machines?.own.size, machines?.lead], [0, null], "the map draws no machine");
  assert.equal(
    network().ownOf(machines),
    null,
    "so nothing steps back for a network of none it draws",
  );
  assert.equal(held("ties.none"), undefined, "a name the node tells of no network by");
  assert.equal(held(null), undefined, "and nothing with none named");
  const elsewhere = [{ name: "x", title: "", cells: ["F0001"], lead: "GONE" }];
  const { holdingOf } = network();
  assert.deepEqual(
    [holdingOf(elsewhere, "x", web)?.lead, holdingOf(undefined, "x", web)],
    [null, undefined],
    "a lead the map draws no mark for is no cell for the keys",
  );
});

it("says how many cells are on it and its title cut at a word's end, or its name", () => {
  const { holdingOf, networkWords, unknownWords } = network();
  assert.equal(networkWords(held(MIDDLE_NETWORK)), "20 on Rig The Harbour Before...");
  assert.equal(networkWords(held(TREE_NETWORK)), "2 on harbour");
  assert.equal(networkWords(held("machines")), "0 on the realm's machines");
  const bare = [{ name: "repo.skiff", title: "", cells: [], lead: null }];
  const untitled = holdingOf(bare, "repo.skiff", web);
  assert.equal(networkWords(untitled), "0 on repo.skiff", "one that says no title, by its name");
  assert.equal(networkWords(undefined), "", "and nothing with none held");
  assert.equal(unknownWords("repo.wren"), "No network is named repo.wren.");
});

it("says it at the foot in the place of how many pairs talk, for as long as it is held", () => {
  const heard = {
    now,
    web,
    standing: { state: "live" as const, at: 0 },
    home: undefined,
    unread: [],
    tieless: false,
    note: "",
  };
  const words = footWords(footOf({ ...heard, network: "2 on harbour" }));
  assert.ok(words.startsWith("131 cells · 9 need you"), words);
  assert.ok(words.endsWith("1 wants tending · 2 on harbour"), `after what wants tending: ${words}`);
  assert.ok(!words.includes("pairs talking"), `it is said beside the pairs: ${words}`);
  assert.ok(footWords(footOf(heard)).includes("370 pairs talking"), "which come back after");
});

for (const [size, frame] of [
  ["1280 by 800", DESK],
  ["1024 by 700", NARROW],
  ["a phone's", PHONE],
] as const) {
  it(`fits the view to a network's cells, every one in sight, at ${size}`, () => {
    const places = laidOut(bodiesOf(web, frame.phone), springsOf(web), frame);
    const on = { view: WHOLE, frame, span: spanOf(places.values()) };
    for (const name of [MIDDLE_NETWORK, TREE_NETWORK]) {
      const own = [...(held(name)?.own ?? [])].flatMap((id) => places.get(id) ?? []);
      assert.ok(own.length >= 2, `${name} holds ${own.length} marks laid out`);
      const view = fitted(on, own);
      const cleared = clearedAt(frame, view);
      const unseen = own.filter((place) => !seen(onScreen(place, view), frame, cleared));
      assert.deepEqual(unseen, [], `${name}: marks out of sight in ${JSON.stringify(view)}`);
      assert.ok(view.z <= 1.5 ** 3 + 1e-9, `${name}: it went ${view.z} times in`);
    }
    const tree = [...(held(TREE_NETWORK)?.own ?? [])].flatMap((id) => places.get(id) ?? []);
    const [first, second] = tree;
    assert.ok(first !== undefined && second !== undefined);
    // Two marks a hair apart, as two cells of one piece of work lie: no nearer than its bound.
    const close = fitted(on, [first, { x: first.x + 6, y: first.y + 4 }]);
    assert.ok(Math.abs(close.z - 1.5 ** 3) < 1e-9, `two marks side by side: ${close.z} times in`);
    assert.deepEqual(fitted(on, []), WHOLE, "and no marks at all are the whole web");
  });
}

it("lands a network by its name, escaped, whether or not the node tells of it", () => {
  const address = addressed(null, TREE_NETWORK);
  assert.equal(
    address,
    "#network=tree.github%3Askiff%2Fharbour%3Ajoel%2Fa-heron-reads-the-tide-tables",
  );
  assert.deepEqual(landing(address), { kind: "network", name: TREE_NETWORK });
  assert.deepEqual(landing("#network=ties.f0000"), { kind: "network", name: MIDDLE_NETWORK });
  assert.equal(landing("#network="), undefined, "a network with no name is nowhere");
  assert.equal(addressed("F0001", TREE_NETWORK), "#cell=F0001", "a cell open is said before it");
  assert.equal(addressed(null, null), "", "and the bare page with neither");
  const at = landing("#network=ties.none");
  assert.ok(at);
  const unsaid = { marks: new Set<string>(), now: { machines: [], builders: [] } };
  assert.equal(told(at, unsaid), true, "it lands at once, and the page waits on it");
});

it("says a name the node tells no network by is none, once it has said its networks", () => {
  const { untoldWords } = network();
  const said = [{ name: "repo.harbour", title: "harbour", cells: [], lead: null }];
  assert.equal(untoldWords(said, "repo.wren"), "No network is named repo.wren.");
  assert.equal(untoldWords(said, "repo.harbour"), undefined, "one it tells of stands");
  assert.equal(untoldWords(said, null), undefined, "and none is said with none held");
  assert.equal(untoldWords(null, "repo.wren"), undefined, "one may yet be told before then");
  assert.equal(untoldWords(undefined, "repo.wren"), undefined, "as where a reading has none");
});

it("leads each list of the outline with the network's cells, the rest standing back", () => {
  const own = held(MIDDLE_NETWORK)?.own ?? null;
  const shown = { path: [], unfolded: new Set<string>(), query: "", named: null, picked: null };
  const lines = outlineOf(now, web, { ...shown, own });
  const needing = lines.filter((each) => each.kind === "cell");
  assert.deepEqual(
    needing.map((each) => each.back ?? false),
    [false, false, true, true, true, true, true, true, true],
    "of the nine that need him, the network's two first, and the rest standing back",
  );
  assert.deepEqual(
    needing.slice(0, 2).map((each) => each.cell),
    [fleetAddress(1), fleetAddress(12)],
  );
  for (const fold of lines.filter((each) => each.marks.length > 0)) {
    const back = fold.marks.map((mark) => mark.back ?? false);
    const first = back.indexOf(true);
    assert.ok(
      first === -1 || back.slice(first).every(Boolean),
      `${fold.name}: a cell of the network is listed after one that stands back`,
    );
    const counted = Number.parseInt(fold.says, 10);
    assert.equal(fold.marks.length, counted, `${fold.name} still counts every cell it holds`);
  }
  const leading = lines.flatMap((each) => each.marks.filter((mark) => !mark.back));
  assert.equal(leading.length + 2, MIDDLE.length, "each of its cells leads a group or needs him");
  const markup = outline(lines, { opened: () => undefined, deepest: undefined });
  assert.ok(markup.includes('class="node cell needs back"'), "a row that stands back says so");
  assert.ok(markup.includes(' back" href="#cell='), "and so does a mark on a group's line");
  const plain = outline(outlineOf(now, web, shown), {
    opened: () => undefined,
    deepest: undefined,
  });
  assert.ok(!plain.includes("back"), "with no network held nothing stands back");
});

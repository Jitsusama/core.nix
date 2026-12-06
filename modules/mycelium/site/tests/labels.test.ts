// Each network's told name, and its label on the map, where a told name is
// clipped to the map's room: none read alike there, and none runs past the
// room, whatever the names, the ids or a title written to read as another's
// say.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { labelsApart, type Named, toldApart } from "../labels.ts";

// The map's room for a name, in characters (view.js's NAME_ROOM).
const ROOM = 40;
// A label clipped beside a hint ends on its id.
const ENDS_ON_HERON = /\(HERON1\)$/u;
// The stem two long ids clip to, alike, before each takes its number.
const STEM_W = "(SKIFF-OF-THE-NORTH-SHORE-AND-THE-W...";
// Any run of the spaces, tabs and line breaks a page draws as one; a no-break space it keeps.
const SPACES = /[ \t\n\r\f]+/gu;
// The space a page drops at either end, once each run is one.
const EDGE_SPACES = /^ | $/gu;
// A text starting or ending on a space.
const AT_AN_END = /^ | $/u;

/** A text as a page draws it, its spaces run together and none at its ends. */
const drawn = (text: string) => text.replace(SPACES, " ").replace(EDGE_SPACES, "");

/** A clip as the map's: the text whole within the room, else cut short with dots. */
const clip = (text: string, within: number) =>
  text.length <= within ? text : `${text.slice(0, within - 3)}...`;

/** Labels the map would draw for `networks`, said to be apart and within its room. */
const labelledApart = (networks: readonly Named[]): ReadonlyMap<string, string> => {
  const labels = labelsApart(networks, toldApart(networks), clip, ROOM);
  const each = [...labels.values()];
  assert.equal(
    new Set(each.map(drawn)).size,
    each.length,
    `two labels read alike: ${each.join(" | ")}`,
  );
  for (const label of each) {
    assert.ok(label.length <= ROOM, `${label} is ${label.length} long, past the room of ${ROOM}`);
  }
  return labels;
};

it("a told name the map clips alike to another's keeps its id there instead", () => {
  const slice = (key: string, carries: string) => ({
    key,
    name: "Rig the Skiff for the Season",
    carries,
  });
  const labels = labelledApart([
    slice("orchestration.skiff1", "Mend the north gauges"),
    slice("orchestration.skiff2", "Mend the south gauges"),
    { key: "orchestration.heron1", name: "Chart the Harbour", carries: "Chart the Harbour" },
  ]);
  assert.deepEqual(
    Object.fromEntries(labels),
    {
      "orchestration.skiff1": "Rig the Skiff for the Season (SKIFF1)",
      "orchestration.skiff2": "Rig the Skiff for the Season (SKIFF2)",
      "orchestration.heron1": "Chart the Harbour",
    },
    "what told the two apart was past the clip, so their ids tell them apart on the map",
  );
});

it("a long name clipped beside its id leaves the id room within the map's", () => {
  const name = "Rig the Skiff for the Whole of the Coming Season";
  const labels = labelledApart([
    { key: "orchestration.skiff1", name, carries: "Mend the north gauges" },
    { key: "orchestration.skiff2", name, carries: "Mend the south gauges" },
  ]);
  assert.equal(labels.get("orchestration.skiff1"), "Rig the Skiff for the Whole ... (SKIFF1)");
});

it("an id too long to leave its name room is the label alone, clipped to the room", () => {
  const name = "Rig the Skiff for the Season";
  const long = "orchestration.skiff-of-the-north-shore-and-the-bay";
  const labels = labelledApart([
    { key: long, name, carries: "Mend the north gauges along the whole shore" },
    { key: "orchestration.skiff2", name, carries: "Mend the south gauges along the bay" },
  ]);
  assert.equal(labels.get(long), "(SKIFF-OF-THE-NORTH-SHORE-AND-THE-BAY)");
});

it("a name keeps a place beside its id while eight of its characters fit, and no fewer", () => {
  const name = "Rig the Skiff for the Whole of the Coming Season";
  const pair = (ids: readonly string[]) =>
    labelledApart(
      ids.map((id, at) => ({ key: `orchestration.${id}`, name, carries: `Mend gauges ${at}` })),
    );
  // Each id is 29 characters, its hint 31, which leaves the name 8.
  const fits = pair(["skiff-of-the-north-shore-ab-1", "skiff-of-the-north-shore-ab-2"]);
  assert.equal(
    fits.get("orchestration.skiff-of-the-north-shore-ab-1"),
    "Rig t... (SKIFF-OF-THE-NORTH-SHORE-AB-1)",
    "a name with eight characters of room lost its place beside its id",
  );
  // One character more leaves it 7, so the id is the label alone.
  const over = pair(["skiff-of-the-north-shore-abc-1", "skiff-of-the-north-shore-abc-2"]);
  assert.equal(
    over.get("orchestration.skiff-of-the-north-shore-abc-1"),
    "(SKIFF-OF-THE-NORTH-SHORE-ABC-1)",
    "a name with seven characters of room kept a place beside its id",
  );
});

it("two ids too long for the room that clip alike are numbered apart", () => {
  const name = "Rig the Skiff for the Season";
  const shore = "orchestration.skiff-of-the-north-shore-and-the-whole-bay";
  const bay = "orchestration.skiff-of-the-north-shore-and-the-whole-cove";
  const labels = labelledApart([
    { key: shore, name, carries: "Mend the north gauges" },
    { key: bay, name, carries: "Mend the south gauges" },
  ]);
  assert.deepEqual(
    [labels.get(shore), labels.get(bay)],
    ["(SKIFF-OF-THE-NORTH-SHORE-AND-THE-W... 1", "(SKIFF-OF-THE-NORTH-SHORE-AND-THE-W... 2"],
  );
});

it("two sets of ids that clip to one stem share its numbers, so none read alike", () => {
  const name = "Rig the Skiff for the Season";
  const stem = "orchestration.skiff-of-the-north-shore-and-the-w";
  const keys = [`${stem}ab-bay`, `${stem}ab-cove`, `${stem}cd-bay`, `${stem}cd-cove`];
  const labels = labelledApart(keys.map((key) => ({ key, name, carries: key })));
  assert.deepEqual(
    keys.map((key) => labels.get(key)),
    [1, 2, 3, 4].map((place) => `(SKIFF-OF-THE-NORTH-SHORE-AND-THE-W... ${place}`),
  );
});

it("a number a network's own title stands on is passed over, so none read alike", () => {
  const name = "Rig the Skiff for the Season";
  const shore = "orchestration.skiff-of-the-north-shore-and-the-whole-bay";
  const bay = "orchestration.skiff-of-the-north-shore-and-the-whole-cove";
  const first = `${STEM_W} 1`;
  const labels = labelledApart([
    { key: shore, name, carries: "Mend the north gauges" },
    { key: bay, name, carries: "Mend the south gauges" },
    { key: "orchestration.heron1", name: first, carries: first },
  ]);
  assert.deepEqual(
    [labels.get(shore), labels.get(bay), labels.get("orchestration.heron1")],
    [`${STEM_W} 2`, `${STEM_W} 3`, first],
    "the title keeps its words, and the numbers step past it",
  );
});

it("ids alike past nine leave their stem room for a number of two digits", () => {
  const name = "Rig the Skiff for the Season";
  const stem = "orchestration.skiff-of-the-north-shore-and-the-whole-bay-";
  const places = Array.from({ length: 12 }, (_, at) => at + 1);
  const keys = places.map((place) => `${stem}${String(place).padStart(2, "0")}`);
  const labels = labelledApart(keys.map((key) => ({ key, name, carries: key })));
  assert.deepEqual(
    keys.map((key) => labels.get(key)),
    places.map((place) => `(SKIFF-OF-THE-NORTH-SHORE-AND-THE-... ${place}`),
  );
});

it("a network keeps its number however the node lists the networks alike with it", () => {
  const name = "Rig the Skiff for the Season";
  const shore = "orchestration.skiff-of-the-north-shore-and-the-whole-bay";
  const bay = "orchestration.skiff-of-the-north-shore-and-the-whole-cove";
  const listed = [
    { key: shore, name, carries: "Mend the north gauges" },
    { key: bay, name, carries: "Mend the south gauges" },
  ];
  const forward = labelledApart(listed);
  const backward = labelledApart(listed.toReversed());
  assert.deepEqual(
    [backward.get(shore), backward.get(bay)],
    [forward.get(shore), forward.get(bay)],
  );
});

it("a title padded with spaces the map draws as one is told apart as drawn", () => {
  const name = "Rig the Skiff for the Season";
  const labels = labelledApart([
    { key: "orchestration.skiff1", name, carries: "Mend the north gauges" },
    {
      key: "orchestration.heron1",
      name: " Rig the  Skiff for\tthe Season ",
      carries: " Rig the  Skiff for\tthe Season ",
    },
  ]);
  assert.equal(
    labels.get("orchestration.heron1"),
    name,
    "a padded title wasn't read as the words it draws, so it wasn't told apart as drawn",
  );
});

it("a title written as another's id-hinted label takes its own id in turn", () => {
  const name = "Rig the Skiff for the Season";
  const labels = labelledApart([
    { key: "orchestration.skiff1", name, carries: "Mend the north gauges" },
    { key: "orchestration.skiff2", name, carries: "Mend the south gauges" },
    {
      key: "orchestration.heron1",
      name: "Rig the Skiff for the Season (SKIFF1)",
      carries: "Rig the Skiff for the Season (SKIFF1)",
    },
  ]);
  assert.match(labels.get("orchestration.heron1") ?? "", ENDS_ON_HERON);
});

it("padded titles hinted beside their ids are clipped as drawn, then take their ids", () => {
  const labels = labelledApart([
    {
      key: "orchestration.skiff1",
      name: " Rig the  Skiff for\tthe Whole of the Coming Season ",
      carries: "Mend the north gauges",
    },
    {
      key: "orchestration.skiff2",
      name: "Rig the Skiff for the\nWhole of  the Coming Season",
      carries: "Mend the south gauges",
    },
  ]);
  assert.deepEqual(
    [labels.get("orchestration.skiff1"), labels.get("orchestration.skiff2")],
    ["Rig the Skiff for the Whole ... (SKIFF1)", "Rig the Skiff for the Whole ... (SKIFF2)"],
    "a padded title beside its id wasn't clipped as the words it draws",
  );
});

it("a title that draws as nothing is its tell alone, with no space at either end", () => {
  const blank = (id: string, carries: string) => ({
    key: `orchestration.${id}`,
    name: " \t ",
    carries,
  });
  const networks = [
    blank("heron1", "Mend the north gauges along the whole shore first"),
    blank("heron2", "Mend the north gauges along the whole shore second"),
    blank("heron3", ""),
    blank("heron4", " \n "),
  ];
  const told = toldApart(networks);
  const labels = labelledApart(networks);
  for (const said of [...told.values(), ...labels.values()]) {
    assert.doesNotMatch(said, AT_AN_END, `"${said}" starts or ends on a space`);
  }
  assert.deepEqual(
    networks.map((n) => told.get(n.key)),
    [
      "Mend the north gauges along the whole shore first",
      "Mend the north gauges along the whole shore second",
      "(HERON3)",
      "(HERON4)",
    ],
    "a title that draws as nothing wasn't told by its tell alone",
  );
  assert.deepEqual(
    networks.map((n) => labels.get(n.key)),
    ["(HERON1)", "(HERON2)", "(HERON3)", "(HERON4)"],
    "a title that draws as nothing wasn't labelled by its id alone",
  );
});

it("a lone title that draws as nothing is told by what it carries, else by its id", () => {
  const skiff = { key: "orchestration.skiff1", name: "Rig the Skiff for the Season", carries: "" };
  const lone = (carries: string) => [{ key: "orchestration.heron1", name: " \t ", carries }, skiff];
  const read = (networks: readonly Named[]) => [
    toldApart(networks).get("orchestration.heron1"),
    labelledApart(networks).get("orchestration.heron1"),
    toldApart(networks).get(skiff.key),
  ];
  assert.deepEqual(
    [read(lone("Mend the north gauges")), read(lone(" \n "))],
    [
      ["Mend the north gauges", "Mend the north gauges", skiff.name],
      ["(HERON1)", "(HERON1)", skiff.name],
    ],
    "a lone title that draws as nothing was told as nothing, or its neighbour told more",
  );
});

it("what a network carries is read as drawn, so its padded name tells nothing more", () => {
  const name = "Rig the Skiff for the Season";
  const told = toldApart([
    { key: "orchestration.skiff1", name, carries: " Rig the  Skiff for\tthe Season " },
    { key: "orchestration.skiff2", name, carries: "Mend the  south\tgauges " },
  ]);
  assert.deepEqual(
    [told.get("orchestration.skiff1"), told.get("orchestration.skiff2")],
    [name, `${name}: Mend the south gauges`],
    "what a network carries wasn't read as the words it draws",
  );
});

it("an id with spaces or a line break in it is hinted as drawn", () => {
  const name = "Rig the Skiff for the Whole of the Coming Season";
  const networks = [
    { key: "orchestration.a  b", name, carries: name },
    { key: "orchestration.c\nd", name, carries: name },
  ];
  const told = toldApart(networks);
  const labels = labelledApart(networks);
  assert.deepEqual(
    networks.map((n) => told.get(n.key)),
    [`${name} (A B)`, `${name} (C D)`],
    "an id's hint in a told name wasn't drawn as the map draws it",
  );
  assert.deepEqual(
    networks.map((n) => labels.get(n.key)),
    ["Rig the Skiff for the Whole of ... (A B)", "Rig the Skiff for the Whole of ... (C D)"],
    "an id's hint in a label wasn't drawn as the map draws it",
  );
});

it("a no-break space, which a page draws as it is, is kept apart from a space", () => {
  const name = "Rig the Skiff for the Season";
  const kept = ["Rig the\u00a0Skiff for the Season", "\u00a0Rig the Skiff for the Season"];
  const networks = [name, ...kept].map((title, at) => ({
    key: `orchestration.skiff${at}`,
    name: title,
    carries: title,
  }));
  const labels = labelledApart(networks);
  assert.deepEqual(
    networks.map((n) => labels.get(n.key)),
    [name, ...kept],
    "a no-break space was run into a space, or dropped at an end, as a page never does",
  );
});

it("networks whose keys differ only in spaces a page runs together are told apart", () => {
  const name = "Rig the Skiff";
  const keys = ["orchestration.skiff one", "orchestration.skiff  one", "orchestration.skiff\tone"];
  const networks = keys.map((key) => ({ key, name, carries: name }));
  const told = [...toldApart(networks).values()];
  labelledApart(networks);
  assert.equal(
    new Set(told.map(drawn)).size,
    told.length,
    `two told names read alike once drawn: ${told.map((said) => JSON.stringify(said)).join(" | ")}`,
  );
});

// Only the spaces a page runs together are written out in a key's tell: a no-break space, which
// it draws as it is, reads in the tell as it does in the name and the id.
it("a key's tell keeps a no-break space as the page draws it", () => {
  const name = "Rig the Skiff";
  const keys = ["orchestration.skiff\u00a0one", "orchestration.SKIFF\u00a0ONE"];
  const networks = keys.map((key) => ({ key, name, carries: name }));
  const told = toldApart(networks);
  assert.deepEqual(
    keys.map((key) => told.get(key)),
    keys.map((key) => `${name} (SKIFF\u00a0ONE) [${key}]`),
    "a key's no-break space was written out in its tell, though a page draws it as it is",
  );
});

// The names the page gives its own groups of cells (view.js, names.ts): the
// receptors at the realm's edge, and the cells in no network, by repository
// or by machine.
const OWN = ["Receptors", "Sessions on kestrel", "Lanes on the-longest-machine-in-the-whole-fleet"];

it("a network titled as one of the page's own groups carries its id", () => {
  const titled = (id: string, name: string) => ({
    key: `orchestration.${id}`,
    name,
    carries: name,
  });
  const networks = [
    titled("heron1", "Receptors"),
    titled("heron2", " Sessions on\tkestrel "),
    titled("heron3", "Lanes on the-longest-machine-in-the-whole-fleet-too"),
    titled("heron4", "Chart the Harbour"),
  ];
  const told = toldApart(networks, OWN);
  const labels = labelsApart(networks, told, clip, ROOM);
  assert.deepEqual(
    networks.map((n) => told.get(n.key)),
    [
      "Receptors (HERON1)",
      "Sessions on kestrel (HERON2)",
      "Lanes on the-longest-machine-in-the-whole-fleet-too",
      "Chart the Harbour",
    ],
    "a network titled as one of the page's own groups was told by its title alone",
  );
  assert.deepEqual(
    networks.map((n) => labels.get(n.key)),
    [
      "Receptors (HERON1)",
      "Sessions on kestrel (HERON2)",
      "Lanes on the-longest-machine... (HERON3)",
      "Chart the Harbour",
    ],
    "a network labelled as one of the page's own groups was labelled by its title alone",
  );
});

// The page's own groups are named beside the networks, never as one: a network keyed as
// nothing the node names, as one held by a key the page once kept its groups' names under,
// keeps its own name, and the names told hold the networks alone.
it("a network keeps its name whatever it is keyed beside the page's own groups", () => {
  const name = "Chart the Harbour";
  const networks = OWN.map((_, at) => ({ key: `#own.${at}`, name: `${name} ${at}`, carries: "" }));
  const told = toldApart(networks, OWN);
  const labels = labelsApart(networks, told, clip, ROOM);
  assert.deepEqual(
    networks.map((n) => [told.get(n.key), labels.get(n.key)]),
    networks.map((n) => [n.name, n.name]),
    "a network keyed as the page once kept its own groups took a group's name",
  );
  assert.deepEqual(
    [...told.keys()],
    networks.map((n) => n.key),
    "the page's own groups were told as networks",
  );
});

// A title is told from the page's own groups as it reads: a page draws a no-break space at its
// end as nothing, and a zero-width space anywhere, so either leaves it reading as a group's name.
it("a network titled as a group but for a space it never shows carries its id", () => {
  const titled = (id: string, name: string) => ({ key: `orchestration.${id}`, name, carries: "" });
  const networks = [
    titled("heron1", "Receptors\u00a0"),
    titled("heron2", "Sessions\u200b on kestrel"),
  ];
  const told = toldApart(networks, OWN);
  const labels = labelsApart(networks, told, clip, ROOM);
  for (const n of networks) {
    const id = n.key.slice(n.key.indexOf(".") + 1).toUpperCase();
    assert.ok(told.get(n.key)?.endsWith(`(${id})`), `${told.get(n.key)} read as a group's name`);
    assert.ok(labels.get(n.key)?.endsWith(`(${id})`), `${labels.get(n.key)} read as a group's`);
  }
});

it("networks whose keys differ only in what a page draws as nothing are told apart", () => {
  const name = "Rig the Skiff";
  const keys = ["orchestration.skiff", "orchestration.skiff\u200b", "orchestration.skiff\u2060"];
  const networks = keys.map((key) => ({ key, name, carries: name }));
  const read = [...toldApart(networks).values()].map((said) => drawn(said).replace(/\p{Cf}/gu, ""));
  assert.equal(new Set(read).size, read.length, `two told names read alike: ${read.join(" | ")}`);
});

it("networks sharing a name are told apart by what each carries, then by their ids", () => {
  const told = toldApart([
    { key: "orchestration.skiff1", name: "Rig the Skiff", carries: "Sails" },
    { key: "orchestration.skiff2", name: "Rig the Skiff", carries: "Hull" },
    { key: "orchestration.tern01", name: "Chart the Harbour", carries: "Chart the Harbour" },
    { key: "orchestration.tern02", name: "Chart the Harbour", carries: "Chart the Harbour" },
    { key: "orchestration.heron1", name: "Mend the Nets", carries: "Before the Season" },
  ]);
  assert.deepEqual(
    [...told.values()],
    [
      "Rig the Skiff: Sails",
      "Rig the Skiff: Hull",
      "Chart the Harbour (TERN01)",
      "Chart the Harbour (TERN02)",
      "Mend the Nets",
    ],
    "a name alone keeps it; shared, what it carries, else its id, tells it apart",
  );
});

it("networks whose whole titles repeat are told apart by their ids", () => {
  const told = toldApart([
    { key: "orchestration.gull01", name: "Mend the Sails", carries: "Mainsail" },
    { key: "orchestration.gull02", name: "Mend the Sails", carries: "Mainsail" },
  ]);
  assert.deepEqual(
    [...told.values()],
    ["Mend the Sails: Mainsail (GULL01)", "Mend the Sails: Mainsail (GULL02)"],
    "a title shared whole, with what it carries, is told by its id",
  );
});

it("a title written as another network's told name is told apart by its whole key", () => {
  const whole = (key: string, name: string) => ({ key, name, carries: name });
  const told = toldApart([
    whole("orchestration.skiff1", "Rig the Skiff"),
    whole("orchestration.skiff2", "Rig the Skiff"),
    whole("orchestration.skiff3", "Rig the Skiff (SKIFF1)"),
  ]);
  assert.deepEqual(
    Object.fromEntries(told),
    {
      "orchestration.skiff1": "Rig the Skiff (SKIFF1) [orchestration.skiff1]",
      "orchestration.skiff2": "Rig the Skiff (SKIFF2)",
      "orchestration.skiff3": "Rig the Skiff (SKIFF1) [orchestration.skiff3]",
    },
    "no two read alike, whatever a title says",
  );
});

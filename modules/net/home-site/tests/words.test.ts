// Figures and ages as words, a word quoted as a shell takes it, and the word
// a line names a device by, which finds that device again and no other, as
// net's own lines do (modules/net's src/views/finding.rs).

import assert from "node:assert/strict";
import { test as it } from "node:test";
import {
  age,
  ageless,
  ageSaid,
  degrees,
  escaped,
  formOf,
  fragmentOf,
  momentsOf,
  namedBy,
  naming,
  shellWord,
  typedDegrees,
} from "../words.ts";
import {
  AWAY,
  CONSOLES,
  DECK,
  DEN,
  HALL,
  house,
  LIVING,
  place,
  RECORDS,
  renamed,
  SWITCH,
} from "./house.ts";

it("says degrees to the tenth with its unit, a minus sign below zero and none at zero", () => {
  assert.equal(degrees(21.9), "21.9\u00a0\u00b0C");
  assert.equal(degrees(-3), "\u22123.0\u00a0\u00b0C");
  assert.equal(degrees(-0.01), "0.0\u00a0\u00b0C");
  assert.equal(typedDegrees(22), "22");
  assert.equal(typedDegrees(21.5), "21.5");
});

it("says an age a moment ago under two minutes, then in its largest unit", () => {
  assert.equal(ageSaid(100, 160, "ago"), "a moment ago");
  assert.equal(ageSaid(0, 600, "ago"), "10 minutes ago");
  assert.equal(ageSaid(0, 3 * 3600, "ago"), "3 hours ago");
  assert.equal(ageSaid(0, 3 * 86_400, "ago"), "3 days ago");
});

// A live page is fresh unless it says otherwise, so a row says how old its reading is only once
// that is past a moment, and says it from then on as the page tells its ages again each minute.
it("says a row's age only once it is past a moment, and marks it to be told again so", () => {
  assert.equal(ageSaid(100, 160, "aged"), "", "a reading a moment old said an age");
  assert.equal(ageSaid(0, 119.9, "aged"), "", "a reading under two minutes said an age");
  assert.equal(ageSaid(0, 120, "aged"), "2 minutes ago");
  assert.equal(ageSaid(0, 600, "aged"), "10 minutes ago");
  for (let gap = 0; gap <= 2 * 3600; gap += 1) {
    assert.notEqual(ageSaid(0, gap, "aged"), "a moment ago", `said a moment at ${gap} s`);
  }
  assert.equal(age(100, 160, "aged"), '<span class="age" data-at="100" data-aged></span>');
  assert.equal(age(100, 160), '<span class="age" data-at="100">a moment ago</span>');
  const drawn = `<b>${age(100, 160, "aged")}</b>`;
  assert.equal(ageless(drawn), '<b><span class="age" data-aged></span></b>');
  assert.deepEqual(momentsOf(drawn), ["100"]);
});

// The page tells each age again from its element's marks, so a mark it misread would put
// "a moment ago" back on every fresh row within a minute.
it("reads each form back from the marks its age was drawn with", () => {
  for (const form of ["ago", "aged"] as const) {
    const marks = Object.fromEntries(
      [...age(100, 160, form).matchAll(/ data-(?<mark>[a-z]+)(?:="(?<value>[^"]*)")?/gu)].map(
        (each) => [each.groups?.["mark"] ?? "", each.groups?.["value"] ?? ""],
      ),
    );
    assert.equal(formOf(marks), form, `an age drawn ${form} was read back otherwise`);
  }
});

// A row going from saying nothing to saying its age is told in place, never written anew.
it("takes an age's words out whatever they say, so a minute passing writes nothing", () => {
  for (const form of ["ago", "aged"] as const) {
    assert.equal(ageless(age(100, 160, form)), ageless(age(100, 400, form)), form);
  }
});

it("makes a record's words safe in markup", () => {
  assert.equal(escaped('<b a="1">&'), "&lt;b a=&quot;1&quot;&gt;&amp;");
});

it("quotes a word for a shell as terminal-kit does", () => {
  assert.equal(shellWord("Hall"), "Hall");
  assert.equal(shellWord("10.0.0.30"), "10.0.0.30");
  assert.equal(shellWord("Living Room"), "'Living Room'");
  assert.equal(shellWord("Joel's TV"), "'Joel'\\''s TV'");
  assert.equal(shellWord("a\\b"), "'a'\\\\'b'");
  assert.equal(shellWord(""), "''");
  assert.equal(shellWord("=x"), "'=x'");
  assert.equal(shellWord("--json"), "--json");
});

it("names a device by its name where that finds it and no other", () => {
  assert.equal(naming(house(), place(HALL)), "Hall");
  assert.equal(naming(house(), place(LIVING)), "'Living Room'");
});

it("names a device by its id where its name would find another, or nothing", () => {
  const cases: readonly (readonly [string, string])[] = [
    ["Den", "eero's name"],
    ["10.0.0.41", "the phone's address"],
    ["mac:02:00:00:00:00:41", "the phone's id"],
    ["--json", "an option"],
    ["Living\u200bRoom", "a name with a letter unseen"],
    ["Living\u200dRoom", "a joiner"],
    ["Living\u00adRoom", "a soft hyphen"],
    ["Living\u0007Room", "a control"],
    ["Living\u00a0Room", "a blank but the space"],
    ["Living Room\ufe0f", "a selector"],
    ["a".repeat(33), "a name past a row"],
    [`${"a".repeat(15)} ${"b".repeat(15)}`, "a name past a row once quoted"],
    ["Living  Room", "two blanks running"],
  ];
  for (const [name, what] of cases) {
    const read = house(renamed(LIVING, name));
    assert.equal(naming(read, place(LIVING, read)), "mac:02:00:00:00:00:90", what);
  }
  const widest = house(renamed(LIVING, "a".repeat(32)));
  assert.equal(naming(widest, place(LIVING, widest)), "a".repeat(32), "the widest kept");
});

it("names a device by its id where another device answers at its address too", () => {
  const shared = RECORDS.map((record) =>
    record.key === `device:${DEN}` ? { ...record, addresses: ["10.0.0.90"] } : record,
  );
  const read = house(renamed(LIVING, "Den", shared));
  assert.equal(naming(read, place(LIVING, read)), "mac:02:00:00:00:00:90");
});

it("names a device by its name in any case, as net's finder takes it", () => {
  const read = house(renamed(DEN, "living room"));
  assert.equal(
    naming(read, place(LIVING, read)),
    "mac:02:00:00:00:00:90",
    "two share it in some case",
  );
});

it("names a device in an address the way the network page does, and reads it back", () => {
  const read = house();
  assert.equal(fragmentOf(read, place(LIVING)), "living-room");
  assert.equal(namedBy(read, "#device=living-room")?.id, LIVING);
  assert.equal(namedBy(read, "#device=nowhere"), undefined);
  assert.equal(namedBy(read, "#device=%E0%A4%A"), undefined, "a fragment that doesn't decode");
  const twice = house(renamed(DEN, "Living-Room"));
  assert.equal(fragmentOf(twice, place(LIVING, twice)), LIVING);
});

// A TV's address was its id while a console of its name was on and its slug once that went
// away, and only the form written now landed, so a link kept from before opened nothing.
it("reads back an address by a device's id, whatever form it is written in now", () => {
  const alone = house();
  assert.equal(fragmentOf(alone, place(LIVING, alone)), "living-room");
  // The page writes an id's colons as %3A, so a kept link names it so.
  const written = `#device=${encodeURIComponent(LIVING)}`;
  assert.equal(namedBy(alone, written)?.id, LIVING, "its id no longer landed");
  const twice = house(renamed(DEN, "Living-Room"));
  assert.equal(namedBy(twice, "#device=living-room"), undefined, "a shared slug landed");
  assert.equal(namedBy(twice, written)?.id, LIVING);
});

// Net names a switch read without its hardware address by the bare id `switch`, which is a
// console's slug; that address, the page's own for the console, opened the switch.
it("reads back an address as the page writes it before a device whose id it is", () => {
  const closet = { key: "device:switch", kind: "device", id: "switch", name: "Closet" };
  const read = house([...RECORDS, ...CONSOLES, closet]);
  assert.equal(fragmentOf(read, place(SWITCH, read)), "switch");
  assert.equal(namedBy(read, "#device=switch")?.id, SWITCH, "its slug opened another's id");
  assert.equal(namedBy(read, "#device=closet")?.id, "switch");
});

// Docked, a console is on by its dock's address, and net adds the Wi-Fi one its id named while
// it was away to its own (src/sources/eero_consoles.rs).
it("reads back an address by a console's id away once it is on by its dock's", () => {
  const dock = "mac:02:00:00:00:00:1a";
  const docked = CONSOLES.map((each) => ({
    ...each,
    key: `device:${dock}`,
    id: dock,
    name: "Steam Deck",
    macs: ["02:00:00:00:00:1a", "02:00:00:00:00:18"],
  }));
  const read = house([...RECORDS, ...docked], AWAY);
  const left = `#device=${encodeURIComponent(DECK)}`;
  assert.equal(namedBy(read, left)?.id, dock, "the address it was away by opened nothing");
});

// The network page counts only the devices on the network, and net's finder settles a name
// among those before it looks at the consoles away (src/views/finding.rs).
it("names a device as the network page and net do, whatever console away shares its name", () => {
  const read = house(RECORDS, [{ ...AWAY[0], name: "Living Room" }]);
  const deck = place(DECK, read);
  assert.equal(fragmentOf(read, place(LIVING, read)), "living-room");
  assert.equal(namedBy(read, "#device=living-room")?.id, LIVING);
  assert.equal(naming(read, place(LIVING, read)), "'Living Room'");
  assert.equal(fragmentOf(read, deck), DECK, "a console away took a device's slug");
  assert.equal(namedBy(read, `#device=${DECK}`)?.id, DECK);
  const alone = house(RECORDS, AWAY);
  assert.equal(fragmentOf(alone, place(DECK, alone)), "steam-deck");
  assert.equal(namedBy(alone, "#device=steam-deck")?.id, DECK);
  assert.equal(naming(alone, place(DECK, alone)), "'Steam Deck'");
});

// net keeps two consoles of one name as two (src/sources/eero_consoles.rs), so a house may hold
// two away named alike, and one address mustn't name both.
it("names two consoles away of one name each by its id, and neither by the name", () => {
  const other = "mac:02:00:00:00:00:19";
  const read = house(RECORDS, [...AWAY, { ...AWAY[0], key: `away:${other}`, id: other }]);
  for (const id of [DECK, other]) {
    assert.equal(fragmentOf(read, place(id, read)), id, `${id} took the name both hold`);
    assert.equal(namedBy(read, `#device=${id}`)?.id, id, `${id}'s own address didn't land`);
    assert.equal(naming(read, place(id, read)), id, `${id} was named by a word both answer`);
  }
  assert.equal(namedBy(read, "#device=steam-deck"), undefined, "the name both hold landed");
});

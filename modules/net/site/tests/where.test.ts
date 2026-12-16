// What device an address lands the network page on, as others link to it,
// what landing there opens, and what the address says of what is open.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { idOf, LINE_IN } from "../outline.ts";
import { houseOf } from "../storeys.ts";
import {
  addressed,
  addressOf,
  askedOf,
  following,
  landingOn,
  linkedTo,
  notThere,
  opening,
} from "../where.ts";
import { beforeEero, IDS, networkFrom, records, type Told } from "./house.ts";

it("a device's On the Map row lands on it, its mac's colons encoded as eero writes them", () => {
  // modules/eero's rows.rs writes each colon of `device=mac:<mac>` as %3A.
  assert.equal(
    linkedTo(networkFrom(), "#device=mac%3A00%3A00%3A5e%3A00%3A53%3A10"),
    "mac:00:00:5e:00:53:10",
  );
});

/** Where each device's own address, as the page writes it, lands, by the device. */
function landings(these: readonly Told[] = records): { ids: string[]; landed: (string | null)[] } {
  const network = networkFrom(these);
  const ids = network.devices.map((device) => device.id);
  const landed = network.devices.map((device) => linkedTo(network, addressOf(network, device)));
  return { ids, landed };
}

it("every device's own address, by its name, lands back on it", () => {
  const { ids, landed } = landings();
  assert.deepEqual(landed, ids);
  const network = networkFrom();
  const kestrel = network.devices.find((device) => device.id === IDS.kestrel);
  assert.ok(kestrel, "the house holds kestrel");
  assert.equal(addressOf(network, kestrel), "#device=kestrel");
});

it("two devices of one name are each addressed by net's id, and land on it", () => {
  const printer = records.find((each) => each["name"] === "Hall printer");
  assert.ok(printer, "the house has its printer");
  const twin = { ...printer, key: "device:mac:00:00:5e:00:53:1f", id: "mac:00:00:5e:00:53:1f" };
  const network = networkFrom([...records, twin]);
  const drawn = network.devices.find((device) => device.id === twin.id);
  assert.ok(drawn, "the twin was read");
  assert.equal(addressOf(network, drawn), "#device=mac%3A00%3A00%3A5e%3A00%3A53%3A1f");
  const { ids, landed } = landings([...records, twin]);
  assert.deepEqual(landed, ids);
});

it("a name one device alone has lands on it, though another's id reads the same", () => {
  // Net gives some ids no colon (a switch read without its address is `switch`), and the
  // house's page links a device by its name: a console named Switch is `switch` on both pages.
  const printer = records.find((each) => each["name"] === "Hall printer");
  assert.ok(printer, "the house has its printer");
  const bare = { ...printer, key: "device:switch", id: "switch", name: "Garage switch" };
  const id = "mac:00:00:5e:00:53:2f";
  const named = { ...printer, key: `device:${id}`, id, name: "Switch" };
  const network = networkFrom([...records, bare, named]);
  const drawn = network.devices.find((device) => device.id === id);
  assert.ok(drawn, "the one named Switch was read");
  assert.equal(addressOf(network, drawn), "#device=switch");
  assert.equal(linkedTo(network, "#device=switch"), id, "the address the pages write for it");
  assert.equal(linkedTo(network, "#device=garage-switch"), "switch", "the other, by name");
  // With no device so named, the address is the other's own, by its id, as it always was.
  assert.equal(linkedTo(networkFrom([...records, bare]), "#device=switch"), "switch");
});

it("a bare name and mycelium's #host= still land, since an old address never breaks", () => {
  const network = networkFrom();
  assert.deepEqual(
    [
      linkedTo(network, "#kestrel"),
      linkedTo(network, "#host=kestrel"),
      linkedTo(network, "#device=Kestrel"),
    ],
    [IDS.kestrel, IDS.kestrel, IDS.kestrel],
  );
});

it("an address naming no device opens on none", () => {
  const network = networkFrom();
  assert.equal(linkedTo(network, "#device=mac%3A00%3A00%3A5e%3A00%3A53%3Aff"), null);
  assert.equal(linkedTo(network, ""), null);
});

it("an address that doesn't decode opens on none, rather than stopping the page", () => {
  const network = networkFrom();
  assert.equal(linkedTo(network, "#device=%"), null);
  assert.equal(linkedTo(network, "#device=mac%3A00%E0%A4%A"), null);
});

it("landing on a device opens its storey and the device inside it", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(opening(IDS.kestrel, house), [
    idOf("storey", IDS.upstairs),
    idOf("device", IDS.kestrel),
  ]);
  // One heard on no link net can name stands with the router, and opens there.
  assert.deepEqual(opening(IDS.wren, house), [
    idOf("storey", IDS.basement),
    idOf("device", IDS.wren),
  ]);
});

it("landing on a Wi-Fi point opens its storey, and on the modem the line in", () => {
  const house = houseOf(networkFrom());
  assert.deepEqual(opening(IDS.main, house), [idOf("storey", IDS.main)]);
  assert.deepEqual(opening("modem", house), [LINE_IN]);
  assert.equal(opening("mac:nowhere", house), undefined);
});

it("a device open on one storey that is heard on another next is opened there", () => {
  // As a laptop carried downstairs is: eero joins it to the main floor's point.
  const roamed = records
    .filter((record) => record.key !== `link:${IDS.upstairs}|${IDS.kestrel}`)
    .map((record) =>
      record.key === `device:${IDS.kestrel}`
        ? { ...record, path: { through: [IDS.main, IDS.basement, "modem"] } }
        : record,
    );
  const house = houseOf(networkFrom(roamed));
  const was = [idOf("storey", IDS.upstairs), idOf("device", IDS.kestrel)];
  const now = [idOf("storey", IDS.main), idOf("device", IDS.kestrel)];
  assert.deepEqual(following(was, house), now);
  assert.equal(following(now, house), now, "a way that still stands was made again");
  // A storey open alone stays the reader's, and so does a device that is gone, for the walk
  // to shut.
  const storey = [idOf("storey", IDS.upstairs)];
  assert.equal(following(storey, house), storey);
  const gone = [idOf("storey", IDS.upstairs), idOf("device", "mac:gone")];
  assert.equal(following(gone, house), gone);
});

it("an address asks for a device only in a form that names one", () => {
  assert.equal(askedOf("#device=kestrel"), "kestrel");
  assert.equal(askedOf("#host=hall-printer"), "hall-printer");
  assert.equal(askedOf("#device=mac%3A00%3A00%3A5e%3A00%3A53%3A10"), "mac:00:00:5e:00:53:10");
  assert.equal(askedOf(""), undefined);
  assert.equal(askedOf("#device="), undefined);
  // A bare fragment may be a place on the page, as the skip link's is, so it asks for none.
  assert.equal(askedOf("#outline"), undefined);
  assert.equal(askedOf("#kestrel"), undefined);
  assert.equal(
    askedOf("#device=%"),
    undefined,
    "an address that doesn't decode asked for a device",
  );
});

it("what a link wrote after the # is never said back in the page's voice", () => {
  // The address bar shows the name asked for; the page says only that none answers to it,
  // whatever the name is: a plain one, words with spaces, words with none, or markup.
  const network = networkFrom();
  const none = "No device here now has the name this address gives.";
  for (const name of [
    "osprey",
    "Sign in again at example.test",
    "Sign-in-again-at-example.test",
    "sign_in:at.example.test",
    "<b>x</b>",
  ]) {
    assert.equal(notThere(name, network), none);
  }
});

it("an address is landed on once the mesh has told a storey, and one naming no device says so", () => {
  const network = networkFrom();
  const house = houseOf(network);
  assert.deepEqual(landingOn("#device=kestrel", network, house), {
    opens: [idOf("storey", IDS.upstairs), idOf("device", IDS.kestrel)],
    says: "",
  });
  assert.deepEqual(landingOn("#device=osprey", network, house), {
    opens: undefined,
    says: "No device here now has the name this address gives.",
  });
  // A place on the page, as the skip link's, asks for no device, so nothing is said of it.
  assert.deepEqual(landingOn("#outline", network, house), { opens: undefined, says: "" });
});

it("in the round before eero has written, an address waits for the house and isn't used up", () => {
  // net tells the modem and the switch alone then, so no device of the house is known to be
  // there or not: nothing is said, and the address is tried again once a storey is told.
  const network = networkFrom(beforeEero());
  const house = houseOf(network);
  assert.ok(network.devices.length > 0, "that round tells the modem");
  assert.equal(landingOn("#device=kestrel", network, house), undefined);
  assert.equal(landingOn("#device=osprey", network, house), undefined);
  // The switch stands on the router's storey, which isn't told yet, so it waits too.
  assert.equal(landingOn("#device=closet-switch", network, house), undefined);
  // What is there to open is opened: the modem's line in.
  assert.deepEqual(landingOn("#device=modem", network, house), { opens: [LINE_IN], says: "" });
});

it("a name two devices share opens neither, and the page says so", () => {
  // As a device that names itself after another does: its address by name lands on none.
  const printer = records.find((each) => each["name"] === "Hall printer");
  assert.ok(printer, "the house has its printer");
  const twin = { ...printer, key: "device:mac:00:00:5e:00:53:1f", id: "mac:00:00:5e:00:53:1f" };
  const network = networkFrom([...records, twin]);
  assert.equal(linkedTo(network, "#device=hall-printer"), null);
  assert.equal(
    notThere("hall-printer", network),
    "More than one device here now has the name this address gives.",
  );
  assert.deepEqual(landingOn("#device=hall-printer", network, houseOf(network)), {
    opens: undefined,
    says: "More than one device here now has the name this address gives.",
  });
});

it("the address says the device open deepest, and is bare while none is", () => {
  const network = networkFrom();
  const storey = idOf("storey", IDS.upstairs);
  assert.equal(addressed([storey, idOf("device", IDS.kestrel)], network), "#device=kestrel");
  assert.deepEqual(
    [addressed([storey], network), addressed([LINE_IN], network), addressed([], network)],
    ["", "", ""],
  );
  assert.equal(addressed([idOf("device", "mac:gone")], network), "");
});

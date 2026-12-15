// What a thing open says under its rows: short pairs of a label and a
// value, and the ways out of it as words wearing a key each. A value is
// markup, each word of a record made safe before it joins one. Nothing
// here touches the page, so each case is proven in node.

import { pageOf } from "./line.ts";
import type { Device, Network, Sensor, Television, Thermostat } from "./model.ts";
import { homeOf, type Machine, type Mycelium } from "./mycelium.ts";
import { strengthOf } from "./outline.ts";
import { unansweredOf } from "./standing.ts";
import { endAt, type House, linkBetween, MODEM, mediumOf, via } from "./storeys.ts";
import { addressOf } from "./where.ts";
import { age, dbm, degrees, escaped, lasted, linkSpeed, plural, v4 } from "./words.ts";

/** A label and its value, the value markup. */
type Fact = readonly [label: string, value: string];

/** A way out of a thing: where it goes, the words for it and the key that follows it. */
interface Way {
  readonly href: string;
  readonly words: string;
  readonly key: string;
}

/** What each of net's sources is called where a fact says who read it. */
const READ_BY: ReadonlyMap<string, string> = new Map([["modem", "the modem's own pages"]]);

/** Words set in the mono face: an address. */
function code(words: string): string {
  return `<span class="code" translate="no">${escaped(words)}</span>`;
}

/** The pairs drawn as a list of terms, or nothing where there is none. */
function facts(pairs: readonly (Fact | undefined)[]): string {
  const said = pairs.filter((pair) => pair !== undefined);
  return said.length === 0
    ? ""
    : `<dl class="facts">${said.map(([label, value]) => `<dt>${escaped(label)}</dt><dd>${value}</dd>`).join("")}</dl>`;
}

/** The ways out of the thing open deepest, each a link wearing its own key. */
function ways(found: readonly (Way | undefined)[]): string {
  const links = found
    .filter((each) => each !== undefined)
    .map(
      (each) =>
        `<a href="${escaped(each.href)}" data-way="${each.key}">${escaped(each.words)} <kbd>${each.key}</kbd></a>`,
    );
  return links.length === 0 ? "" : `<p class="ways"><i>open in</i> ${links.join(" ")}</p>`;
}

/** The machine `device` is, as mycelium sees it, where mycelium runs on it. */
function machineOf(mycelium: Mycelium, device: Device): Machine | undefined {
  return mycelium.machines.find((each) => each.name === device.name);
}

/** A machine's cells in a few words: how many, and how many of them wait on Joel. */
function cellsSaid(machine: Machine): string {
  const count = [...machine.cells.values()].reduce((sum, n) => sum + n, 0);
  const waiting = machine.cells.get("needs-you") ?? 0;
  return waiting === 0 ? plural(count, "cell") : `${plural(count, "cell")}, ${waiting} waiting`;
}

/** What `device` is addressed by, as a fact. */
function addressFact(device: Device): Fact | undefined {
  const address = v4(device);
  return address === undefined ? undefined : ["address", code(address)];
}

/** When eero first saw `device`, and what mycelium runs on it, as the facts that end a device's. */
function standingFacts(
  device: Device,
  mycelium: Mycelium,
  now: number,
): readonly (Fact | undefined)[] {
  const machine = machineOf(mycelium, device);
  return [
    device.joinedAt === undefined ? undefined : ["joined", age(device.joinedAt, now)],
    machine === undefined ? undefined : ["in the mycelium", escaped(cellsSaid(machine))],
  ];
}

/**
 * A thermostat's target, by the way it's set: the one temperature it heats or cools to,
 * both bounds in auto, and nothing more while it's off. A bound not in force is left out,
 * since it would read as one the house is held to. Labelled target rather than set to, so
 * the pair doesn't say to twice.
 */
function setFact({ mode, targetC, heatBelowC, coolAboveC }: Thermostat): Fact | undefined {
  if (mode === undefined) {
    return undefined;
  }
  const to = (c: number | undefined) => (c === undefined ? "" : ` to ${degrees(c)}`);
  if (mode === "heat" || mode === "cool") {
    return ["target", `${mode}${to(targetC)}`];
  }
  if (mode === "auto" && heatBelowC !== undefined && coolAboveC !== undefined) {
    return ["target", `auto, ${degrees(heatBelowC)} to ${degrees(coolAboveC)}`];
  }
  return ["target", escaped(mode)];
}

/** A room sensor as a fact: its room, the temperature there and whether someone is. */
function sensorFact({ name, temperatureC, occupied }: Sensor): Fact | undefined {
  const there = occupied === undefined ? "" : occupied ? "someone there" : "empty";
  const said = [temperatureC === undefined ? "" : degrees(temperatureC), there].filter(Boolean);
  return said.length === 0 ? undefined : [name, said.join(", ")];
}

/**
 * A thermostat's own facts, ahead of the rest of a device's: what it last read and when, once
 * it stopped answering, as its row then says no figure; its target; the humidity; and
 * each room sensor.
 */
function thermostatFacts(thermostat: Thermostat, now: number): readonly (Fact | undefined)[] {
  const { answering, readAt, temperatureC, humidity, sensors } = thermostat;
  const when = readAt === undefined ? "" : `, read ${age(readAt, now)}`;
  return [
    answering || temperatureC === undefined
      ? undefined
      : ["temperature", `${degrees(temperatureC)}${when}`],
    setFact(thermostat),
    humidity === undefined ? undefined : ["humidity", `${Math.round(humidity)}%`],
    ...sensors.map(sensorFact),
  ];
}

/**
 * A TV's own facts: its power, where it gave a word of it, and the app on its screen while it
 * answers, since an old answer's app isn't on it now. An app net names with no name says
 * nothing, rather than an empty fact.
 */
function televisionFacts({ power, answering, app }: Television): readonly (Fact | undefined)[] {
  return [
    power === undefined ? undefined : ["power", escaped(power)],
    app === undefined || app === "" || !answering ? undefined : ["on screen", escaped(app)],
  ];
}

/** The facts a device net asks itself says of itself, ahead of what its network says. */
function ownFacts(device: Device, now: number): readonly (Fact | undefined)[] {
  return [
    ...(device.thermostat === undefined ? [] : thermostatFacts(device.thermostat, now)),
    ...(device.television === undefined ? [] : televisionFacts(device.television)),
  ];
}

/** What the facts of a device read beside the device itself. */
interface Reading {
  readonly network: Network;
  readonly house: House;
  readonly mycelium: Mycelium;
  /** Now, in seconds since the epoch. */
  readonly now: number;
  /** Whether net's feeds are live, so what the records say was read now. */
  readonly live: boolean;
}

/**
 * The facts of a device heard now, opened on its storey: a thermostat's or
 * a TV's own first, then that its way out isn't known, where net gave it
 * none, then its signal, its address,
 * its channel, when it was heard and by whom, and what stands of it.
 */
function deviceFacts(device: Device, traced: boolean, reading: Reading): string {
  const { network, mycelium, now } = reading;
  const link = linkBetween(network, device.id, via(network, device));
  const signal = link?.signalDbm;
  const by = device.source === undefined ? "" : `, by ${escaped(device.source)}`;
  return facts([
    ...ownFacts(device, now),
    traced ? undefined : ["way out", "not known"],
    signal === undefined ? undefined : ["signal", `${dbm(signal)} dBm, ${strengthOf(signal).word}`],
    addressFact(device),
    link?.channel === undefined ? undefined : ["channel", String(link.channel)],
    device.readAt === undefined ? undefined : ["heard", `${age(device.readAt, now)}${by}`],
    ...standingFacts(device, mycelium, now),
  ]);
}

/**
 * The ways out of a device: its place on the home page, for a thermostat or a TV, whose
 * controls live there, named as this page names it, since the home page reads an address by
 * the same rule, on c for its controls, since h is a motion key on the map and a motion key
 * never navigates; and the mycelium map, for a machine mycelium runs on.
 */
function deviceWays(device: Device, network: Network, mycelium: Mycelium): string {
  const machine = machineOf(mycelium, device);
  const placed = device.thermostat !== undefined || device.television !== undefined;
  return ways([
    placed
      ? {
          href: `../home/${addressOf(network, device)}`,
          words: "its controls on the home page",
          key: "c",
        }
      : undefined,
    machine === undefined
      ? undefined
      : { href: `../${homeOf(machine.name)}`, words: "the mycelium map", key: "m" },
  ]);
}

/**
 * The facts of a storey: what its point reaches and how, and its address. The router reaches
 * the modem whether or not net read the modem this time, by the cable net still tells.
 */
function storeyFacts(point: Device, reading: Reading): string {
  const { network, house } = reading;
  const up = via(network, point);
  const far = up === undefined ? undefined : house.byId.get(up);
  const link = linkBetween(network, point.id, up);
  const channel = link?.channel === undefined ? "" : ` on channel ${link.channel}`;
  const how = mediumOf(link) === "wifi" ? `by Wi-Fi${channel}` : "by wire";
  const name = up === MODEM || (far !== undefined && far === house.modem) ? "the modem" : far?.name;
  return facts([
    name === undefined
      ? undefined
      : ["reaches", `<span translate="no">${escaped(name)}</span>, ${how}`],
    addressFact(point),
  ]);
}

/** The modem's own fact: its address in the house, and how long it has been on. */
function modemFact(modem: Device): Fact {
  const address = v4(modem);
  const on = modem.upS === undefined ? "" : `on for ${lasted(modem.upS)}`;
  return ["the modem", [address === undefined ? "" : code(address), on].filter(Boolean).join(", ")];
}

/** How the router reaches the modem: by wire, from which of its ports and how fast. */
function routerFact(modem: Device, { network, house }: Reading): Fact | undefined {
  const { gateway } = house;
  const link = linkBetween(network, modem.id, gateway?.id);
  if (link === undefined || gateway === undefined) {
    return undefined;
  }
  const { port } = endAt(link, gateway.id);
  const from = port === undefined ? "" : ` from its port ${escaped(port)}`;
  const speed = link.speedMbps === undefined ? "" : `, ${linkSpeed(link.speedMbps)}`;
  return ["the router", `by wire${from}${speed}`];
}

/** When the modem was last read, and from where. */
function readFact(modem: Device, now: number): Fact | undefined {
  if (modem.readAt === undefined) {
    return undefined;
  }
  const by = READ_BY.get(modem.source ?? "") ?? modem.source;
  const from = by === undefined ? "" : `, from ${escaped(by)}`;
  return ["read", `${age(modem.readAt, now)}${from}`];
}

/**
 * What the line in says of a modem whose pages don't answer, where its facts would stand:
 * that it hasn't answered, for how long, and why, in net's own words. net tells no modem
 * then, so nothing of it is drawn as it last stood.
 */
function unansweredFact({ network, now }: Reading): Fact | undefined {
  const unanswered = unansweredOf(network, "modem");
  if (unanswered === undefined) {
    return undefined;
  }
  const { since, why } = unanswered;
  const long = since === undefined ? "" : ` for ${age(since, now, "for")}`;
  return ["the modem", `no answer${long}${escaped(why)}`];
}

/**
 * The facts of the line in: the modem, how the router reaches it, and when it was read; or,
 * while its pages don't answer, that they don't.
 */
function lineFacts(reading: Reading): string {
  const { modem } = reading.house;
  return modem === undefined
    ? facts([unansweredFact(reading)])
    : facts([modemFact(modem), routerFact(modem, reading), readFact(modem, reading.now)]);
}

/**
 * The ways out of the line in: the modem's own page, at the address net read the modem's
 * pages at, which it tells as the modem's own in the house. So the way is offered only while
 * those pages answer there, and never from what they say of the modem's place on its
 * provider's network, which no browser in the house opens.
 */
function lineWays(house: House): string {
  const page = house.modem === undefined ? undefined : pageOf(v4(house.modem));
  return ways([
    page === undefined ? undefined : { href: page, words: "the modem's page", key: "o" },
  ]);
}

export type { Reading };
export { deviceFacts, deviceWays, lineFacts, lineWays, storeyFacts };

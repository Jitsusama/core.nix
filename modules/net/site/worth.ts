// What is worth a look, and where it is said. net names each concern in a
// whole sentence; the outline says each on the row it belongs to, in a few
// gold words on the storey or the line in, and when that row opens as a row
// of its own or on its device's. The page draws the line where net does,
// so nothing here decides what is a concern, only where one stands and
// how briefly it reads. Nothing here touches the page.

import type { Channel, Concern, Device, Network } from "./model.ts";
import { endAt, type House, linkBetween, MODEM, MODEM_NAMED, via } from "./storeys.ts";
import { dbm, lasted, linkSpeed } from "./words.ts";

/** A sentence's own stop, which a phrase joined to others drops. */
const STOP = /\.$/u;
/**
 * The channel a concern about the modem's line names, as net words one
 * (modules/net/src/room.rs): by its number, or, for a wide one, which has
 * none, by where it sits, in megahertz to a tenth.
 */
const CHANNEL = /channel (?:(?<number>\d+)|at (?<megahertz>[\d.]+) MHz)/u;
const PERCENT = 100;
const MEGA = 1e6;
/** How far a channel may sit from the megahertz net says and be the one: a tenth's rounding. */
const NEAR_MHZ = 0.051;
/**
 * net's kind for a thing of the house whose own pages have stopped answering, as the switch
 * (modules/net/src/sources/switch.rs). net tells no device for it then, so it has no row.
 */
const UNANSWERED = "unanswered";
/** What such a sentence opens with, up to its first stop: what is silent and for how long. */
const CLAUSE = /^[^;.]*/u;
/** Its subject, what it did, and for how long, as net words one. */
const SILENT = /^(?<subject>.+?) (?<did>hasn't answered) for (?<span>.+)$/u;

/** The row a concern is said on: a storey, by its point, or the line in. */
type Place = { readonly storey: string } | "line";

/** A row of its own for something worth a look, inside the row it belongs to. */
interface Look {
  readonly name: string;
  readonly says: string;
  /** How full its meter is drawn, from none to whole, where it has one. */
  readonly share: number | undefined;
  readonly figure: string;
  /** net's own sentence, said where the pointer rests on it. */
  readonly whole: string;
}

/**
 * The concerns the outline says: every one but the internet's own ceiling,
 * which is the line's speed and no fault, in net's order, worst first.
 */
function looksOf(network: Network): readonly Concern[] {
  return network.concerns.filter((concern) => concern.kind !== "ceiling");
}

/**
 * Where `concern` is said: the line in for the modem's, read or not, since net files the
 * router's cable to it on the modem by its id; else the storey its device is on. A thing
 * that stopped answering and has no row is said on the line in too, the one row that stands
 * for the house's own wiring, rather than nowhere; any other concern about a device the
 * house doesn't draw is left unsaid, since its words would name nothing a reader can find.
 */
function placeOf(concern: Concern, house: House): Place | undefined {
  if (concern.device === MODEM || concern.device === house.modem?.id) {
    return "line";
  }
  const row = house.rowOf(concern.device);
  const point = row === undefined ? undefined : house.storeys[row]?.point.id;
  if (point === undefined) {
    return concern.kind === UNANSWERED ? "line" : undefined;
  }
  return { storey: point };
}

/** The concerns said on the storey of the point `id`, worst first. */
function onStorey(network: Network, house: House, id: string): readonly Concern[] {
  return looksOf(network).filter((concern) => {
    const place = placeOf(concern, house);
    return place !== undefined && place !== "line" && place.storey === id;
  });
}

/** The concerns said on the line in, worst first. */
function onLine(network: Network, house: House): readonly Concern[] {
  return looksOf(network).filter((concern) => placeOf(concern, house) === "line");
}

/** The concerns about the device `id` itself. */
function about(network: Network, id: string): readonly Concern[] {
  return looksOf(network).filter((concern) => concern.device === id);
}

/** The channel down that `concern` names among the modem's, when it names one of them. */
function channelOf(concern: Concern, house: House): Channel | undefined {
  const named = CHANNEL.exec(concern.on ?? "")?.groups;
  const down = house.modem?.modem?.downstream ?? [];
  if (named?.["number"] !== undefined) {
    const number = Number(named["number"]);
    return down.find((each) => each.channel === number);
  }
  const megahertz = Number(named?.["megahertz"]);
  return down.find(
    (each) =>
      each.channel === undefined &&
      each.frequencyHz !== undefined &&
      Math.abs(each.frequencyHz / MEGA - megahertz) < NEAR_MHZ,
  );
}

/** The signal `device` is heard at by what it hangs from, where net gives one. */
function signalOf(network: Network, device: Device): number | undefined {
  return linkBetween(network, device.id, via(network, device))?.signalDbm;
}

/** What net's sentence `says` opens with, up to its first stop. */
function clauseOf(says: string): string {
  return CLAUSE.exec(says)?.[0] ?? says;
}

/** `concern` in a few words, as its row says it shut. */
function phraseOf(concern: Concern, house: House): string {
  const unread = concern.device === MODEM ? MODEM_NAMED : concern.device;
  const name = house.byId.get(concern.device)?.name ?? unread;
  switch (concern.kind) {
    case "busy":
      return `its ${concern.on ?? "Wi-Fi"} radio is busy`;
    case "weak":
      return `${name} is faintly heard`;
    case "slow":
      return `${name} is on a slow cable`;
    case "fills":
      return `${name} fills the line ${concern.on ?? ""}`.trim();
    case UNANSWERED:
      return clauseOf(concern.says);
    default:
      return concern.says.replace(STOP, "");
  }
}

/**
 * What a shut row says of `concerns`, its own: the worst alone, in a few
 * words, since the rest are said once the row opens; and nothing where
 * there is none. Several channels losing data are one saying, counted.
 */
function saidOf(concerns: readonly Concern[], house: House): string {
  const [worst] = concerns;
  if (worst === undefined) {
    return "";
  }
  const lost = concerns.filter((concern) => concern.kind === "lost").length;
  if (worst.kind === "lost") {
    return lost === 1 ? "one channel is losing data" : `${lost} channels are losing data`;
  }
  return phraseOf(worst, house);
}

/** What a device's own row says of `concern` about it, after its band. */
function onDevice(concern: Concern, network: Network, device: Device): string {
  const signal = signalOf(network, device);
  const link = linkBetween(network, device.id, via(network, device));
  switch (concern.kind) {
    case "weak":
      return signal === undefined ? "faint" : `faint, ${dbm(signal)} dBm`;
    case "slow":
      return link?.speedMbps === undefined
        ? "slow cable"
        : `slow cable, ${linkSpeed(link.speedMbps)}`;
    case "fills":
      return `fills the line ${concern.on ?? ""}`.trim();
    default:
      return concern.says.replace(STOP, "");
  }
}

/** A busy radio as a row: its name, the word, a meter of how busy and the share. */
function busyLook(concern: Concern, point: Device): Look {
  const radio = point.radios.find((each) => each.name === concern.on);
  const busy = radio?.busyPct;
  return {
    name: `${concern.on ?? "Wi-Fi"} radio`,
    says: "busy",
    share: busy === undefined ? undefined : Math.min(1, Math.max(0, busy / PERCENT)),
    figure: busy === undefined ? "" : `${busy}%`,
    whole: concern.says,
  };
}

/** A storey's own concern as a row inside it; one about a device on it is that device's row's. */
function storeyLook(concern: Concern, network: Network, house: House): Look | undefined {
  const point = house.byId.get(concern.device);
  if (point === undefined || !point.roles.includes("access-point")) {
    return undefined;
  }
  if (concern.kind === "busy") {
    return busyLook(concern, point);
  }
  if (concern.kind === "slow") {
    const far = concern.other ?? via(network, point);
    const link = linkBetween(network, point.id, far);
    const end = link === undefined ? undefined : endAt(link, point.id).port;
    return {
      name: end === undefined ? "Its cable" : `Its cable, port ${end}`,
      says: "slow",
      share: undefined,
      figure: link?.speedMbps === undefined ? "" : linkSpeed(link.speedMbps),
      whole: concern.says,
    };
  }
  return {
    name: point.name,
    says: concern.says.replace(STOP, ""),
    share: undefined,
    figure: "",
    whole: concern.says,
  };
}

/** The rows of what is worth a look on the storey of the point `id`, its own alone. */
function storeyLooks(network: Network, house: House, id: string): readonly Look[] {
  return onStorey(network, house, id).flatMap(
    (concern) => storeyLook(concern, network, house) ?? [],
  );
}

/** `said` after `name` where it opens with it, so a row doesn't say its own name twice. */
function afterName(said: string, name: string): string {
  return said.startsWith(`${name} `) ? said.slice(name.length).trimStart() : said;
}

/**
 * A thing that stopped answering as a row on the line in: its name, that it hasn't answered,
 * and for how long as its one figure, each from net's own sentence; or, where net words its
 * silence another way, what that sentence opens with, after the row's name where it opens
 * with that, and no figure.
 */
function silentLook(concern: Concern): Look {
  const said = clauseOf(concern.says);
  const parts = SILENT.exec(said)?.groups;
  const name = parts?.["subject"] ?? `The ${concern.device}`;
  return {
    name,
    says: parts?.["did"] ?? afterName(said, name),
    share: undefined,
    figure: parts?.["span"] ?? "",
    whole: concern.says,
  };
}

/**
 * A concern on the line in as a row: a channel losing data by its number, or by where it sits
 * as net says it for a wide one; a thing that stopped answering by its name and how long; else
 * net's words.
 */
function lineLook(concern: Concern, house: House): Look {
  if (concern.kind === UNANSWERED) {
    return silentLook(concern);
  }
  const channel = channelOf(concern, house);
  const { modem } = house;
  const lost = channel?.uncorrectable;
  if (concern.kind !== "lost" || channel === undefined) {
    return {
      name: "The modem",
      says: concern.says.replace(STOP, ""),
      share: undefined,
      figure: "",
      whole: concern.says,
    };
  }
  const since = modem?.upS === undefined ? "" : `, in ${lasted(modem.upS)}`;
  const sits = CHANNEL.exec(concern.on ?? "")?.groups?.["megahertz"];
  return {
    name: `Channel ${channel.channel ?? `at ${sits} MHz`}, down`,
    says: `data lost past mending${since}`,
    share: undefined,
    figure: lost === undefined ? "" : lost.toLocaleString("en-CA"),
    whole: concern.says,
  };
}

/** The rows of what is worth a look on the line in. */
function lineLooks(network: Network, house: House): readonly Look[] {
  return onLine(network, house).map((concern) => lineLook(concern, house));
}

/** The channels down that net names as losing data. */
function losing(network: Network, house: House): ReadonlySet<Channel> {
  return new Set(
    onLine(network, house)
      .filter((concern) => concern.kind === "lost")
      .flatMap((concern) => channelOf(concern, house) ?? []),
  );
}

export type { Look };
export { about, lineLooks, losing, onDevice, onLine, onStorey, saidOf, storeyLooks };

// The outline drawn: the house, a storey a row, then the line in; each row
// opened in place under itself, a storey to what is worth a look there and
// its devices, a device to its trace, the line in to its channels. While a
// name is being found the outline is the devices that match, wherever they
// are. What each row says is outline.ts's, the marks are marks.ts's and
// the facts under a thing open facts.ts's. The cursor is never in the
// markup: the kit's walk marks it on the rows drawn, so moving it draws
// nothing.

import type { Standing } from "../../local-sites/kit/feed.ts";
import {
  deviceFacts,
  deviceWays,
  lineFacts,
  lineWays,
  type Reading,
  storeyFacts,
} from "./facts.ts";
import { flowing, stripOf, stripSaid } from "./line.ts";
import {
  CLOCK,
  DOWN,
  doing,
  LOOK,
  lineIn,
  meter,
  OFF,
  signal,
  stop,
  storey,
  strip,
  UP,
} from "./marks.ts";
import type { Channel, Device } from "./model.ts";
import {
  type DeviceSaid,
  deviceOf,
  deviceSaid,
  type Found,
  foundIn,
  foundSaid,
  idOf,
  LINE_IN,
  lineSaid,
  litOf,
  nowOf,
  type Said,
  signalOf,
  spanIn,
  storeySaid,
  whereOf,
} from "./outline.ts";
import { emptyOf, staleOf, unhousedOf } from "./standing.ts";
import { joinsOf, litBy, type Storey } from "./storeys.ts";
import { type Stop, traceOf } from "./trace.ts";
import { addressOf } from "./where.ts";
import { age, escaped, rate } from "./words.ts";
import { type Look, lineLooks, losing, onLine, onStorey, storeyLooks } from "./worth.ts";

/** What the reader has made of the outline, which a drawing shows. */
interface Shown {
  /** The rows opened in place, the outermost first: each holds the next. */
  readonly path: readonly string[];
  /** What the find holds, which makes the outline the devices that match. */
  readonly query: string;
}

/** What a drawing reads all the way down. */
interface Drawing extends Reading {
  readonly shown: Shown;
}

/** What a row is, for `node` to draw: its name among the rows, its cells and what it opens to. */
interface Row {
  readonly id: string;
  readonly level: number;
  readonly classes: string;
  /** Where it's home, when it has an address a link can carry; else it's pressed, not followed. */
  readonly href?: string;
  readonly cells: string;
  /** What it holds once open. A row found holds nothing, and a press goes to where it is. */
  readonly inside?: () => string;
}

/**
 * One row of the outline as the kit's walk reads one: a treeitem named by
 * its data-id, its own line first, pressed whole, a link where the thing has
 * an address and a button where it hasn't, and under it a group of what it
 * holds when it's on the open path. A row that holds nothing says nothing
 * of being open, so the right arrow leaves it be.
 */
function node(row: Row, { path }: Shown): string {
  const holds = row.inside !== undefined;
  const open = holds && path.includes(row.id);
  const deepest = holds && path.at(-1) === row.id;
  const top = row.level === 1;
  const pressed = `class="${top ? "line" : "kid"}"`;
  const line =
    row.href === undefined
      ? `<button type="button" ${pressed} tabindex="-1">${row.cells}</button>`
      : `<a ${pressed} href="${escaped(row.href)}" tabindex="-1">${row.cells}</a>`;
  const held =
    open && row.inside !== undefined
      ? `<div class="${top ? "in" : "deep"}" role="group">${row.inside()}</div>`
      : "";
  const classes = `node ${row.classes}${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  const expanded = holds ? ` aria-expanded="${open}"` : "";
  return `<div class="${classes}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${row.level}"${expanded} aria-selected="false">${line}${held}</div>`;
}

/** The parts of what a row says, a dot between them. */
function dotted(parts: readonly string[]): string {
  return parts.filter(Boolean).join(" \u00b7 ");
}

/** What is worth a look on a row, in gold words, with its diamond on a row of the house. */
function gold({ asks, whole }: Said, diamond: boolean): string {
  return asks === ""
    ? ""
    : `<span class="asks" title="${escaped(whole)}">${diamond ? LOOK : ""}${escaped(asks)}</span>`;
}

/**
 * A device's band, led by what a thermostat or a TV is doing as its one mark, which sits
 * against the band as its icon; or, once it stopped answering, that it hasn't, and for how
 * long where net heard it before, in the page's own quiet words ahead of the band.
 */
function own({ doing: shown, quiet, says }: DeviceSaid, now: number): string {
  const band = escaped(says);
  if (shown !== undefined) {
    return [doing(shown), band].filter(Boolean).join(" ");
  }
  if (quiet === undefined) {
    return band;
  }
  const long = quiet.since === undefined ? "" : ` for ${age(quiet.since, now, "for")}`;
  return dotted([`no answer${long}`, band]);
}

/** The cells of a row at the outline's own level: its drawing, name, words and one figure. */
function lineCells(mark: string, name: string, says: string, figure: string): string {
  return `<span class="sap">${mark}</span><span class="name">${name}</span><span class="says">${says}</span><span class="when">${escaped(figure)}</span>`;
}

/** A name anyone may have chosen, set as words and left out of what a translator reads. */
function named(name: string): string {
  return `<span translate="no">${escaped(name)}</span>`;
}

/** Something worth a look as a row of its own, the diamond where a device's mark would be. */
function lookRow(look: Look): string {
  const drawn = look.share === undefined ? "" : ` ${meter(look.share)}`;
  return `<p class="kid worth" title="${escaped(look.whole)}"><span class="g">${LOOK}</span><span class="what">${escaped(look.name)}</span><span class="says">${escaped(look.says)}${drawn}</span><span class="num">${escaped(look.figure)}</span></p>`;
}

/** One stop of a trace: its mark, its name, how it reaches the next and how fast. */
function hop(each: Stop): string {
  const by = each.hop === undefined ? "" : each.hop.medium;
  return `<li class="hop ${by}"><span class="g">${stop(each.mark)}</span><span class="what" translate="no">${escaped(each.name)}</span><span class="says">${escaped(each.hop?.by ?? "")}</span><span class="num">${escaped(each.hop?.rate ?? "")}</span></li>`;
}

/** A device's way out, as a line of stops. */
function trace(stops: readonly Stop[]): string {
  return `<ol class="trace" aria-label="Its way out to the internet, hop by hop">${stops.map(hop).join("")}</ol>`;
}

/**
 * A device heard on a storey: its mark, name, band and one figure, opened to its trace, its
 * facts and its ways out. A device holds no row, so the one open is the row open deepest,
 * whose ways out the keys follow.
 */
function deviceNode(device: Device, drawing: Drawing): string {
  const { network, house, mycelium, shown } = drawing;
  const said = deviceSaid(device, network);
  const mark = signal(signalOf(device, network));
  const words = dotted([own(said, drawing.now), gold(said, false)]);
  return node(
    {
      id: idOf("device", device.id),
      level: 2,
      classes: "device",
      href: addressOf(network, device),
      cells: `<span class="g">${mark}</span><span class="what" translate="no">${escaped(device.name)}</span><span class="says">${words}</span><span class="num">${escaped(said.figure)}</span>`,
      inside: () => {
        const stops = traceOf(device, network, house);
        return (
          (stops === undefined ? "" : trace(stops)) +
          deviceFacts(device, stops !== undefined, drawing) +
          deviceWays(device, network, mycelium)
        );
      },
    },
    shown,
  );
}

/** The device open on the path, when one is, and when it's heard on a storey. */
function tracedOf(drawing: Drawing): Device | undefined {
  const id = deviceOf(drawing.shown.path.at(-1));
  const device = id === undefined ? undefined : drawing.house.byId.get(id);
  return device === undefined || drawing.house.rowOf(device.id) === undefined ? undefined : device;
}

/** One storey: its windows, its name, what is worth a look and what it carries. */
function storeyNode(each: Storey, at: number, drawing: Drawing): string {
  const { network, house, shown } = drawing;
  const { point, devices, ground } = each;
  const id = idOf("storey", point.id);
  const join = joinsOf(network, house)[at];
  const traced = tracedOf(drawing);
  const lit = traced !== undefined && litBy(network, house, traced).has(at);
  const worth = onStorey(network, house, point.id).length > 0;
  const mark = storey(
    devices.map((device) => litOf(device, network)),
    { roof: at === 0, ground, worth },
  );
  const said = storeySaid(each, network, house, drawing.live);
  return node(
    {
      id,
      level: 1,
      classes: `floor${join === undefined ? "" : ` ${join}`}${lit ? " lit" : ""}`,
      cells: lineCells(
        mark,
        named(point.name),
        dotted([escaped(said.says), gold(said, true)]),
        said.figure,
      ),
      inside: () =>
        storeyLooks(network, house, point.id).map(lookRow).join("") +
        devices.map((device) => deviceNode(device, drawing)).join("") +
        storeyFacts(point, drawing),
    },
    shown,
  );
}

/** A row of the line in that holds nothing to open: its mark, its name, a drawing or words. */
function lineRow(cells: {
  readonly mark: string;
  readonly name: string;
  readonly says: string;
  readonly figure: string;
  readonly whole?: string;
}): string {
  const whole = cells.whole === undefined ? "" : ` title="${escaped(cells.whole)}"`;
  return `<p class="kid"><span class="g">${cells.mark}</span><span class="what">${cells.name}</span><span class="says">${cells.says}</span><span class="num"${whole}>${escaped(cells.figure)}</span></p>`;
}

/** One way of the line: its channels as a strip, and what flows that way now. */
function wayRow(
  way: "down" | "up",
  channels: readonly Channel[],
  flow: number | undefined,
  lost: ReadonlySet<Channel>,
): string {
  if (channels.length === 0 && flow === undefined) {
    return "";
  }
  const bars = stripOf(channels, way, way === "down" ? lost : new Set());
  return lineRow({
    mark: way === "down" ? DOWN : UP,
    name: way === "down" ? "Down" : "Up",
    says: bars.length === 0 ? "" : strip(bars, stripSaid(bars, way)),
    figure: flow === undefined ? "" : rate(flow),
  });
}

/** From this many megabits a second, the last test's figure is said whole. */
const WHOLE_FROM = 10;

/** A speed as the last test's figure says it: whole megabits from ten up, a tenth under. */
function tested(mbps: number): string {
  return mbps >= WHOLE_FROM ? String(Math.round(mbps)) : mbps.toFixed(1);
}

/** When the line was last tested, and what it measured each way. */
function testedRow(drawing: Drawing): string {
  const { internet } = drawing.network;
  if (internet?.measuredAt === undefined) {
    return "";
  }
  const { downMbps: down, upMbps: up } = internet;
  return lineRow({
    mark: CLOCK,
    name: "Last tested",
    says: age(internet.measuredAt, drawing.now),
    figure: [
      down === undefined ? "" : `${tested(down)} \u2193`,
      up === undefined ? "" : `${tested(up)} \u2191`,
    ]
      .filter(Boolean)
      .join(" "),
    whole: [
      down === undefined ? "" : `${rate(down)} down`,
      up === undefined ? "" : `${rate(up)} up`,
    ]
      .filter(Boolean)
      .join(", "),
  });
}

/** The line in: the modem and the provider, opened to its channels and its last test. */
function lineNode(drawing: Drawing): string {
  const { network, house, shown } = drawing;
  if (house.modem === undefined && network.internet === undefined) {
    return "";
  }
  const said = lineSaid(network, house, drawing.live);
  const worth = onLine(network, house).length > 0;
  const channels = house.modem?.modem;
  const flow = flowing(network);
  return node(
    {
      id: LINE_IN,
      level: 1,
      classes: "floor line-in",
      cells: lineCells(
        lineIn(worth),
        "The line in",
        dotted([named(said.says), escaped(said.aside), gold(said, true)]),
        said.figure,
      ),
      inside: () =>
        lineLooks(network, house).map(lookRow).join("") +
        wayRow("down", channels?.downstream ?? [], flow.down, losing(network, house)) +
        wayRow("up", channels?.upstream ?? [], flow.up, new Set()) +
        testedRow(drawing) +
        lineFacts(drawing) +
        lineWays(house),
    },
    shown,
  );
}

/**
 * What stands under the house while eero isn't answering: one quiet line saying the house is
 * as eero last read it, how long ago, and why in net's own words. Said once, where the reader
 * is looking, since every storey above it is drawn from that reading, and the line in's
 * provider and what the house carries with them.
 */
function staleLine({ network, house, now }: Drawing): string {
  const stale = house.storeys.length === 0 ? undefined : staleOf(network);
  if (stale === undefined) {
    return "";
  }
  const when = stale.at === undefined ? "" : `, ${age(stale.at, now)}`;
  return `<p class="fact more">${escaped(stale.lead)}${when}${escaped(stale.why)}</p>`;
}

/**
 * The game consoles off the network, in one quiet line under the storeys: each its mark with
 * nothing lit, its name, and when it was last on where net knows. Off is no fault, so nothing
 * of it is worth a look, and nothing is drawn where none is off.
 */
function awayLine({ network, now }: Drawing): string {
  // The spaces are for a reader, a copy and a find: the flex drops them to the eye.
  const each = network.away.map(({ name, since }) => {
    const when = since === undefined ? "" : ` <span class="ago">last on ${age(since, now)}</span>`;
    return `<span class="off">${OFF}${named(name)}${when}</span>`;
  });
  return each.length === 0 ? "" : `<p class="away">${each.join(" ")}</p>`;
}

/** A device's name, or what else of it a find matched, with what matched marked. */
function marked(name: string, query: string): string {
  const [at, end] = spanIn(name, query) ?? [];
  return at === undefined
    ? escaped(name)
    : `${escaped(name.slice(0, at))}<mark>${escaped(name.slice(at, end))}</mark>${escaped(name.slice(end))}`;
}

/** What a device drawn at the outline's own level says: its name, its words and its figure. */
interface Small {
  readonly name: string;
  readonly says: string;
  readonly figure: string;
}

/** The cells of a device found, drawn at the outline's own level under its own small mark. */
function smallCells(device: Device, { name, says, figure }: Small, drawing: Drawing): string {
  const mark = signal(signalOf(device, drawing.network));
  return `<span class="sap">${mark}</span><span class="name" translate="no">${name}</span><span class="says">${says}</span><span class="when">${escaped(figure)}</span>`;
}

/**
 * What a found row says: where the device is, what it says there, and what the find matched;
 * and that it is heard now, while eero answers and the page is live.
 */
function foundSays({ device, by }: Found, drawing: Drawing): { says: string; figure: string } {
  const { network, house, shown } = drawing;
  const said = deviceSaid(device, network);
  const matched = by === undefined ? "" : `<span translate="no">${marked(by, shown.query)}</span>`;
  return {
    says: dotted([
      named(whereOf(device, house)),
      own(said, drawing.now),
      gold(said, false),
      matched,
    ]),
    figure: nowOf(network, drawing.live).trim(),
  };
}

/** The devices a find matches, wherever they are, then how many of the house's they are. */
function foundNodes(drawing: Drawing): string {
  const { house, network, shown } = drawing;
  const found = foundIn(house, shown.query);
  if (found.length === 0) {
    return `<p class="empty">No device is named like <span translate="no">${escaped(shown.query.trim())}</span>.</p>`;
  }
  const rows = found.map((each) => {
    const { says, figure } = foundSays(each, drawing);
    return node(
      {
        id: idOf("device", each.device.id),
        level: 1,
        classes: "floor found",
        href: addressOf(network, each.device),
        cells: smallCells(
          each.device,
          { name: marked(each.device.name, shown.query), says, figure },
          drawing,
        ),
      },
      shown,
    );
  });
  return `${rows.join("")}<p class="fact more">${escaped(foundSaid(found.length, house))}</p>`;
}

/**
 * The outline: the storeys, the consoles away, then the line in, then what
 * is said of the house while eero isn't answering; or, while the find holds a name, every
 * device like it. Where eero has told no storey, as in the round before
 * its daemon has written, the house's place says why, over the line in.
 * Nothing where net tells no device, which the page says in its own words.
 */
function outline(reading: Reading, shown: Shown): string {
  const drawing: Drawing = { ...reading, shown };
  if (shown.query.trim() !== "") {
    return foundNodes(drawing);
  }
  const unhoused = unhousedOf(reading.network, reading.house);
  return (
    (unhoused === "" ? "" : `<p class="empty">${escaped(unhoused)}</p>`) +
    reading.house.storeys.map((each, at) => storeyNode(each, at, drawing)).join("") +
    awayLine(drawing) +
    lineNode(drawing) +
    staleLine(drawing)
  );
}

/**
 * What stands in the outline's place while net's feeds stand as `state`:
 * the sentence saying why no row is drawn, where none is, whatever the find
 * holds; else the outline of what was `read`, with nothing said as now that
 * wasn't read now, not while net is away or the server gone. Nothing before
 * net has told every kind, which the foot says.
 */
function placed(
  state: Standing["state"] | undefined,
  read: Omit<Reading, "live"> | undefined,
  shown: Shown,
): string {
  const empty = emptyOf(state, read?.network);
  if (read === undefined || empty !== "") {
    return empty === "" ? "" : `<p class="empty">${escaped(empty)}</p>`;
  }
  return outline({ ...read, live: state === "live" }, shown);
}

export { outline, placed, type Shown };

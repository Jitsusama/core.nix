// The outline drawn: the house, a storey a row, then the line in, then
// those at rest folded into one row; each row opened in place under
// itself, a storey to what is worth a look there and its devices, a device
// to its trace, the line in to its channels. While a name is being found
// the outline is the devices that match, wherever they are. What each row
// says is outline.ts's, the marks are marks.ts's and the facts under a
// thing open facts.ts's. The cursor is never in the markup: the kit's walk
// marks it on the rows drawn, so moving it draws nothing.

import {
  deviceFacts,
  deviceWays,
  lineFacts,
  lineWays,
  type Reading,
  restingFacts,
  storeyFacts,
} from "./facts.ts";
import { flowing, stripOf, stripSaid } from "./line.ts";
import {
  ASLEEP,
  CLOCK,
  DOWN,
  LOOK,
  lineIn,
  meter,
  signal,
  stop,
  storey,
  strip,
  UP,
} from "./marks.ts";
import type { Channel, Device } from "./model.ts";
import {
  AT_REST,
  deviceOf,
  deviceSaid,
  type Found,
  foundIn,
  foundSaid,
  idOf,
  LINE_IN,
  lineSaid,
  litOf,
  MORE_AT_REST,
  moreSaid,
  RESTING_LISTED,
  restingSaid,
  restSaid,
  type Said,
  signalOf,
  storeySaid,
  whereOf,
} from "./outline.ts";
import { joinsOf, litBy, type Storey } from "./storeys.ts";
import { type Stop, traceOf } from "./trace.ts";
import { addressOf } from "./where.ts";
import { ago, escaped, rate } from "./words.ts";
import { type Look, lineLooks, losing, onLine, onStorey, storeyLooks } from "./worth.ts";

/** What the reader has made of the outline, which a drawing shows. */
interface Shown {
  /** The rows opened in place, the outermost first: each holds the next. */
  readonly path: readonly string[];
  /** The folds opened: those at rest, and the rest of them. */
  readonly unfolded: ReadonlySet<string>;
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
  /**
   * What it holds once open. A fold holds nothing and opens what follows
   * it; a row found holds nothing either, and a press goes to where it is.
   */
  readonly inside?: (deepest: boolean) => string;
  readonly folds?: boolean;
}

/**
 * One row of the outline as the kit's walk reads one: a treeitem named by
 * its data-id, its own line first, pressed whole, a link where the thing has
 * an address and a button where it hasn't, and under it a group of what it
 * holds when it's on the open path. A row that neither holds nor folds says
 * nothing of being open, so the right arrow leaves it be.
 */
function node(row: Row, { path, unfolded }: Shown): string {
  const folds = row.folds === true;
  const holds = row.inside !== undefined;
  const open = (folds ? unfolded.has(row.id) : path.includes(row.id)) && (holds || folds);
  const deepest = holds && path.at(-1) === row.id;
  const top = row.level === 1;
  const pressed = `class="${top ? "line" : "kid"}"`;
  const line =
    row.href === undefined
      ? `<button type="button" ${pressed} tabindex="-1">${row.cells}</button>`
      : `<a ${pressed} href="${escaped(row.href)}" tabindex="-1">${row.cells}</a>`;
  const held =
    open && row.inside !== undefined
      ? `<div class="${top ? "in" : "deep"}" role="group">${row.inside(deepest)}</div>`
      : "";
  const classes = `node ${row.classes}${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  const expanded = holds || folds ? ` aria-expanded="${open}"` : "";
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

/** A device heard on a storey: its mark, name, band and one figure, opened to its trace. */
function deviceNode(device: Device, drawing: Drawing): string {
  const { network, house, mycelium, shown } = drawing;
  const said = deviceSaid(device, network);
  return node(
    {
      id: idOf("device", device.id),
      level: 2,
      classes: "device",
      href: addressOf(network, device),
      cells: `<span class="g">${signal(signalOf(device, network, house))}</span><span class="what" translate="no">${escaped(device.name)}</span><span class="says">${dotted([escaped(said.says), gold(said, false)])}</span><span class="num">${escaped(said.figure)}</span>`,
      inside: (deepest) => {
        const stops = traceOf(device, network, house);
        return (
          (stops === undefined ? "" : trace(stops)) +
          deviceFacts(device, stops !== undefined, drawing) +
          (deepest ? deviceWays(device, mycelium) : "")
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
  const said = storeySaid(each, network, house);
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
  lost: ReadonlySet<number>,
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
    says: escaped(ago(internet.measuredAt, drawing.now)),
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
  const said = lineSaid(network, house);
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
        dotted([named(said.says), gold(said, true)]),
        said.figure,
      ),
      inside: (deepest) =>
        lineLooks(network, house).map(lookRow).join("") +
        wayRow("down", channels?.downstream ?? [], flow.down, losing(network, house)) +
        wayRow("up", channels?.upstream ?? [], flow.up, new Set()) +
        testedRow(drawing) +
        lineFacts(drawing) +
        (deepest ? lineWays(house) : ""),
    },
    shown,
  );
}

/** A device's name with what the find matched in it marked. */
function marked(name: string, query: string): string {
  const at = name.toLowerCase().indexOf(query.trim().toLowerCase());
  if (at === -1 || query.trim() === "") {
    return escaped(name);
  }
  const end = at + query.trim().length;
  return `${escaped(name.slice(0, at))}<mark>${escaped(name.slice(at, end))}</mark>${escaped(name.slice(end))}`;
}

/** What a device drawn at the outline's own level says: its name, its words and its figure. */
interface Small {
  readonly name: string;
  readonly says: string;
  readonly figure: string;
}

/** The cells of a device drawn at the outline's own level: at rest, or found. */
function smallCells(device: Device, { name, says, figure }: Small, drawing: Drawing): string {
  const { network, house } = drawing;
  return `<span class="sap"><span class="napping">${signal(signalOf(device, network, house))}</span></span><span class="name" translate="no">${name}</span><span class="says">${says}</span><span class="when">${escaped(figure)}</span>`;
}

/** A device at rest, a row at the outline's own level, opened to where it was last heard. */
function restingNode(device: Device, drawing: Drawing): string {
  const { network, house, mycelium, now, shown } = drawing;
  const said = restingSaid(device, house, now);
  return node(
    {
      id: idOf("device", device.id),
      level: 1,
      classes: "floor resting",
      href: addressOf(network, device),
      cells: smallCells(
        device,
        { name: escaped(device.name), says: escaped(said.says), figure: said.figure },
        drawing,
      ),
      inside: (deepest) =>
        restingFacts(device, drawing) + (deepest ? deviceWays(device, mycelium) : ""),
    },
    shown,
  );
}

/** Those at rest: one row folding them, and opened, the last heard first at its own level. */
function restNodes(drawing: Drawing): string {
  const { house, now, shown } = drawing;
  if (house.resting.length === 0) {
    return "";
  }
  const fold = node(
    {
      id: AT_REST,
      level: 1,
      classes: "floor fold group",
      folds: true,
      cells: `<span class="sap">${ASLEEP}</span><span class="name">At rest</span><span class="says">${escaped(restSaid(house, now))}</span><span class="when"></span>`,
    },
    shown,
  );
  if (!shown.unfolded.has(AT_REST)) {
    return fold;
  }
  const whole = shown.unfolded.has(MORE_AT_REST) || house.resting.length <= RESTING_LISTED;
  const listed = whole ? house.resting : house.resting.slice(0, RESTING_LISTED);
  const more = whole
    ? ""
    : node(
        {
          id: MORE_AT_REST,
          level: 1,
          classes: "floor fold more",
          folds: true,
          cells: `<span class="sap"></span><span class="rest">${escaped(moreSaid(house, now))}</span>`,
        },
        shown,
      );
  return fold + listed.map((device) => restingNode(device, drawing)).join("") + more;
}

/** What a found row says: where the device is, what it says there, and what the find matched. */
function foundSays({ device, by }: Found, drawing: Drawing): { says: string; figure: string } {
  const { network, house, now, shown } = drawing;
  const resting = house.resting.includes(device);
  const said = resting ? restingSaid(device, house, now) : deviceSaid(device, network);
  const where = resting ? "at rest" : named(whereOf(device, house));
  const matched = by === undefined ? "" : `<span translate="no">${marked(by, shown.query)}</span>`;
  return {
    says: dotted([where, escaped(said.says), gold(said, false), matched]),
    figure: resting ? said.figure : "now",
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
        classes: "floor resting found",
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
 * The outline: the storeys, the line in, then those at rest behind their
 * fold, or, while the find holds a name, every device like it; and nothing
 * where the house holds none, which the page says in its own words.
 */
function outline(reading: Reading, shown: Shown): string {
  const drawing: Drawing = { ...reading, shown };
  if (shown.query.trim() !== "") {
    return foundNodes(drawing);
  }
  return (
    reading.house.storeys.map((each, at) => storeyNode(each, at, drawing)).join("") +
    lineNode(drawing) +
    restNodes(drawing)
  );
}

export { outline, type Shown };

// The outline drawn: a row for each device in the house, opened in place
// to its controls, its facts and its way to its entry on the network; a
// control opened to the values it may take, each with the line that sets
// it, shown whole, and net's ask for the same act kept on its row for a
// press to send. What each row says is outline.ts's and the drawings are
// marks.ts's. The cursor is never in the markup: the kit's walk marks it
// on the rows drawn, so moving it draws nothing.

import { CHOSEN, control, dial, pad, padlock, printer, screen } from "./marks.ts";
import type { House, Lock, Place, Printer, Sensor } from "./model.ts";
import {
  type Control,
  controlsOf,
  inkLow,
  type PlaceSaid,
  placeSaid,
  type Value,
} from "./outline.ts";
import { age, degrees, escaped, fragmentOf } from "./words.ts";

/** What the reader has opened, the outermost first: each row holds the next. */
interface Shown {
  readonly path: readonly string[];
}

/** What a drawing reads: the house, now in seconds, and what is open. */
interface Drawing {
  readonly house: House;
  readonly now: number;
  readonly shown: Shown;
}

/** A row as the kit's walk reads one: its id, its level, its own line and what it holds. */
interface Row {
  readonly id: string;
  readonly level: number;
  readonly classes: string;
  readonly cells: string;
  /** The line a press copies, on a value that sets one. */
  readonly line?: string;
  /** What a press asks of net where the page may act, and whether only at a second press. */
  readonly ask?: string;
  readonly twice?: true;
  /** What it holds once open; a row with none holds nothing, so it says nothing of opening. */
  readonly inside?: () => string;
}

/**
 * One row of the outline: a treeitem named by its data-id, its own line first, pressed
 * whole, and under it, when it's on the open path, a group of what it holds.
 */
function node(row: Row, { path }: Shown): string {
  const holds = row.inside !== undefined;
  const open = holds && path.includes(row.id);
  const deepest = holds && path.at(-1) === row.id;
  const pressed = `class="${row.level === 1 ? "line" : "kid"}"`;
  const held =
    open && row.inside !== undefined
      ? `<div class="${row.level === 1 ? "in" : "deep"}" role="group">${row.inside()}</div>`
      : "";
  const classes = `node ${row.classes}${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  const expanded = holds ? ` aria-expanded="${open}"` : "";
  const line = row.line === undefined ? "" : ` data-line="${escaped(row.line)}"`;
  const ask = row.ask === undefined ? "" : ` data-ask="${escaped(row.ask)}"`;
  const twice = row.twice === true ? " data-twice" : "";
  return `<div class="${classes}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${row.level}"${expanded}${line}${ask}${twice} aria-selected="false"><button type="button" ${pressed} tabindex="-1">${row.cells}</button>${held}</div>`;
}

/** A name anyone may have chosen, set as words and left out of what a translator reads. */
function named(name: string): string {
  return `<span translate="no">${escaped(name)}</span>`;
}

/** Words set in the mono face, as a line to type is. */
function code(words: string): string {
  return `<code class="code" translate="no">${escaped(words)}</code>`;
}

/**
 * What a value with no line says instead, on its row and to a press on it: that net can't name
 * it, where the device stands, or that none reaches it from what the device said. The row and
 * the press take their words from one place, so the two can't tell a reader different reasons.
 */
interface Unlined {
  readonly row: string;
  readonly press: string;
}

const UNNAMED: Unlined = {
  row: "net can't name it in a line",
  press: "Net can't name that app in a line, as its id isn't one net takes.",
};
const STANDS: Unlined = { row: "where it stands", press: "It stands there already." };
const UNREACHED: Unlined = {
  row: "no line is sure to reach it now",
  press: "No line is sure to reach that now.",
};

/**
 * Why a value has no line. That net can't name it comes first: an app on screen stands there
 * too, and saying so would tell the reader nothing is left to do of one no line can reach.
 */
function unlined(unnamed: boolean, chosen: boolean): Unlined {
  if (unnamed) {
    return UNNAMED;
  }
  return chosen ? STANDS : UNREACHED;
}

/**
 * What a press on a drawn value with no line says, read back from the classes `valueNode`
 * gives its row, so the page asks the same two things the drawing told.
 */
function unlinedSaid(classes: { contains(token: string): boolean }): string {
  return unlined(classes.contains("unnamed"), classes.contains("chosen")).press;
}

/**
 * A value a control may take: where it stands marked, and the line that sets it shown whole,
 * or, where it has none, whether that is because net can't name it, because it stands there
 * or because no line is sure to reach it from what the device said.
 */
function valueNode(value: Value, shown: Shown): string {
  const says =
    value.line === undefined ? unlined(value.unnamed === true, value.chosen).row : code(value.line);
  return node(
    {
      id: value.id,
      level: 3,
      classes: `value${value.chosen ? " chosen" : ""}${value.unnamed ? " unnamed" : ""}`,
      cells: `<span class="g">${value.chosen ? CHOSEN : ""}</span><span class="what">${named(value.name)}</span><span class="says">${says}</span>`,
      ...(value.line === undefined ? {} : { line: value.line }),
      ...(value.ask === undefined ? {} : { ask: JSON.stringify(value.ask) }),
      ...(value.twice === true ? { twice: true as const } : {}),
    },
    shown,
  );
}

/**
 * A control: its mark, its name, where it stands and what it takes, opened to its values. Once
 * open, a value marked below says where it stands, so its own line leaves that out; where it
 * stands on none of them, as a set point off the step does, its line still says it.
 */
function controlNode(each: Control, shown: Shown): string {
  const told = shown.path.includes(each.id) && each.values.some((value) => value.chosen);
  const standing = each.standing === undefined || told ? "" : named(each.standing);
  return node(
    {
      id: each.id,
      level: 2,
      // Every control wears the one class, so two of them saying alike, as
      // the two set points' range does, read as two of a kind.
      classes: "control",
      cells: `<span class="g">${control(each.kind)}</span><span class="what">${escaped(each.name)}</span><span class="says">${standing}</span><span class="num">${escaped(each.takes)}</span>`,
      inside: () => each.values.map((value) => valueNode(value, shown)).join(""),
    },
    shown,
  );
}

/** A label and its value, the value markup. */
type Fact = readonly [label: string, value: string];

/** The pairs drawn as a list of terms, or nothing where there is none. */
function facts(pairs: readonly (Fact | undefined)[]): string {
  const said = pairs.filter((pair) => pair !== undefined);
  return said.length === 0
    ? ""
    : `<dl class="facts">${said.map(([label, value]) => `<dt>${escaped(label)}</dt><dd>${value}</dd>`).join("")}</dl>`;
}

/** A room sensor as a fact: where it is, how warm, and whether it feels someone there. */
function sensorFact(sensor: Sensor): Fact {
  const warm = sensor.temperatureC === undefined ? "no reading" : degrees(sensor.temperatureC);
  const there =
    sensor.occupied === undefined ? "" : sensor.occupied ? ", someone there" : ", no one there";
  return [sensor.name, `${escaped(warm)}${there}`];
}

/**
 * Who read what a device says, the fact a device that answers ends with; when, its row says
 * above, so a window says it once. A TV that isn't answering has only eero's moment, which is
 * no reading of the TV's own, so it says none.
 */
function readFact(place: Place): Fact | undefined {
  const { is } = place;
  if (is.kind === "console" || is.kind === "box") {
    // Neither is asked for a state: what its row says is eero's, read with the rest of the network.
    return is.readAt === undefined ? undefined : ["Read", "from eero"];
  }
  const by = {
    thermostat: "the thermostat itself",
    television: "the TV itself",
    printer: "the printer itself",
    lock: "the lock itself, over Bluetooth",
  }[is.kind];
  const silent = (is.kind === "television" || is.kind === "printer") && !is.answering;
  return is.readAt === undefined || silent ? undefined : ["Read", `from ${by}`];
}

/**
 * What a printer says under its row: what it's doing, each cartridge and what's left in it,
 * marked where the printer judges it low, the pages it has printed and what model it is, as
 * `home devices NAME` says them.
 */
function printerFacts(asked: Printer): readonly (Fact | undefined)[] {
  const doing: Fact | undefined =
    asked.state.length === 0 ? undefined : ["Doing", escaped(asked.state.join(", "))];
  const inks = asked.ink.map((ink): Fact => {
    const left = ink.leftPercent === undefined ? "" : `${ink.leftPercent}\u00a0% left`;
    const said = [left, ink.state ?? ""].filter(Boolean).join(", ");
    const low = inkLow(ink.state) ? ' class="low"' : "";
    return [`${capitalised(ink.colour)} ink`, `<span${low}>${escaped(said || "not said")}</span>`];
  });
  const pages: Fact | undefined =
    asked.pages === undefined ? undefined : ["Pages printed", String(asked.pages)];
  const model: Fact | undefined =
    asked.model === undefined ? undefined : ["Model", named(asked.model)];
  return [doing, ...inks, pages, model];
}

/**
 * What a lock says under its bolt: its battery, mode, keypad beeps and how long it waits to
 * lock itself, as `home devices NAME` says them; why it didn't answer, while it doesn't; and
 * its Bluetooth address, which its id holds.
 */
function lockFacts(place: Place, lock: Lock): readonly (Fact | undefined)[] {
  const told = (label: string, value: string | undefined): Fact | undefined =>
    value === undefined ? undefined : [label, escaped(value)];
  const beeps = lock.muted === undefined ? undefined : BEEPS[String(lock.muted)];
  // A lock read with no auto-lock said holds none, as net's own view says it.
  const off = lock.readAt === undefined ? undefined : "off";
  const auto = lock.autoLockS === undefined ? off : `after ${lock.autoLockS}\u00a0s`;
  const address = place.id.startsWith("mac:") ? place.id.slice("mac:".length) : undefined;
  return [
    told("Battery", lock.battery),
    told("Mode", lock.mode),
    told("Keypad beeps", beeps),
    told("Auto-lock", auto),
    lock.answering ? undefined : told("Why", lock.reason),
    address === undefined ? undefined : ["Bluetooth", code(address.toUpperCase())],
  ];
}

/** A lock's keypad beeps, by whether it says they're muted. */
const BEEPS: Readonly<Record<string, string>> = { true: "off", false: "on" };

/** A word with its first letter a capital, as a fact's label starts. */
function capitalised(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}

/**
 * What a device says under its controls. How many apps a TV has, its Apps control says, and a
 * TV not answering offers none to count, so no fact says it again. A game console on says its
 * model, address and that eero read it, where eero's reading has a moment; one away, when it
 * was last on, in the kit's own age words, or nothing where it was never seen on, and neither
 * model, address nor reading, whatever its place holds.
 */
function placeFacts(place: Place, now: number): string {
  const { is } = place;
  const address = place.addresses[0];
  const at: Fact | undefined = address === undefined ? undefined : ["Address", code(address)];
  if (is.kind === "console") {
    const model: Fact | undefined = is.model === undefined ? undefined : ["Model", named(is.model)];
    const last: Fact | undefined =
      is.lastOn === undefined ? undefined : ["Last on", age(is.lastOn, now)];
    return is.on ? facts([model, at, readFact(place)]) : facts([last]);
  }
  if (is.kind === "thermostat") {
    const humidity: Fact | undefined =
      is.humidity === undefined ? undefined : ["Humidity", `${Math.round(is.humidity)}\u00a0%`];
    return facts([humidity, ...is.sensors.map(sensorFact), at, readFact(place)]);
  }
  if (is.kind === "printer") {
    return facts([...printerFacts(is), at, readFact(place)]);
  }
  if (is.kind === "lock") {
    return facts([...lockFacts(place, is), readFact(place)]);
  }
  return facts([at, readFact(place)]);
}

/** The way from a device to its entry on the network page, wearing its key. */
function ways(house: House, place: Place): string {
  const href = `../network/#device=${encodeURIComponent(fragmentOf(house, place))}`;
  return `<p class="ways"><i>open</i> <a href="${escaped(href)}" data-way="n">its entry on the network <kbd>n</kbd></a></p>`;
}

/**
 * A device's drawing: a thermostat's dial, a TV's or a box's screen, a printer, a game
 * console's pad, a lock's padlock.
 */
function drawingOf(place: Place, said: PlaceSaid): string {
  switch (place.is.kind) {
    case "thermostat":
      return dial(said);
    case "television":
    case "box":
      return screen(said.doing);
    case "printer":
      return printer(said.doing);
    case "lock":
      return padlock(said.doing);
    default:
      return pad(said.doing);
  }
}

/**
 * What a device holds once open: its controls, its facts and its way to the network, where a
 * console away or a lock has no entry to lead to. One never seen on holds nothing at all.
 */
function placeHeld(place: Place, drawing: Drawing): string {
  const away = (place.is.kind === "console" && !place.is.on) || place.is.kind === "lock";
  return (
    controlsOf(drawing.house, place)
      .map((each) => controlNode(each, drawing.shown))
      .join("") +
    placeFacts(place, drawing.now) +
    (away ? "" : ways(drawing.house, place))
  );
}

/** Whether the device `place` holds anything to open, in `house` at `now`. */
function opens(house: House, place: Place, now: number): boolean {
  return placeHeld(place, { house, now, shown: { path: [] } }) !== "";
}

/**
 * A device in the house: its drawing, name, what it's doing and when it was read, once that is
 * past a moment, as a live page is fresh unless it says otherwise. One that holds nothing says
 * nothing of opening.
 */
function placeNode(place: Place, drawing: Drawing): string {
  const said = placeSaid(place);
  const drawn = drawingOf(place, said);
  const held = placeHeld(place, drawing);
  const empty = held === "";
  const when = said.readAt === undefined ? "" : age(said.readAt, drawing.now, "aged");
  const inside = (): string => held;
  return node(
    {
      id: place.id,
      level: 1,
      classes: `place ${place.is.kind} ${said.doing}`,
      cells: `<span class="sap">${drawn}</span><span class="name">${named(place.name)}</span><span class="says">${escaped(said.says)}</span><span class="when">${when}</span>`,
      ...(empty ? {} : { inside }),
    },
    drawing.shown,
  );
}

/** What stands in the outline's place while the house holds no device net asks itself. */
const NONE =
  '<p class="empty">No thermostat, TV, printer or lock in the house has answered net yet. Each shows here once net has asked it; <code class="code">home devices</code> says the same in a terminal.</p>';

/**
 * What stands in the outline's place while net hasn't told the house and its feed isn't live,
 * the foot saying why.
 */
const UNTOLD =
  '<p class="empty">net hasn\'t told this page the house yet, so no device is drawn. <code class="code">home devices</code> asks net itself in a terminal.</p>';

/** The outline as it stands: a row for each device in the house, or why there is none. */
function outline(drawing: Drawing): string {
  const { places } = drawing.house;
  return places.length === 0 ? NONE : places.map((place) => placeNode(place, drawing)).join("");
}

export type { Drawing, Shown };
export { opens, outline, UNTOLD, unlinedSaid };

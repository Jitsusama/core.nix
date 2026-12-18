// What each row of the home page says, worked out from the house alone:
// a device's one phrase and what its drawing shows, its controls where
// they stand, and each value a control may take with the line that sets
// it, as `home devices` takes it (modules/net's src/home/), and beside it
// the ask net's daemon takes for the same act, as the launcher's rows ask
// it (src/home/act.rs). The line is shown whole, for the reader to copy
// and run; the ask is what a press sends where the sites' server lets the
// page act (acting.ts). Nothing here touches the page, so every case is
// proven in node; draw.ts makes the markup.

import type { House as Act } from "../../local-sites/kit/act.ts";
import type {
  App,
  Box,
  Console,
  House,
  Lock,
  Place,
  Printer,
  Television,
  Thermostat,
} from "./model.ts";
import { degrees, drawn, naming, shellWord, typedDegrees } from "./words.ts";

/** A thermostat's modes, in the order its own screen offers them. */
const MODES = ["off", "heat", "cool", "auto"] as const;
/** The coldest and hottest set point a thermostat takes, and its step, in °C (homekit/). */
const COLDEST = 5;
const HOTTEST = 35;
const STEP = 0.5;
/** How many steps either side of where a set point stands are offered. */
const LEVELS = 6;
/** The keys a TV's remote row offers, each as `home devices NAME press` names it. */
const KEYS = [
  ["Louder", "volume-up"],
  ["Quieter", "volume-down"],
  ["Mute", "mute"],
  ["Play", "play"],
  ["Pause", "pause"],
] as const;
/**
 * The keys net's daemon presses, as its `PRESSED` holds them (src/home/act.rs): Mute is a
 * line's alone, so its row copies its line wherever the page acts.
 */
const PRESSED: ReadonlySet<string> = new Set(["volume-up", "volume-down", "play", "pause"]);
/** The keys a box's remote row offers: those net presses on one (src/home/, APPLE_TV_KEYS). */
const BOX_KEYS = KEYS.filter(([, key]) => PRESSED.has(key));
/** A box's power, each way as its row says it and as `home devices NAME power` takes it. */
const POWER = [
  ["On", "on"],
  ["Standby", "standby"],
] as const;
/** A lock's bolt, each as its row says it and as `home devices NAME` takes it. */
const BOLT = [
  ["Locked", "locked", "lock"],
  ["Unlocked", "unlocked", "unlock"],
] as const;

/** What a device's drawing shows of what it's doing. */
type Doing =
  | "heating"
  | "cooling"
  | "idle"
  | "off"
  | "on"
  | "standby"
  | "unknown"
  | "locked"
  | "unlocked"
  | "jammed"
  | "silent"
  | "away";

/** What a device's own row says: what it's doing, one phrase, and what its drawing shows. */
interface PlaceSaid {
  readonly doing: Doing;
  /** The thermostat's house now, drawn in its dial, or none for a TV or one unread. */
  readonly temperatureC: number | undefined;
  /** Where the thermostat is set to keep the house: one point, two for a range, none off. */
  readonly points: readonly number[];
  readonly says: string;
  /** When what it says was read, which its row tells as its age. */
  readonly readAt: number | undefined;
}

/** A value a control may take: its name, whether it stands there, and the line that sets it. */
interface Value {
  readonly id: string;
  readonly name: string;
  /** Whether the device said it stands there. */
  readonly chosen: boolean;
  /**
   * The line that sets it, whole; none where it stands already, or where no line is sure to
   * reach it from what the device said, as a TV's standby while it doesn't say it's on.
   */
  readonly line?: string;
  /**
   * Set where no line can ever name it, as an app whose id net won't take: unlike a TV that
   * doesn't say it's on, nothing the device says later mends it.
   */
  readonly unnamed?: true;
  /**
   * What net's daemon is asked to set it, by the device's id, where it takes the act at all;
   * none where the line alone reaches it, as a TV's Mute, or where there is no line.
   */
  readonly ask?: Act;
  /** Set where the act is asked only at a second press, as an unlock, which opens the door. */
  readonly twice?: true;
}

/** What a control is, which its mark shows. */
type ControlKind = "mode" | "heat" | "cool" | "power" | "apps" | "remote" | "bolt";

/** One control of a device: where it stands now, what it takes, and its values. */
interface Control {
  readonly id: string;
  readonly kind: ControlKind;
  readonly name: string;
  /** Where it stands now, in words; none where the device didn't say or holds no state. */
  readonly standing: string | undefined;
  /** What it takes, in a few words. */
  readonly takes: string;
  readonly values: readonly Value[];
}

/** A word as a row says it, its first letter a capital. */
function capital(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}

/** The row id of `parts`, under the device `place`. */
function idOf(place: Place, ...parts: readonly string[]): string {
  return [place.id, ...parts].join(" ");
}

/**
 * Where a thermostat is set to keep the house: its one target while it heats or cools, the
 * auto range's two ends, and none while it's off or says no mode.
 */
function pointsOf(thermostat: Thermostat): readonly number[] {
  const { mode, targetC, heatBelowC, coolAboveC } = thermostat;
  const one = (point: number | undefined) => (point === undefined ? [] : [point]);
  switch (mode) {
    case "heat":
      return one(targetC ?? heatBelowC);
    case "cool":
      return one(targetC ?? coolAboveC);
    case "auto":
      return [...one(heatBelowC), ...one(coolAboveC)];
    default:
      return [];
  }
}

/** What a thermostat is set to, as its row says it after what it's doing. */
function setTo(thermostat: Thermostat): string {
  const { mode } = thermostat;
  const points = pointsOf(thermostat);
  const [low, high] = points;
  if (mode === "auto" && low !== undefined && high !== undefined) {
    return `kept ${degrees(low)} to ${degrees(high)}`;
  }
  return low === undefined || mode === undefined ? (mode ?? "") : `${mode} to ${degrees(low)}`;
}

function thermostatSaid(thermostat: Thermostat): PlaceSaid {
  const running = thermostat.running ?? "";
  const doing: Doing = thermostat.answering
    ? thermostat.mode === "off"
      ? "off"
      : running === "heating" || running === "cooling"
        ? running
        : "idle"
    : "silent";
  const now = thermostat.temperatureC;
  const parts = [
    thermostat.answering ? "" : "not answering",
    now === undefined ? "" : degrees(now),
    running === "" || thermostat.mode === "off" ? "" : running,
    setTo(thermostat),
  ];
  return {
    doing,
    temperatureC: now,
    points: pointsOf(thermostat),
    says: parts.filter(Boolean).join(" \u00b7 "),
    readAt: thermostat.readAt,
  };
}

function televisionSaid(television: Television): PlaceSaid {
  const on = television.power === "on";
  const doing: Doing = television.answering ? (on ? "on" : "standby") : "silent";
  const parts = television.answering
    ? [television.power ?? "", on ? (television.app?.name ?? "") : ""]
    : ["not answering"];
  return {
    doing,
    temperatureC: undefined,
    points: [],
    says: parts.filter(Boolean).join(" \u00b7 "),
    // A TV that isn't answering carries eero's moment, not a reading of its own.
    readAt: television.answering ? television.readAt : undefined,
  };
}

/**
 * A box's row: its power is asked only as it's set, so the row says it isn't known, and its
 * screen is drawn neither lit nor waiting.
 */
function boxSaid(box: Box): PlaceSaid {
  return {
    doing: "unknown",
    temperatureC: undefined,
    points: [],
    says: "power unknown",
    readAt: box.readAt,
  };
}

/** Whether a printer judges a cartridge low, as it says low or very low (src/home/mod.rs). */
function inkLow(state: string | undefined): boolean {
  return state?.endsWith("low") === true;
}

/** A printer's row: what it's doing, then each cartridge it judges low, as net's row says. */
function printerSaid(printer: Printer): PlaceSaid {
  const low = printer.ink.filter((ink) => inkLow(ink.state)).map((ink) => `${ink.colour} ink low`);
  const says = printer.answering ? [...printer.state, ...low].join(", ") : "not answering";
  return {
    doing: printer.answering ? "idle" : "silent",
    temperatureC: undefined,
    points: [],
    says,
    readAt: printer.answering ? printer.readAt : undefined,
  };
}

/**
 * A lock's row: its bolt, then its battery where it's low, the one thing of a lock's to act on,
 * as net's row says; one not answering says so first, its bolt as last read.
 */
function lockSaid(lock: Lock): PlaceSaid {
  const bolt = lock.bolt === "unlocked" || lock.bolt === "jammed" ? lock.bolt : "locked";
  const low =
    lock.battery === "low" || lock.battery === "critical" ? `battery ${lock.battery}` : "";
  const parts = [lock.answering ? "" : "not answering", lock.bolt ?? "", low];
  return {
    doing: lock.answering ? bolt : "silent",
    temperatureC: undefined,
    points: [],
    says: parts.filter(Boolean).join(" \u00b7 "),
    readAt: lock.readAt,
  };
}

/**
 * A game console's row: one light word, on or away. One on is never asked, so on is only what
 * eero last said of it, and its row tells how old that reading is, as every row telling a state
 * read tells it; when one away was last on is its opened part's.
 */
function consoleSaid(console: Console): PlaceSaid {
  const doing: Doing = console.on ? "on" : "away";
  return { doing, temperatureC: undefined, points: [], says: doing, readAt: console.readAt };
}

/** What `place`'s own row says. */
function placeSaid(place: Place): PlaceSaid {
  switch (place.is.kind) {
    case "thermostat":
      return thermostatSaid(place.is);
    case "television":
      return televisionSaid(place.is);
    case "box":
      return boxSaid(place.is);
    case "printer":
      return printerSaid(place.is);
    case "lock":
      return lockSaid(place.is);
    default:
      return consoleSaid(place.is);
  }
}

/** The set points offered either side of `now`, on its steps and inside its bounds. */
function levels(now: number | undefined): readonly number[] {
  const middle = now ?? (COLDEST + HOTTEST) / 2;
  const onStep = Math.round(middle / STEP) * STEP;
  const offered: number[] = [];
  for (let at = -LEVELS; at <= LEVELS; at += 1) {
    const level = onStep + at * STEP;
    if (level >= COLDEST && level <= HOTTEST) {
      offered.push(level);
    }
  }
  return offered;
}

/** A thermostat's controls, each value with the line that sets it. */
function thermostatControls(place: Place, thermostat: Thermostat, word: string): Control[] {
  const line = (...words: readonly string[]) => `home devices ${word} ${words.join(" ")}`;
  const mode = thermostat.mode;
  const point = (name: "heat" | "cool", end: number | undefined): Control => {
    const now = mode === name ? (thermostat.targetC ?? end) : end;
    const stands = now === undefined ? undefined : typedDegrees(now);
    return {
      id: idOf(place, name),
      kind: name,
      name: name === "heat" ? "Heat To" : "Cool To",
      standing: now === undefined ? undefined : degrees(now),
      takes: `${degrees(COLDEST)} to ${degrees(HOTTEST)}, by ${STEP}`,
      values: levels(now).map((level) => {
        const typed = typedDegrees(level);
        const chosen = typed === stands;
        return {
          id: idOf(place, name, typed),
          name: degrees(level),
          chosen,
          ...(chosen ? {} : { line: line(name, typed), ask: set(place, name, typed) }),
        };
      }),
    };
  };
  return [
    {
      id: idOf(place, "mode"),
      kind: "mode",
      name: "Mode",
      standing: mode === undefined ? undefined : capital(mode),
      takes: MODES.join(", "),
      values: MODES.map((each) => ({
        id: idOf(place, "mode", each),
        name: capital(each),
        chosen: each === mode,
        ...(each === mode ? {} : { line: line("mode", each), ask: set(place, "mode", each) }),
      })),
    },
    point("heat", thermostat.heatBelowC),
    point("cool", thermostat.coolAboveC),
  ];
}

/**
 * An app's id as net takes one (modules/net's src/television/apps.rs, `plain_id`): letters,
 * digits, dots and underscores, as Samsung's are, opening with a letter or a digit.
 */
const APP_ID = /^[A-Za-z0-9][A-Za-z0-9._]*$/u;

/**
 * An app as a line names it: none where net wouldn't take its id, since net asks the TV only
 * after the apps its ids name and so holds no other by any word; else its name where that
 * finds it alone, else its id. A name another app of the TV's shares, one that is another
 * app's id (net's finder takes an id first), one that reads as an option and one that doesn't
 * draw as written (a control inside quotes is a key to a terminal that doesn't bracket a
 * paste) are none of them safe, so each is named by its id. The rule above is all that keeps
 * an id safe: every id it takes is plain, so quoting one changes nothing, and no case can
 * reach the quoting. It is kept so a slip in the rule leaves shell syntax inert, though a
 * control would still be a key.
 */
function appWord(apps: readonly App[], app: App): string | undefined {
  if (!APP_ID.test(app.id)) {
    return undefined;
  }
  const sharing = apps.filter((each) => each.name.toLowerCase() === app.name.toLowerCase());
  const anothers = apps.some((each) => each.id === app.name && each.id !== app.id);
  const named = sharing.length === 1 && !anothers && !app.name.startsWith("-") && drawn(app.name);
  return shellWord(named ? app.name : app.id);
}

/**
 * A TV's controls. Its power comes on by its wake and goes to standby by its power key, which
 * turns it either way, so the line to standby is offered only while it says it's on. Its apps
 * and keys reach it only while it's on (net refuses an app opened in standby), so those
 * controls are drawn only then.
 */
function televisionControls(place: Place, television: Television, word: string): Control[] {
  const line = (...words: readonly string[]) => `home devices ${word} ${words.join(" ")}`;
  const standing = television.answering ? television.power : undefined;
  const power: Control = {
    id: idOf(place, "power"),
    kind: "power",
    name: "Power",
    standing: standing === undefined ? undefined : capital(standing),
    takes: "on or standby",
    values: [
      {
        id: idOf(place, "power", "on"),
        name: "On",
        chosen: standing === "on",
        ...(standing === "on" ? {} : { line: line("wake"), ask: set(place, "power", "on") }),
      },
      {
        id: idOf(place, "power", "standby"),
        name: "Standby",
        chosen: standing === "standby",
        ...(standing === "on"
          ? { line: line("press", "power"), ask: set(place, "power", "standby") }
          : {}),
      },
    ],
  };
  if (standing !== "on") {
    return [power];
  }
  const onScreen = television.app;
  const controls = [power];
  if (television.apps.length > 0) {
    controls.push({
      id: idOf(place, "apps"),
      kind: "apps",
      name: "Apps",
      standing: onScreen?.name,
      takes: `${television.apps.length} it has`,
      // An app no line names is said so, the one on screen still marked, so its row says why
      // there's no line rather than that nothing is left to do.
      values: television.apps.map((app) => {
        const shown = app.id === onScreen?.id;
        const called = appWord(television.apps, app);
        const act = shown ? "close" : "open";
        return {
          id: idOf(place, "apps", app.id),
          name: app.name,
          chosen: shown,
          ...(called === undefined
            ? { unnamed: true as const }
            : { line: line("apps", act, called), ask: { do: act, device: place.id, app: app.id } }),
        };
      }),
    });
  }
  controls.push(remote(place, KEYS, word));
  return controls;
}

/** A remote's row of `keys`, each with the line that presses it and, where net presses it, its ask. */
function remote(place: Place, keys: typeof KEYS | typeof BOX_KEYS, word: string): Control {
  return {
    id: idOf(place, "remote"),
    kind: "remote",
    name: "Remote",
    standing: undefined,
    takes: "a key pressed",
    values: keys.map(([name, key]) => ({
      id: idOf(place, "remote", key),
      name,
      chosen: false,
      line: `home devices ${word} press ${key}`,
      ...(PRESSED.has(key) ? { ask: { do: "press" as const, device: place.id, key } } : {}),
    })),
  };
}

/** The ask that sets `place`'s `control` to `to`. */
function set(place: Place, control: string, to: string): Act {
  return { do: "set", device: place.id, control, to };
}

/**
 * A box's controls: its power, whose standing net never reads, so both ways are offered, each
 * by the line that sets it outright; and the keys net presses on one. It holds no apps.
 */
function boxControls(place: Place, word: string): Control[] {
  const power: Control = {
    id: idOf(place, "power"),
    kind: "power",
    name: "Power",
    standing: undefined,
    takes: "on or standby",
    values: POWER.map(([name, to]) => ({
      id: idOf(place, "power", to),
      name,
      chosen: false,
      line: `home devices ${word} power ${to}`,
      ask: set(place, "power", to),
    })),
  };
  return [power, remote(place, BOX_KEYS, word)];
}

/**
 * A lock's bolt: locked or unlocked, each by its line, as `home devices NAME lock` and `unlock`
 * take it. An unlock opens the door, so it is asked only at a second press, which the server
 * holds the page to; a jammed bolt stands at neither, so both are offered.
 */
function lockControls(place: Place, lock: Lock, word: string): Control[] {
  return [
    {
      id: idOf(place, "bolt"),
      kind: "bolt",
      name: "Bolt",
      standing: lock.bolt === undefined ? undefined : capital(lock.bolt),
      takes: "locked or unlocked",
      values: BOLT.map(([name, to, typed]) => {
        const chosen = lock.bolt === to;
        const unlock = to === "unlocked";
        return {
          id: idOf(place, "bolt", to),
          name,
          chosen,
          ...(chosen
            ? {}
            : {
                line: `home devices ${word} ${typed}`,
                ask: set(place, "bolt", to),
                ...(unlock ? { twice: true as const } : {}),
              }),
        };
      }),
    },
  ];
}

/**
 * `place`'s controls, each value with the line that sets it, naming it so it alone is found; a
 * game console and a printer hold none yet.
 */
function controlsOf(house: House, place: Place): readonly Control[] {
  const word = naming(house, place);
  switch (place.is.kind) {
    case "thermostat":
      return thermostatControls(place, place.is, word);
    case "television":
      return televisionControls(place, place.is, word);
    case "box":
      return boxControls(place, word);
    case "lock":
      return lockControls(place, place.is, word);
    default:
      return [];
  }
}

export type { Control, ControlKind, Doing, PlaceSaid, Value };
export { controlsOf, inkLow, levels, placeSaid };

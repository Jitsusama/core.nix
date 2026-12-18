// How the home page says figures, times and names in words, makes a
// record's words safe to put in markup, and writes a line to type that
// names one device and no other. Nothing here touches the page, so each is
// proven in node.

import { type House, heldBy, type Other } from "./model.ts";

/** What a device is named and found by: a place in the house or any other device. */
type Named = Pick<Other, "id" | "name" | "addresses">;

/** The minus sign, rather than a hyphen, before a figure below zero. */
const MINUS = "\u2212";
const SIXTY = 60;
const HOURS_A_DAY = 24;
/** Under two days, hours say it; from two on, days do. */
const HOURS_SAID = 48;
/** Under two minutes, a moment says it. */
const A_MOMENT_S = 120;
/** The start of the id net gives a device by its hardware address. */
const MAC = "mac:";
/**
 * The widest name a line names a device by, in characters, as net's own
 * lines are held to (modules/net's src/views/finding.rs, `NAMED_UP_TO`).
 */
const NAMED_UP_TO = 32;
/** What a shell takes as it is, unquoted, as terminal-kit's `shell_word` says. */
const PLAIN = /^[A-Za-z0-9_@%+=:,./-]+$/u;
/**
 * A name drawn as written: words of no blank, nothing unseen and no mark of no width (a
 * combining accent or a selector), one space between, as net holds its names.
 */
const DRAWN = /^[^\p{C}\p{Z}\p{Mn}\p{Me}\s]+(?: [^\p{C}\p{Z}\p{Mn}\p{Me}\s]+)*$/u;
const CAPITAL = /[A-Z]/gu;
const MARKS = /\p{M}/gu;
const UNLETTERED = /[^\p{L}\p{N}]+/gu;
const DASH_ENDS = /^-|-$/gu;
const ASKED = /^#device=(?<named>.+)$/u;
/** What a quote and a backslash become inside single quotes, as `shell_word` writes them. */
const QUOTED: ReadonlyMap<string, string> = new Map([
  ["'", "'\\''"],
  ["\\", "'\\\\'"],
]);

/** `words` made safe to put in markup, in an element or an attribute. */
function escaped(words: string): string {
  return words
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

/**
 * A temperature in degrees Celsius, to the half degree a set point moves by
 * and the tenth a thermostat reads to, as the launcher says it: `21.9 °C`.
 */
function degrees(c: number): string {
  const fixed = Math.abs(c).toFixed(1);
  return `${c < 0 && Number(fixed) !== 0 ? MINUS : ""}${fixed}\u00a0\u00b0C`;
}

/** A set point as a line to type gives it: `21.5`, `22`. */
function typedDegrees(c: number): string {
  return String(Number(c.toFixed(1)));
}

/** How long `s` seconds is, in the largest unit that says it, a moment under two minutes. */
function lasted(s: number): string {
  const minutes = Math.floor(s / SIXTY);
  const hours = Math.floor(minutes / SIXTY);
  if (hours >= HOURS_SAID) {
    return `${Math.floor(hours / HOURS_A_DAY)} days`;
  }
  if (hours >= 2) {
    return `${hours} hours`;
  }
  return s >= A_MOMENT_S ? `${minutes} minutes` : "a moment";
}

/**
 * How an age is said: how long ago; as `aged`, how long ago only once that is past a moment,
 * since a live page is fresh unless it says otherwise.
 */
type Form = "ago" | "aged";

/** What an age told from `at` says at `now`, as `form` says it. */
function ageSaid(at: number, now: number, form: Form): string {
  const gap = Math.max(0, now - at);
  if (gap < A_MOMENT_S) {
    return form === "aged" ? "" : "a moment ago";
  }
  return `${lasted(gap)} ago`;
}

/**
 * How an age is said, by `dataset`, its element's marks: `aged` as `age` marked it, and as the
 * page reads it back each minute, so the two can't tell it apart.
 */
function formOf(dataset: { readonly aged?: string | undefined }): Form {
  return dataset.aged === undefined ? "ago" : "aged";
}

/**
 * An age as markup that holds the moment it is told from, so the page tells it again each
 * minute in place, drawing nothing else. Its words are the page's own, so nothing in them
 * needs making safe.
 */
function age(at: number, now: number, form: Form = "ago"): string {
  const how = form === "aged" ? " data-aged" : "";
  return `<span class="age" data-at="${at}"${how}>${ageSaid(at, now, form)}</span>`;
}

/** An age in a drawing: its element, the moment it holds, how it is said, what it says. */
const AGES = /(?<held><span class="age") data-at="(?<at>[^"]*)"(?<how>(?: data-aged)?>)[^<]*/gu;

/** `drawing` with each age's moment and words taken out, so a minute passing writes nothing. */
function ageless(drawing: string): string {
  return drawing.replaceAll(AGES, "$<held>$<how>");
}

/** The moment each age in `drawing` is told from, in the order they stand. */
function momentsOf(drawing: string): readonly string[] {
  return [...drawing.matchAll(AGES)].map((each) => each.groups?.["at"] ?? "");
}

/**
 * `word` as a shell takes it whole and runs nothing else, as terminal-kit's
 * `shell_word` quotes it, so a line copied here reads as net's own do.
 */
function shellWord(word: string): string {
  if (word !== "" && !word.startsWith("=") && !word.startsWith("%") && PLAIN.test(word)) {
    return word;
  }
  const inside = [...word].map((each) => QUOTED.get(each) ?? each).join("");
  return `'${inside}'`;
}

/** Whether `words` draw as written: nothing unseen, no blank but one space between words. */
function drawn(words: string): boolean {
  return DRAWN.test(words);
}

/** `words` with only its ASCII capitals lowered, as Rust's `eq_ignore_ascii_case` compares. */
function folded(words: string): string {
  return words.replaceAll(CAPITAL, (capital) => capital.toLowerCase());
}

/** `word` without the `mac:` its id may open with, in any case, as net's finders take it. */
function hardwareOf(word: string): string {
  return folded(word.slice(0, MAC.length)) === MAC ? word.slice(MAC.length) : word;
}

/**
 * The lock net's lock finder takes `word` for, as home/locks.rs's `named` does: the first whose
 * name, id or Bluetooth address is the word in any case, or none. Net looks among the locks
 * before any device, so a word it takes for a lock never reaches a device.
 */
function lockFound(devices: readonly Other[], word: string): Other | undefined {
  const address = folded(hardwareOf(word));
  return devices.find(
    (device) =>
      device.lock === true &&
      (folded(device.name) === folded(word) ||
        folded(device.id) === folded(word) ||
        (device.id.length > MAC.length && folded(device.id.slice(MAC.length)) === address)),
  );
}

/** The device net's finder takes `word` for, as `find_at` does, or none; never a lock. */
function found(everything: readonly Other[], word: string): Other | undefined {
  const devices = everything.filter((device) => device.lock !== true);
  const hardware = hardwareOf(word);
  const at = (device: Other) =>
    device.addresses.includes(word) || device.macs.some((mac) => folded(mac) === folded(hardware));
  const byId = devices.find((device) => device.id === word) ?? devices.find(at);
  if (byId !== undefined) {
    return byId;
  }
  // A name is settled among the devices on the network first, then among the consoles away.
  for (const away of [false, true]) {
    const sharing = devices.filter(
      (device) => (device.away === true) === away && folded(device.name) === folded(word),
    );
    if (sharing.length > 0) {
      return sharing.length === 1 ? sharing[0] : undefined;
    }
  }
  return undefined;
}

/**
 * The word a line names a device by, as net's own lines do (`views::naming`): its name, where
 * net takes that name back to this very device, it draws as written, it's short enough to sit
 * on one row, and it doesn't read as an option; otherwise its id, which net's finder takes
 * first and which never moves, as a leased address can. Net looks among the locks first, so a
 * lock's name must find that lock there, and a device's must find no lock at all. Quoted for a
 * shell.
 */
function naming(house: House, device: Named): string {
  const { name } = device;
  const quoted = shellWord(name);
  const fits = [...quoted].length <= NAMED_UP_TO;
  const lock = lockFound(house.devices, name);
  const finds = house.devices.some((each) => each.id === device.id && each.lock === true)
    ? lock?.id === device.id
    : lock === undefined && found(house.devices, name)?.id === device.id;
  if (finds && DRAWN.test(name) && fits && !name.startsWith("-")) {
    return quoted;
  }
  return shellWord(device.id);
}

/** A name as an address's fragment: plain letters and digits, dashed, as the network page's. */
function slug(name: string): string {
  return name
    .normalize("NFKD")
    .replace(MARKS, "")
    .toLowerCase()
    .replace(UNLETTERED, "-")
    .replace(DASH_ENDS, "");
}

/**
 * What an address names `device` by, on this page and on the network page alike (its
 * where.ts): its name as a slug where no other device's slugs the same, else its id, so a
 * link from one page lands on the same device on the other. The network page counts only the
 * devices on the network, so a device on it counts only those; a console away or a lock, which
 * that page gives no such address, takes its slug only where no device at all shares it.
 */
function fragmentOf(house: House, device: Named): string {
  const name = slug(device.name);
  const listed = house.devices.find((each) => each.id === device.id);
  const off = listed?.away === true || listed?.lock === true;
  const sharing = house.devices.filter(
    (each) => (off || (each.away !== true && each.lock !== true)) && slug(each.name) === name,
  );
  return name !== "" && sharing.length === 1 ? name : device.id;
}

/**
 * The device an address's fragment names: as `fragmentOf` writes it now, first, since that is
 * what the page wrote; else by its id, as the network page's where.ts takes one, since a
 * device's address turns from its id to its slug as a namesake goes; else, for a console docked
 * since, by the device holding the hardware address the id names, which net adds to a docked
 * console's own; or none. Net gives some ids no colon (the modem's `modem`, a switch read
 * without its address `switch`), so an id may be another device's slug, which the order lets
 * stand. A slug written while a device stood alone lands on neither once a namesake shares it.
 */
function namedBy(house: House, hash: string): Other | undefined {
  const asked = ASKED.exec(decoded(hash))?.groups?.["named"];
  return asked === undefined
    ? undefined
    : (house.devices.find((each) => fragmentOf(house, each) === asked) ??
        house.devices.find((each) => each.id === asked) ??
        house.devices.find((each) => heldBy(each, asked)));
}

/** A fragment decoded, or nothing where it doesn't decode, typed or cut short. */
function decoded(hash: string): string {
  try {
    return decodeURIComponent(hash);
  } catch {
    return "";
  }
}

export {
  age,
  ageless,
  ageSaid,
  degrees,
  drawn,
  escaped,
  formOf,
  found,
  fragmentOf,
  lockFound,
  momentsOf,
  namedBy,
  naming,
  shellWord,
  typedDegrees,
};

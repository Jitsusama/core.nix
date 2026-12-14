// The realm's balance drawn as a small figure, taken in at a glance: a line
// a machine, its load a thin bar against its room on a scale every line
// shares, its figures in columns, and the machine that is over marked by
// its bar's ink and one word. What the balance holds wrong of a machine is
// a quiet sentence under its line, one a line, and what it holds of the
// realm a sentence under them all; the machines not drawn and when it was
// read are the row's line of facts, once, at the figure's foot. Closed, the
// balance is one short sentence: even, or what is uneven in the fewest
// words. A machine over while fifty have room is one flag for each of
// them, so each machine over is said once, and those with room counted.
// Decided from the reading alone (`loadsOf`), apart from the markup that
// draws it (`loadsDrawn`); a machine's name and a flag's word are a
// stranger's, so each is set as text through `safe`.

import { type Flag, heldFlags, type Share } from "./health.ts";
import type { Now } from "./model.ts";
import { clock } from "./when.ts";
import { plural } from "./words.ts";

/** How many machines the figure draws a line for; more only where more are marked. */
const LISTED = 12;
const PERCENT = 100;

/** One machine's line of the figure. */
interface Load {
  readonly name: string;
  /** Its load against its room as a whole percent, or none where the reading says none. */
  readonly percent: number | null;
  readonly busy: number;
  readonly idle: number;
  /** Whether it is over its limits: the one thing the figure marks as wrong. */
  readonly over: boolean;
  /** What the balance holds of it, a sentence each. */
  readonly held: readonly string[];
}

/** The balance as the figure draws it. */
interface Figure {
  /** Its one short sentence: even, or what is uneven in the fewest words. */
  readonly says: string;
  readonly uneven: boolean;
  readonly loads: readonly Load[];
  /** What it holds of the realm, or of a machine with no line, a sentence each. */
  readonly notes: readonly string[];
  /** The machines it draws no line for, counted, and last when it was read. */
  readonly facts: readonly string[];
}

/** A held flag as the figure says it: of the machine it stands under, or of the realm. */
interface Said {
  readonly of: string | null;
  readonly words: string;
  /** Its kind in a word or two, which the closed row counts a machine's by. */
  readonly kind: string;
}

/** What a flag of one machine says under that machine's line, by the flag and what is spent. */
const OF_ONE: ReadonlyMap<string, string> = new Map([
  ["stranded memory", "its memory is nearly all used while its processors idle"],
  ["stranded", "its processors are spent while half its memory or more is free"],
  ["stale", "its facts are too old to place by"],
]);

/** What the realm's loads spread too far apart says under the lines, and in the closed row. */
const UNEVEN = "the machines' loads are uneven, so new work leans to the least loaded";
const UNEVEN_KIND = "loads uneven";

/** Each held flag as the figure says it, a machine over said once however many have room. */
function saidOf(flags: readonly Flag[]): Said[] {
  const cools = new Map<string, string[]>();
  const said: Said[] = [];
  for (const { flag, hot, cool, machine, spent } of flags) {
    const kind = flag.replaceAll("_", " ");
    if (flag === "hot_while_cool" && hot) {
      cools.set(hot, [...(cools.get(hot) ?? []), cool || "another"]);
    } else if (flag === "imbalanced") {
      said.push({ of: null, words: UNEVEN, kind: UNEVEN_KIND });
    } else {
      const words = OF_ONE.get(`${flag} ${spent}`) ?? OF_ONE.get(flag) ?? kind;
      said.push({ of: machine ?? null, words, kind });
    }
  }
  const over = [...cools].map(([name, [first, ...more]]) => {
    const beside = more.length > 0 ? `${plural(more.length + 1, "machine")} have` : `${first} has`;
    return { of: name, words: `over while ${beside} room`, kind: "over" };
  });
  return [...over, ...said];
}

/**
 * What is uneven in the fewest words: the machines of each kind counted, the
 * first count with its noun, then what is held of the realm, each kind once.
 */
function unevenOf(said: readonly Said[]): string {
  const machines = new Map<string, number>();
  const realm = new Set<string>();
  for (const { of, kind } of said) {
    if (of === null) {
      realm.add(kind);
    } else {
      machines.set(kind, (machines.get(kind) ?? 0) + 1);
    }
  }
  const counted = [...machines].map(([kind, count], at) => {
    const what = kind === "over" ? `over ${count === 1 ? "its" : "their"} share` : kind;
    return at === 0 ? `${plural(count, "machine")} ${what}` : `${count} ${what}`;
  });
  return [...counted, ...realm].join(", ");
}

/** A machine's share of the realm's work, where the balance reads one. */
function shareOf(machine: Now["machines"][number]): Share | null {
  const { share } = machine as { readonly share?: unknown };
  return typeof share === "object" && share !== null ? share : null;
}

/**
 * A count of cells as a reading gives it, or none where it gives no number: a reading is
 * a stranger's, and what it sends in a count's place is drawn as markup if let through.
 */
function cellsOf(count: unknown): number {
  return typeof count === "number" && Number.isFinite(count) ? count : 0;
}

/** A machine's line: its load as a whole percent, its cells, and what is held of it. */
function loadOf(name: string, share: Share, held: readonly string[]): Load {
  return {
    name,
    percent: typeof share.load === "number" ? Math.round(share.load * PERCENT) : null,
    busy: cellsOf(share.busy),
    idle: cellsOf(share.idle),
    over: share.over === true,
    held,
  };
}

/**
 * The balance of `now` as the figure draws it, or none where the balance
 * service reads none. A machine that takes work has a line: those marked
 * first, over before held, then the most loaded, twelve in all unless more
 * are marked; the rest are counted with the most any of them is loaded,
 * and those that take no work are counted apart.
 */
function loadsOf(now: Now): Figure | null {
  if (now.balance === null) {
    return null;
  }
  const said = saidOf(heldFlags(now.balance));
  const heldOf = (name: string): string[] =>
    said.filter((each) => each.of === name).map((each) => each.words);
  const machines = now.machines.flatMap((machine) => {
    const [name, share] = [machine["name"], shareOf(machine)];
    return share === null || typeof name !== "string" ? [] : [{ name, share }];
  });
  const taking = machines
    .filter(({ share }) => share.ready !== false)
    .map(({ name, share }) => loadOf(name, share, heldOf(name)))
    .sort(
      (one, other) =>
        Number(other.over) - Number(one.over) ||
        Math.sign(other.held.length) - Math.sign(one.held.length) ||
        (other.percent ?? -1) - (one.percent ?? -1) ||
        (one.name < other.name ? -1 : 1),
    );
  const marked = taking.filter((each) => each.over || each.held.length > 0).length;
  const loads = taking.slice(0, Math.max(LISTED, marked));
  const rest = taking.slice(loads.length);
  const most = Math.max(...rest.map((each) => each.percent ?? 0));
  const idle = machines.length - taking.length;
  const lined = new Set(loads.map((each) => each.name));
  return {
    says: said.length > 0 ? unevenOf(said) : "even",
    uneven: said.length > 0,
    loads,
    notes: said
      .filter(({ of }) => of === null || !lined.has(of))
      .map(({ of, words }) => (of === null ? words : `${of}: ${words}`)),
    facts: [
      rest.length > 0 ? `${plural(rest.length, "more machine")}, none past ${most}%` : "",
      idle > 0 ? `${plural(idle, "machine")} ${idle === 1 ? "takes" : "take"} no work` : "",
      `read at ${clock(now.balance.at, false)}`,
    ].filter(Boolean),
  };
}

/** A load against its room: a hairline its whole room long, and on it a heavier one its load. */
function bar(percent: number): string {
  const held = Math.min(Math.max(percent, 0), PERCENT);
  return (
    '<svg class="bar" viewBox="0 0 100 4" preserveAspectRatio="none">' +
    `<path d="M0 2h100"/><path class="held" d="M0 2h${held}"/></svg>`
  );
}

/**
 * The figure as markup, every stranger's word through `safe`. A machine's
 * line is drawn for the eye, and said in words for a screen reader, which
 * hears its name, its load of a hundred, whether it is over, and its cells.
 */
function loadsDrawn({ loads, notes }: Figure, safe: (words: string) => string): string {
  const lines = loads.map(({ name, percent, busy, idle, over, held }) => {
    const share = percent === null ? "its load not said" : `${percent} of 100`;
    const cells = `${plural(busy, "cell")} busy and ${idle} idle`;
    const heard = `${name}, ${share}${over ? ", over its share" : ""}, ${cells}`;
    const seen =
      `<span class="name code" translate="no">${safe(name)}</span>${bar(percent ?? 0)}` +
      `<span class="n">${percent === null ? "" : `${percent}%`}</span>` +
      `<span class="n">${busy} <i>busy</i></span><span class="n">${idle} <i>idle</i></span>` +
      `<span class="word">${over ? "over" : ""}</span>`;
    const why = held.map((words) => `<span class="why">${safe(words)}</span>`).join("");
    return (
      `<li class="load${over ? " over" : ""}"><span class="sr">${safe(heard)}</span>` +
      `<span class="seen" aria-hidden="true">${seen}</span>${why}</li>`
    );
  });
  const under = notes.map((words) => `<li class="note">${safe(words)}</li>`);
  return `<ul class="loads">${lines.join("")}${under.join("")}</ul>`;
}

export type { Figure, Load };
export { loadsDrawn, loadsOf };

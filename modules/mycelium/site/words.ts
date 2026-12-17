// What the page reads of a cell, a machine and a builder, and the counts and
// sums its words are made of: a count with its noun, dollars, what a cell
// spent today and in how many turns, and how a builder stands. Decided from
// the reading alone, apart from the drawing, so each can be tried alone.

import type { NamedFrom } from "./names.ts";

/**
 * How a cell stands, worst first: the order the page lists and counts them
 * in. One out of reach is on a machine that no longer answers, so nothing
 * is known of it until that machine does: it is no cell at rest, and none
 * that anyone parked.
 */
export const STANDINGS = ["asks", "stuck", "unreached", "moving", "quiet", "dormant"] as const;

/** How a cell stands. */
export type Standing = (typeof STANDINGS)[number];

/** Each standing as the page says it. */
export const STANDING_WORD: Readonly<Record<Standing, string>> = {
  asks: "needs you",
  stuck: "stuck",
  unreached: "out of reach",
  moving: "at work",
  quiet: "waiting",
  dormant: "parked",
};

/** What a cell's session says it has used: today's turns and spend, and its context. */
export interface Usage {
  readonly cost_today?: number | null | undefined;
  readonly turns_today?: number | null | undefined;
  /** When its last turn ended. */
  readonly last_turn?: string | null | undefined;
  /** How many tokens its context holds, of how many it can. */
  readonly context?:
    | { readonly used: number; readonly limit?: number | null | undefined }
    | null
    | undefined;
}

/** A cell as the page holds it, read off its record once (cells.ts). */
export interface Cell {
  /** Its address on the mesh, which every link names it by and no line shows. */
  readonly address: string;
  /** What it is called, and which of its words that was read from (names.ts). */
  readonly short: string;
  readonly named: NamedFrom;
  /** Whether it is a receptor, which hears the outside and is never talked to. */
  readonly receptor: boolean;
  readonly standing: Standing;
  /** What it needs of the person, when it asks. */
  readonly wants: string | null;
  /** What its turn is doing, when it is at work. */
  readonly doing: string | null;
  /** The machine it runs on, as a basin's stand where it is one of a basin's. */
  readonly machine: string | null;
  /** The machine itself, which a link to it names. */
  readonly host: string | null;
  /** When it began. */
  readonly since: string | null;
  /** Its repository, whole where a tree it holds says it whole, and that tree's branch. */
  readonly repository: string | null;
  readonly branch: string | null;
  /** The folder it works in. */
  readonly cwd: string | null;
  readonly usage: Usage | null;
  /**
   * Of a cell out of reach alone: since when its machine has been, where
   * its record says, and whether it had parked before that.
   */
  readonly out?: { readonly since: string | null; readonly parked: boolean };
  /** Of a cell its person, or a cell for them, paused, however it stands. */
  readonly paused?: true;
  /** Of a cell that asks what he can answer from away from its window: by what. */
  readonly answers?: Answers;
}

/**
 * What a cell that asks is answered by, as the node's record of it says:
 * the want, by the id its session knows it by; which raising of it the ask
 * is, or null where its session counts none; the choices it offers, the
 * one it recommends first; and whether its question says more than the
 * one line the map shows.
 */
export interface Answers {
  readonly want: string;
  readonly raised: number | null;
  readonly choices: readonly { readonly value: string; readonly label: string }[];
  readonly more: boolean;
}

/** A machine, or a basin standing for the machines in it. */
export interface Machine {
  readonly name: string;
  readonly state?: string | null | undefined;
  readonly members?: readonly Machine[] | null | undefined;
}

/**
 * A builder the machine sends Nix builds to. It is no machine of the realm:
 * nothing runs on it but builds, and no node of its own says how it stands,
 * so the node says it from what reaching it, or its lender, told.
 */
export interface Builder {
  readonly name: string;
  /**
   * How it stood when last heard: `answering` or `not answering` where it
   * was reached, `running` or `not running` where its lender said, and
   * `unknown` where nothing could be heard.
   */
  readonly state: string;
  /** The systems it builds for, such as x86_64-linux. */
  readonly systems: readonly string[];
  /** How many builds it takes at once. */
  readonly jobs: number;
  /** Whether it is lent: made for a while by a lender, and paid for while it runs. */
  readonly lent: boolean;
  /** Why it stands as it does, or its lender's word, where either says. */
  readonly said: string | null;
}

/**
 * One formatter for every count, made once: toLocaleString makes a new one
 * on every call, which at 10k cells was most of what a row cost.
 */
export const NUMBER = new Intl.NumberFormat("en-CA");
// Dollars to the cent below a hundred, where cents still tell cells
// apart, and whole above it, where they are noise.
const WHOLE_FROM = 100;
const WHOLE = new Intl.NumberFormat("en-CA", { maximumFractionDigits: 0 });
const CENTS = new Intl.NumberFormat("en-CA", {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

/** `n` of a thing, as "1 cell" or "3 cells", or as `many` says more than one. */
export const plural = (n: number, one: string, many = `${one}s`): string =>
  `${NUMBER.format(n)} ${n === 1 ? one : many}`;

/** How many cells listen to a receptor, and how many it fed in the last ten minutes. */
export interface Audience {
  readonly listens: number;
  readonly fed: number;
}

/**
 * Who a mark is tied to, in the fewest words that are true of it. A cell
 * talks with the `degree` cells it has a tie to. A receptor talks with no
 * one: cells listen to it, which is said first, and those it fed are said
 * as talk is, a feeding being all it says to a cell; where it has neither,
 * no cell listens.
 */
export const tiesOf = (mark: {
  readonly degree: number;
  readonly audience?: Audience;
}): string[] => {
  const talks = (count: number): string => `talks with ${plural(count, "cell")}`;
  if (mark.audience === undefined) {
    return [talks(mark.degree)];
  }
  const { listens, fed } = mark.audience;
  const listen =
    listens === 0
      ? "no cell listens"
      : `${plural(listens, "cell")} listen${listens === 1 ? "s" : ""}`;
  return [listens > 0 || fed === 0 ? listen : "", fed > 0 ? talks(fed) : ""].filter(Boolean);
};

/** How many cells a cell owes an answer, and how many it waits on for one (waits.ts). */
export interface Owing {
  readonly owes: number;
  readonly awaits: number;
}

/**
 * What `owing` comes to in words, beside who a mark talks with: how many
 * cells it owes an answer, then how many it waits on for one; nothing
 * where no question waits on it or was asked by it.
 */
export const owingWords = (owing: Owing | undefined): string[] => {
  if (owing === undefined) {
    return [];
  }
  const owes = owing.owes > 0 ? `owes ${plural(owing.owes, "cell")} an answer` : "";
  const awaits = owing.awaits > 0 ? `waits on ${plural(owing.awaits, "cell")} for one` : "";
  return [owes, awaits].filter(Boolean);
};

/** The work a cell landed today: how many changes, and when the last landed (landed.ts). */
export interface Landed {
  readonly count: number;
  readonly last: string;
}

/** What `landed` comes to in words: how many changes a cell landed today; nothing where none. */
export const landedWords = (landed: Landed | undefined): string[] =>
  landed === undefined ? [] : [`landed ${plural(landed.count, "change")} today`];

/** What an overloaded cell was put in the last hour: how many messages, by how many cells. */
export interface Strain {
  readonly heard: number;
  readonly by: number;
}

/** What `strain` comes to in words: what the cell was put this hour; nothing where none. */
export const strainWords = (strain: Strain | undefined): string[] =>
  strain === undefined
    ? []
    : [`overloaded by ${plural(strain.heard, "message")} from ${strain.by} cells this hour`];

/** What a mark is, in words a screen reader says as the keys land on it. */
export const described = (mark: {
  readonly cell: Cell | null;
  readonly degree: number;
  readonly audience?: Audience;
  readonly owing?: Owing;
  readonly landed?: Landed;
  readonly budded?: true;
  readonly strained?: Strain;
}): string => {
  const { cell } = mark;
  if (cell === null) {
    return "A cell that has ended";
  }
  const alone = mark.degree === 0 && mark.audience === undefined;
  const talks = alone ? ["talks with no one"] : tiesOf(mark);
  const stands = cell.receptor ? "a receptor" : STANDING_WORD[cell.standing];
  const made = mark.budded === true ? ["just made"] : [];
  const strained = strainWords(mark.strained);
  const said = [...made, ...strained, ...owingWords(mark.owing), ...landedWords(mark.landed)];
  return [cell.short, stands, ...talks, ...said].join(", ");
};

/** How many parts the line under a name on the map holds at the most. */
const UNDER_PARTS = 2;

/**
 * The line under a name on the map: who its mark is tied to (`tiesOf`),
 * then what it `says`, the page's dot between them, two parts at the most,
 * so a receptor that has both listeners and feedings says those and no more.
 */
export const underOf = (mark: Parameters<typeof tiesOf>[0], says: string): string =>
  [...tiesOf(mark), says].slice(0, UNDER_PARTS).join(" · ");

/** Dollars, or nothing where there is no sum. */
export const money = (usd: number | null | undefined): string =>
  usd === null || usd === undefined ? "" : `$${(usd >= WHOLE_FROM ? WHOLE : CENTS).format(usd)}`;

/**
 * What a cell spent today: its session's own sum, since local midnight, of
 * the list price pi puts on every call it makes. The bill is spend-watch's
 * to say; this is what the sessions say of themselves.
 */
export const spentBy = (s: Cell): number => s.usage?.cost_today || 0;

/**
 * What follows a sum of what cells spent wherever one is said in a line
 * of words: it is the sessions' own count, which can run well over the
 * bill, so no line says a figure a reader would take for the bill.
 */
export const AT_LIST = "at list prices";

/** Whether any of the cells says what it spent. */
export const spends = (cells: readonly Cell[]): boolean =>
  cells.some((s) => (s.usage?.cost_today ?? null) !== null);

// The sum is kept per list, and each reading brings new lists.
const SPENT = new WeakMap<readonly Cell[], number>();

/** What the cells spent today, together. */
export const spentOf = (cells: readonly Cell[]): number => {
  let sum = SPENT.get(cells);
  if (sum === undefined) {
    sum = cells.reduce((t, s) => t + spentBy(s), 0);
    SPENT.set(cells, sum);
  }
  return sum;
};

/**
 * A cell's turns today and what they cost, as its own line says them, or
 * nothing where it says neither; a cost of nothing is left out.
 */
export const turnedWords = (u: Usage | null | undefined): string => {
  const turns = u?.turns_today;
  const said = [
    turns === null || turns === undefined ? "" : plural(turns, "turn"),
    u?.cost_today ? money(u.cost_today) : "",
  ].filter(Boolean);
  return said.length ? `${said.join(" and ")} today${u?.cost_today ? ` ${AT_LIST}` : ""}` : "";
};

/** How a builder stands, as the page says it: each as the node says, but one heard by nobody. */
const BUILDER_STATE_WORD: Readonly<Record<string, string>> = { unknown: "unheard" };

/**
 * Whether a builder is in trouble: it didn't answer when last reached. One
 * that takes builds, one its lender rests, which is how a lent builder waits
 * for work, and one nobody has heard of are none of them trouble.
 */
export const builderFails = (b: Builder): boolean => b.state === "not answering";

/** What a builder's row says beside its name: lent or not, how it stands, how much at once. */
export const builderWords = (b: Builder): string =>
  [
    b.lent ? "lent" : "",
    BUILDER_STATE_WORD[b.state] ?? b.state,
    b.jobs > 0 ? `${plural(b.jobs, "build")} at once` : "",
  ]
    .filter(Boolean)
    .join(", ");

/**
 * How a builder stands, in a sentence: who said so, and why where the node
 * gave a reason, since a builder nobody could hear is told apart from one
 * that didn't answer.
 */
export const builderSays = (b: Builder): string => {
  const why = b.said ? `: ${b.said}` : "";
  switch (b.state) {
    case "answering":
      return "It answered when last reached, so it takes builds.";
    case "running":
      return b.said
        ? `Its lender runs it, so it takes builds; the lender's word for it is ${b.said}.`
        : "Its lender runs it, so it takes builds.";
    case "not answering":
      return `It didn't answer when last reached${why}.`;
    case "not running":
      return `Its lender doesn't run it now${why}.`;
    case "unknown":
      return `Nobody has heard how it stands${why}.`;
    default:
      return `The node says it is ${b.state}${why}.`;
  }
};

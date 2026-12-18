// The same cells as one outline, for the keys, a screen reader and a phone:
// a row for each cell that needs him or is stuck; a row for each machine or
// builder in trouble, or that another page's link names, saying only what
// is wrong, its figures kept for when it is open; the rest folded by
// how they stand, each fold opening to rows at the same level, the busiest
// first, twelve and then one more fold for the rest; and, last, two closed
// rows the map itself never draws: the realm's balance and what the cells
// spent today. While one network is held (network.ts) its cells lead each
// of those lists, and every other cell stands back. A row opens in place,
// a cell to what it opens to on the map (opened.ts). Of an earlier moment
// of the day (past.ts) it lists the cells that were there, folded as they
// stood then, and none of what the node keeps of now alone: who needs him,
// a machine in trouble, the balance and what was spent. Decided from the
// reading alone, apart from the drawing that writes it; where the reader is
// and what they have open is the kit's walk (outlining.ts).

import { troublesOf } from "./foot.ts";
import { type MachineFacts, machineFacts, machineHealth, machineTrouble } from "./health.ts";
import { type Figure, loadsOf } from "./loads.ts";
import type { Now } from "./model.ts";
import { saysOf } from "./opened.ts";
import { bySpend, cellSpendWords, restWords, shownAndRest } from "./spend.ts";
import type { Drawn, Mark, Web } from "./web.ts";
import { age } from "./when.ts";
import {
  AT_LIST,
  builderSays,
  builderWords,
  type Cell,
  described,
  money,
  plural,
  STANDINGS,
  type Standing,
  spends,
  spentOf,
} from "./words.ts";

/** How many rows a fold or a machine lists before the rest wait behind one more row. */
const LISTED = 12;

/** How many cells a find lists. */
const FOUND = 40;

/** What a row of the outline is. */
type Kind = "cell" | "fold" | "machine" | "builder" | "balance" | "spend";

/** A cell as its group's line draws it: one small mark, which names it and opens it. */
interface Dot {
  /** The cell it opens to, by its address. */
  readonly cell: string;
  readonly name: string;
  /** What a screen reader hears of it, as of its mark on the map. */
  readonly says: string;
  readonly drawn: Drawn;
  readonly tone: Line["tone"];
  /** Whether it stands back: a network is held, and its cell is none of that network's. */
  readonly back?: true;
}

/** One row of the outline, and what it holds once open. */
interface Line {
  readonly id: string;
  readonly kind: Kind;
  readonly name: string;
  /** Whether its name is an identifier, a machine's or a builder's, set in the mono face. */
  readonly code: boolean;
  readonly says: string;
  /** Whether what it says asks something of him, or tells of trouble. */
  readonly tone: "asks" | "alert" | "";
  /**
   * Whether what it says is heard and not drawn: of a cell that asks nothing, its mark and
   * the group it is listed in draw how it stands.
   */
  readonly quiet: boolean;
  /** The machine a cell's row says at its line's end, quiet and cut to its end; none said, "". */
  readonly machine: string;
  /** The cells a group stands for, each a mark on its line, in the order it lists them. */
  readonly marks: readonly Dot[];
  readonly when: string;
  /** How its mark is drawn, for a cell's row. */
  readonly drawn: Drawn | null;
  /** Whether it is open, or null where it holds nothing to open. */
  readonly open: boolean | null;
  /** Whether it is one of a fold's rows, drawn a size smaller. */
  readonly small: boolean;
  /** The cell it opens to, for a cell's row. */
  readonly cell: string | null;
  readonly kids: readonly Line[];
  readonly facts: readonly string[];
  /** What it holds once open that is drawn rather than said: the balance's figure. */
  readonly figure: Figure | null;
  /** Whether it stands back: a cell's row while a network is held that it is none of. */
  readonly back?: true;
}

/** What the reader has made of the outline. */
interface Shown {
  /** The rows opened in place, the outermost first. */
  readonly path: readonly string[];
  /** The folds opened. */
  readonly unfolded: ReadonlySet<string>;
  /** What the find holds, which narrows the outline to the cells named like it. */
  readonly query: string;
  /** The cell a mark on a group's line was pressed for, by its row's id: listed though folded. */
  readonly picked: string | null;
  /** The machine or builder another page's link names, by its row's id, drawn though it is well. */
  readonly named: string | null;
  /**
   * The cells of the one network held (network.ts), where one is: they lead each list of
   * cells, and every other cell stands back.
   */
  readonly own?: ReadonlySet<string> | null;
}

const collate = new Intl.Collator("en-CA").compare;

/** The id of the closed row that says the realm's balance, and of the one for what was spent. */
const BALANCE = "balance";
const SPEND = "spend";

/** A row with nothing said of it but what `more` says. */
function line(id: string, kind: Kind, name: string, more: Partial<Line> = {}): Line {
  return {
    id,
    kind,
    name,
    code: false,
    says: "",
    tone: "",
    quiet: false,
    machine: "",
    marks: [],
    when: "",
    drawn: null,
    open: null,
    small: false,
    cell: null,
    kids: [],
    facts: [],
    figure: null,
    ...more,
  };
}

/** A mark that is a cell's. */
type Held = Mark & { readonly cell: Cell };

/** The marks of `web` that are cells, husks left out. */
function cellMarks(web: Web): Held[] {
  return [...web.marks.values()].filter((mark): mark is Held => mark.cell !== null);
}

/** What a cell that stands back while a network is `shown` held says so by, on a row or a mark. */
function backOf(mark: Held, shown: Pick<Shown, "own">): { readonly back?: true } {
  const own = shown.own ?? null;
  return own === null || own.has(mark.cell.address) ? {} : { back: true };
}

/** `order` with the cells of the network `shown` holds first: they lead each list. */
function led(shown: Pick<Shown, "own">, order: (one: Held, other: Held) => number) {
  const behind = (mark: Held): number => Number(backOf(mark, shown).back ?? false);
  return (one: Held, other: Held): number => behind(one) - behind(other) || order(one, other);
}

/** Whether what `cell` says asks something of him, or tells of trouble. */
function toneOf(cell: Cell): Line["tone"] {
  if (cell.standing === "asks") {
    return "asks";
  }
  return cell.standing === "stuck" ? "alert" : "";
}

/**
 * A cell's row, under the row `holder` where it isn't at the top. One that
 * asks nothing says its machine and keeps what it says for a screen
 * reader; a machine's own cells say no machine again.
 */
function cellLine(mark: Held, at: string, shown: Shown, holder = ""): Line {
  const { cell } = mark;
  const id = `${holder}c:${cell.address}`;
  const tone = toneOf(cell);
  return line(id, "cell", cell.short, {
    says: saysOf(cell),
    tone,
    quiet: tone === "",
    machine: tone === "" && holder === "" ? (cell.machine ?? "") : "",
    when: age(cell.usage?.last_turn ?? cell.since, at),
    drawn: mark.drawn,
    open: shown.path.includes(id),
    cell: cell.address,
    ...backOf(mark, shown),
  });
}

/** A cell as the mark its group's line draws of it. */
function dotOf(mark: Held, shown: Pick<Shown, "own">): Dot {
  const { cell } = mark;
  return {
    cell: cell.address,
    name: cell.short,
    says: described(mark),
    drawn: mark.drawn,
    tone: toneOf(cell),
    ...backOf(mark, shown),
  };
}

/** Cells in the order a list gives them: the busiest first, then by name. */
function busiestFirst(one: Held, other: Held) {
  return other.degree - one.degree || collate(one.cell.short, other.cell.short);
}

/** Cells in the order a machine lists them: worst first, then the busiest. */
function worstFirst(one: Held, other: Held) {
  const by = STANDINGS.indexOf(one.cell.standing) - STANDINGS.indexOf(other.cell.standing);
  return by || busiestFirst(one, other);
}

/**
 * The rows of `marks` a list shows: the first twelve, then one more row
 * saying how many follow, a fold that stays where it is and opens to them
 * after it at the same level, as every outline's fold does.
 */
function listed(
  marks: readonly Held[],
  list: string,
  at: string,
  { shown, holder = "", small = false }: { shown: Shown; holder?: string; small?: boolean },
): Line[] {
  const rows = marks.map((mark) => ({ ...cellLine(mark, at, shown, holder), small }));
  if (rows.length <= LISTED) {
    return rows;
  }
  const more = `more:${list}`;
  const open = shown.unfolded.has(more);
  const rest = rows.length - LISTED;
  return [
    ...rows.slice(0, LISTED),
    line(more, "fold", `And ${plural(rest, "more cell")}`, { open, small }),
    ...(open ? rows.slice(LISTED) : []),
  ];
}

/** Each fold's name, by the standing it holds, and the receptors' own. */
const FOLDS: readonly (readonly [string, string, (cell: Cell) => boolean])[] = [
  ["f:unreached", "Out of reach", (cell) => !cell.receptor && cell.standing === "unreached"],
  ["f:moving", "At work", (cell) => !cell.receptor && cell.standing === "moving"],
  ["f:quiet", "Waiting", (cell) => !cell.receptor && cell.standing === "quiet"],
  ["f:dormant", "Parked", (cell) => !cell.receptor && cell.standing === "dormant"],
  ["f:receptor", "Receptors", (cell) => cell.receptor],
];

/**
 * The cells of `web` that the fold whose cells `holds` picks stands for, as it lists them:
 * the busiest first, those of the network `shown` holds before the rest.
 */
function heldBy(web: Web, holds: (cell: Cell) => boolean, shown: Pick<Shown, "own">): Held[] {
  return cellMarks(web)
    .filter((mark) => holds(mark.cell))
    .sort(led(shown, busiestFirst));
}

/**
 * The folds, each one row saying how many cells it stands for and drawing
 * a mark for each, and those rows once opened. Shut, a fold still lists
 * the one cell a press on its mark picked, alone under its line.
 */
function folds(web: Web, shown: Shown): Line[] {
  return FOLDS.flatMap(([id, name, holds]) => {
    const held = heldBy(web, holds, shown);
    if (held.length === 0) {
      return [];
    }
    const open = shown.unfolded.has(id);
    let lately = "";
    for (const mark of held) {
      const last = mark.cell.usage?.last_turn ?? "";
      if (last > lately) {
        lately = last;
      }
    }
    const fold = line(id, "fold", name, {
      says: plural(held.length, "cell"),
      marks: held.map((mark) => dotOf(mark, shown)),
      when: age(lately || null, web.at),
      open,
    });
    const picked = held.filter((mark) => `c:${mark.cell.address}` === shown.picked);
    const rows = open ? held : picked;
    return [fold, ...listed(rows, id, web.at, { shown, small: true })];
  });
}

/**
 * Where the cell at `address` is listed among the folds: the fold that
 * stands for it, and whether it is past the rows that fold lists before
 * it counts the rest, as it lists them with the network `own` held.
 * Nothing for a cell no fold stands for.
 */
function foldOf(
  web: Web,
  address: string,
  own: Shown["own"] = null,
): { fold: string; rest: boolean } | undefined {
  for (const [fold, , holds] of FOLDS) {
    const at = heldBy(web, holds, { own }).findIndex((mark) => mark.cell.address === address);
    if (at !== -1) {
      return { fold, rest: at >= LISTED };
    }
  }
  return undefined;
}

/** What a machine's row says where nothing of it wants tending. */
const WELL = "well";

/** The machines of `now` as the facts their health is judged by. */
function machinesOf(now: Now): MachineFacts[] {
  return now.machines.filter(
    (machine): machine is MachineFacts & Now["machines"][number] =>
      typeof machine["name"] === "string",
  );
}

/**
 * The rows of the machines and builders in trouble, and of the one another
 * page's link names: a machine opens to its cells, worst first, and a
 * builder to how it stands.
 */
function machineLines(now: Now, web: Web, shown: Shown): Line[] {
  const trouble = new Set(troublesOf(now).map((each) => each.key));
  const drawn = (key: string): boolean => trouble.has(key) || shown.named === key;
  const machines = machinesOf(now)
    .filter((machine) => drawn(`m:${machine.name}`))
    .map((machine) => {
      const id = `m:${machine.name}`;
      const open = shown.path.includes(id);
      const cells = cellMarks(web)
        .filter((mark) => mark.cell.machine === machine.name)
        .sort(worstFirst);
      // Its row says how many cells it holds and why it wants tending, in the foot's own
      // words, and no more: the sentence of figures its health is waits for the row to open.
      const why = machineTrouble(machine);
      return line(id, "machine", machine.name, {
        code: true,
        says: `${plural(cells.length, "cell")}; ${why.length > 0 ? why.join("; ") : WELL}`,
        tone: machineHealth(machine, now.at).v === 2 ? "alert" : "",
        open,
        kids: open ? listed(cells, id, now.at, { shown, holder: `${id}/` }) : [],
        facts: machineFacts(machine, now.at),
      });
    });
  const builders = now.builders
    .filter((builder) => drawn(`b:${builder.name}`))
    .map((builder) => {
      const id = `b:${builder.name}`;
      return line(id, "builder", builder.name, {
        code: true,
        says: `a builder, ${builderWords(builder)}`,
        tone: trouble.has(id) ? "alert" : "",
        open: shown.path.includes(id),
        facts: [builderSays(builder)],
      });
    });
  return [...machines, ...builders];
}

/**
 * The realm's balance, one closed row saying one short sentence: even, or
 * what is uneven in the fewest words; opened, a figure of each machine's
 * load against its room (loads.ts). A realm the balance service doesn't
 * read says so.
 */
function balanceLine(now: Now, shown: Shown): Line {
  const open = shown.path.includes(BALANCE);
  const figure = loadsOf(now);
  if (figure === null) {
    return line(BALANCE, "balance", "Balance", {
      says: "not read",
      open,
      facts: ["The balance service has given no reading in the last three minutes."],
    });
  }
  return line(BALANCE, "balance", "Balance", {
    says: figure.says,
    tone: figure.uneven ? "alert" : "",
    open,
    figure: open ? figure : null,
    facts: figure.facts,
  });
}

/**
 * What the cells spent today, one closed row saying the sum; opened, the
 * ten that spent most, each opening as any cell does, and what the rest
 * spent between them.
 */
function spendLine(web: Web, shown: Shown): Line {
  const marks = cellMarks(web);
  const cells = marks.map((mark) => mark.cell);
  const open = shown.path.includes(SPEND);
  const by = new Map(marks.map((mark) => [mark.cell, mark]));
  const [top, rest] = shownAndRest(bySpend(cells));
  const kids = top.flatMap((cell) => {
    const mark = by.get(cell);
    return mark === undefined
      ? []
      : [
          {
            ...cellLine(mark, web.at, shown, `${SPEND}/`),
            says: cellSpendWords(cell),
            tone: "" as const,
            quiet: false,
            when: "",
          },
        ];
  });
  return line(SPEND, "spend", "Spent today", {
    says: spends(cells) ? `${money(spentOf(cells))} ${AT_LIST}` : "not said",
    open,
    kids: open ? kids : [],
    facts: [
      restWords(rest),
      "Since midnight, at the list price of each call, as the sessions count it; the bill may differ.",
    ].filter(Boolean),
  });
}

/** Whether `cell` is named like `query`: by its name, or by its address whole. */
function found(cell: Cell, query: string): boolean {
  const asked = query.trim().toLowerCase();
  return cell.short.toLowerCase().includes(asked) || cell.address.toLowerCase() === asked;
}

/** How a standing ranks among those that ask something of him. */
function asking(standing: Standing): boolean {
  return standing === "asks" || standing === "stuck";
}

/**
 * The outline of `now` as `shown`: every row at the top, each holding its own once open.
 * A reading of an earlier moment says how no machine stood then, nor the balance, nor
 * what was spent by then, so its outline is its cells alone.
 */
function outlineOf(now: Now, web: Web, shown: Shown): Line[] {
  const marks = cellMarks(web);
  if (shown.query.trim() !== "") {
    const named = marks.filter((mark) => found(mark.cell, shown.query)).sort(worstFirst);
    const rows = named.slice(0, FOUND).map((mark) => cellLine(mark, web.at, shown));
    const more = named.length - rows.length;
    return more > 0
      ? [...rows, line("more:found", "fold", `And ${plural(more, "more cell")} named like it`)]
      : rows;
  }
  const needing = marks
    .filter((mark) => !mark.cell.receptor && asking(mark.cell.standing))
    .sort(led(shown, worstFirst))
    .map((mark) => cellLine(mark, web.at, shown));
  if (web.past === true) {
    return [...needing, ...folds(web, shown)];
  }
  return [
    ...needing,
    ...machineLines(now, web, shown),
    ...folds(web, shown),
    balanceLine(now, shown),
    spendLine(web, shown),
  ];
}

/** Every row of `lines` as the eye reads them, each with those it holds after it. */
function flat(lines: readonly Line[]): Line[] {
  return lines.flatMap((each) => [each, ...flat(each.kids)]);
}

export type { Dot, Kind, Line, Shown };
export { BALANCE, flat, foldOf, found, outlineOf, SPEND };

// The same cells as one outline, for the keys, a screen reader and a phone:
// a row for each cell that needs him or is stuck; a row for each machine or
// builder in trouble, or that another page's link names, saying only what
// is wrong, its figures kept for when it is open; the rest folded by
// how they stand, each fold opening to rows at the same level, the busiest
// first, twelve and then one more fold for the rest; and, last, two closed
// rows the map itself never draws: the realm's balance and what the cells
// spent today. A row opens in place, a cell to what it opens to on the map
// (opened.ts). Decided from the reading alone, apart from the drawing that
// writes it; where the reader is and what they have open is the kit's walk
// (outlining.ts).

import { troublesOf } from "./foot.ts";
import {
  flagNames,
  flagWords,
  heldFlags,
  loadWords,
  type MachineFacts,
  machineFacts,
  machineHealth,
  machineTrouble,
  type Share,
  shareWords,
} from "./health.ts";
import type { Now } from "./model.ts";
import { saysOf } from "./opened.ts";
import { bySpend, cellSpendWords, restWords, shownAndRest } from "./spend.ts";
import type { Drawn, Mark, Web } from "./web.ts";
import { age, clock } from "./when.ts";
import {
  AT_LIST,
  builderSays,
  builderWords,
  type Cell,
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
type Kind = "cell" | "fold" | "machine" | "builder" | "balance" | "spend" | "share";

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
}

/** What the reader has made of the outline. */
interface Shown {
  /** The rows opened in place, the outermost first. */
  readonly path: readonly string[];
  /** The folds opened. */
  readonly unfolded: ReadonlySet<string>;
  /** What the find holds, which narrows the outline to the cells named like it. */
  readonly query: string;
  /** The machine or builder another page's link names, by its row's id, drawn though it is well. */
  readonly named: string | null;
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
    when: "",
    drawn: null,
    open: null,
    small: false,
    cell: null,
    kids: [],
    facts: [],
    ...more,
  };
}

/** The marks of `web` that are cells, husks left out. */
function cellMarks(web: Web): (Mark & { readonly cell: Cell })[] {
  return [...web.marks.values()].filter(
    (mark): mark is Mark & { readonly cell: Cell } => mark.cell !== null,
  );
}

/** A cell's row, under the row `holder` where it isn't at the top. */
function cellLine(
  mark: Mark & { readonly cell: Cell },
  at: string,
  shown: Shown,
  holder = "",
): Line {
  const { cell } = mark;
  const id = `${holder}c:${cell.address}`;
  let tone: Line["tone"] = "";
  if (cell.standing === "asks") {
    tone = "asks";
  } else if (cell.standing === "stuck") {
    tone = "alert";
  }
  return line(id, "cell", cell.short, {
    says: saysOf(cell),
    tone,
    when: age(cell.usage?.last_turn ?? cell.since, at),
    drawn: mark.drawn,
    open: shown.path.includes(id),
    cell: cell.address,
  });
}

/** Cells in the order a list gives them: the busiest first, then by name. */
function busiestFirst(one: Mark & { readonly cell: Cell }, other: Mark & { readonly cell: Cell }) {
  return other.degree - one.degree || collate(one.cell.short, other.cell.short);
}

/** Cells in the order a machine lists them: worst first, then the busiest. */
function worstFirst(one: Mark & { readonly cell: Cell }, other: Mark & { readonly cell: Cell }) {
  const by = STANDINGS.indexOf(one.cell.standing) - STANDINGS.indexOf(other.cell.standing);
  return by || busiestFirst(one, other);
}

/**
 * The rows of `marks` a list shows: the first twelve, then one more row
 * saying how many follow, a fold that stays where it is and opens to them
 * after it at the same level, as every outline's fold does.
 */
function listed(
  marks: readonly (Mark & { readonly cell: Cell })[],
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
  ["f:moving", "At work", (cell) => !cell.receptor && cell.standing === "moving"],
  ["f:quiet", "Waiting", (cell) => !cell.receptor && cell.standing === "quiet"],
  ["f:dormant", "Parked", (cell) => !cell.receptor && cell.standing === "dormant"],
  ["f:receptor", "Receptors", (cell) => cell.receptor],
];

/** The folds, each one row saying how many cells it stands for, and those rows once opened. */
function folds(web: Web, shown: Shown): Line[] {
  const marks = cellMarks(web);
  return FOLDS.flatMap(([id, name, holds]) => {
    const held = marks.filter((mark) => holds(mark.cell)).sort(busiestFirst);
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
      when: age(lately || null, web.at),
      open,
    });
    return open ? [fold, ...listed(held, id, web.at, { shown, small: true })] : [fold];
  });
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

/** A machine's share of the realm's work, where the balance reads one. */
function shareOf(machine: MachineFacts): Share | null {
  const share = (machine as { readonly share?: unknown }).share;
  return typeof share === "object" && share !== null ? share : null;
}

/**
 * The realm's balance, one closed row: even, or what it holds wrong, in
 * the words `mycelium balance` says it in; opened, each machine's share of
 * the work. A realm the balance service doesn't read says so.
 */
function balanceLine(now: Now, shown: Shown): Line {
  const open = shown.path.includes(BALANCE);
  if (now.balance === null) {
    return line(BALANCE, "balance", "Balance", {
      says: "not read",
      open,
      facts: ["The balance service has given no reading in the last three minutes."],
    });
  }
  const held = heldFlags(now.balance);
  const shares = machinesOf(now).flatMap((machine) => {
    const share = shareOf(machine);
    if (share === null) {
      return [];
    }
    const flags = held.filter((flag) => flagNames(flag).includes(machine.name));
    const said = [shareWords(share), ...flags.map((flag) => flagWords(flag, machine.name))];
    return [
      line(`${BALANCE}/m:${machine.name}`, "share", machine.name, {
        code: true,
        says: said.join("; "),
        tone: flags.length > 0 ? "alert" : "",
      }),
    ];
  });
  const loads = machinesOf(now)
    .map((machine) => [machine.name, loadWords(shareOf(machine)?.load)] as const)
    .filter(([, load]) => load !== "")
    .map(([name, load]) => `${name} ${load}`);
  return line(BALANCE, "balance", "Balance", {
    says: held.length > 0 ? held.map((flag) => flagWords(flag)).join("; ") : "even",
    tone: held.length > 0 ? "alert" : "",
    open,
    kids: open ? shares : [],
    facts: [
      loads.length > 0 ? `loads ${loads.join(", ")}` : "",
      `as the balance service read it at ${clock(now.balance.at, false)}`,
    ].filter(Boolean),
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

/** The outline of `now` as `shown`: every row at the top, each holding its own once open. */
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
    .sort(worstFirst)
    .map((mark) => cellLine(mark, web.at, shown));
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

export type { Kind, Line, Shown };
export { BALANCE, flat, found, outlineOf, SPEND };

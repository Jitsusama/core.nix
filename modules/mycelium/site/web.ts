// The web the map draws of one reading: a mark for each cell, one line for
// each pair that talks, one for each making and one from a receptor to each
// cell that listens to it, brighter to one it fed. No group, quest or
// machine is in it, since none is drawn. A mark is as large as the number of
// cells it talks with, filled when at work and hollow when it waits; a
// pair's line is as wide as the pair is strong and as bright as the two
// heard each other lately; a maker that has ended is still a mark, a husk,
// so its making has somewhere to start. A question waiting between two
// cells on the map is kept for its ring (waits.ts), a living cell that
// landed work today for its cap (landed.ts), a cell just made for its
// bud (buds.ts), and one overloaded for the embers on its ties (strains.ts).

import { type Fields, text, texts } from "../../local-sites/kit/records.ts";
import { budded } from "./buds.ts";
import { strainsOf } from "./strains.ts";
import { cellsOf } from "./cells.ts";
import type { Forage } from "./forage.ts";
import type { Body, Spring } from "./layout.ts";
import type { Look } from "./looks.ts";
import type { Talk } from "./talks.ts";
import type { Now, Tie } from "./model.ts";
import { owingOf, type Wait } from "./waits.ts";
import type { Audience, Cell, Landed, Owing, Strain } from "./words.ts";

/** How a mark is drawn: at work, waiting, talking with no one, out of reach, ended, or a receptor. */
type Drawn = "moving" | "idle" | "silent" | "unreached" | "husk" | "receptor";

/** One mark of the web: a cell, a receptor, or the husk of a maker that has ended. */
interface Mark {
  readonly id: string;
  readonly drawn: Drawn;
  /** How many cells it talks with, or a receptor feeds. */
  readonly degree: number;
  /** The cell it is, or none for a husk, of which the node holds no record. */
  readonly cell: Cell | null;
  /** On a receptor's mark alone: how many cells listen to it, and how many it fed. */
  readonly audience?: Audience;
  /** On a cell's mark alone, where questions wait: how many cells it owes, and waits on. */
  readonly owing?: Owing;
  /** On a cell's mark alone, where it landed work today: how much, and when the last landed. */
  readonly landed?: Landed;
  /** On a cell's mark alone, for its first ten minutes: that it was just made. */
  readonly budded?: true;
  /** On a cell's mark alone, where it stands overloaded: what it was put this hour. */
  readonly strained?: Strain;
}

/** Two marks that talk: how strong the pair is, from 0 to 1, and how fresh. */
interface Pair {
  readonly a: string;
  readonly b: string;
  readonly share: number;
  readonly fresh: number;
  readonly tie: Tie;
}

/** One making: the mark that made, the cell made, and how the node knows. */
interface Making {
  readonly by: string;
  readonly cell: string;
  readonly how: "made" | "asked" | "split";
}

/** A receptor and a cell: one that took what it heard, or one that listens to it. */
interface Want {
  readonly receptor: string;
  readonly cell: string;
}

/** A receptor's line to a cell as it is drawn, dotted: how wide, and how bright. */
interface Heard extends Want {
  readonly width: number;
  readonly alpha: number;
}

/** The web of one reading. */
interface Web {
  readonly at: string;
  readonly marks: ReadonlyMap<string, Mark>;
  /** Every pair that talks, the faintest and lightest first, as they are painted. */
  readonly pairs: readonly Pair[];
  readonly makings: readonly Making[];
  /** Each receptor and each cell it fed in the last ten minutes. */
  readonly wants: readonly Want[];
  /** Each receptor and each cell that listens to it, fed or not. */
  readonly hears: readonly Want[];
  /** What a cell is for and keeps, by its id, where its forage says: no mark is drawn by it. */
  readonly forages: ReadonlyMap<string, Forage>;
  /** The looks that wait on him, by the cell on the map that pointed him at them. */
  readonly looks: ReadonlyMap<string, readonly Look[]>;
  /** The newest thing he said to a cell on the map, and how it stands, by that cell. */
  readonly talks: ReadonlyMap<string, Talk>;
  /** Each question waiting between two cells on the map, the oldest first. */
  readonly waits: readonly Wait[];
  /** Whether it is of an earlier moment (past.ts), where nothing is his to act on. */
  readonly past?: boolean;
}

/** A strength this great or greater is drawn at a line's full width: a busy hour's talk. */
const FULL_STRENGTH = 32;

/**
 * How strong a pair is drawn, from 0 to 1. The node's strength is a
 * message's worth for each one sent, halving every two hours, so it has no
 * ceiling; each doubling of it adds the same to the line, and a busy hour's
 * talk fills it.
 */
function shareOf(strength: number): number {
  return Math.min(1, Math.log2(1 + Math.max(0, strength)) / Math.log2(1 + FULL_STRENGTH));
}

const MINUTE_MS = 60_000;

/** How bright a line is by how long ago its pair last heard each other, the freshest first. */
const FRESHNESS: readonly (readonly [number, number])[] = [
  [15 * MINUTE_MS, 1],
  [60 * MINUTE_MS, 0.75],
  [240 * MINUTE_MS, 0.4],
];

/** The brightness of a pair that last heard each other longer ago than any of those. */
const FAINTEST = 0.16;

/** How fresh a pair is, from 0.16 to 1: how lately the two heard each other, at `at`. */
function freshOf(heard: string, at: string): number {
  const ago = Date.parse(at) - Date.parse(heard);
  return FRESHNESS.find(([within]) => ago <= within)?.[1] ?? FAINTEST;
}

/** A mark's radius: a receptor's square is one size, a cell grows with those it talks with. */
function radiusOf(mark: Pick<Mark, "drawn" | "degree">, phone: boolean): number {
  if (mark.drawn === "receptor") {
    return phone ? 2.6 : 4;
  }
  return phone ? 1.5 + 0.62 * Math.sqrt(mark.degree) : 2.3 + 1.12 * Math.sqrt(mark.degree);
}

/** How wide a pair's line is drawn, a phone's a little thinner. */
function widthOf(share: number, phone: boolean): number {
  return (0.55 + 2.7 * share ** 1.7) * (phone ? 0.7 : 1);
}

/**
 * How a cell is drawn, by how it stands and whether it talks with anyone.
 * One out of reach is drawn so whether it talked or not: its mark says
 * the one thing known of it.
 */
function drawnAs(cell: Cell, degree: number): Drawn {
  if (cell.receptor) {
    return "receptor";
  }
  if (cell.standing === "unreached") {
    return "unreached";
  }
  if (degree === 0) {
    return "silent";
  }
  return cell.standing === "moving" ? "moving" : "idle";
}

/**
 * How long the ring of a mark out of reach says it is, whatever its size:
 * the sheet cuts it in two by shares of that (marks.css), so the cuts are
 * as plain on the map's smallest mark as on its largest.
 */
const RING_LENGTH = 100;

/** How the node knows a making. */
function howOf(made: { readonly asked?: true; readonly split?: true }): Making["how"] {
  if (made.asked) {
    return "asked";
  }
  return made.split ? "split" : "made";
}

/** The makings of `now`, one a cell: its book's maker before one only said to have asked. */
function makingsOf(now: Pick<Now, "made">): Making[] {
  const by = new Map<string, Making>();
  for (const made of now.made) {
    if (!by.has(made.cell)) {
      by.set(made.cell, { by: made.by, cell: made.cell, how: howOf(made) });
    }
  }
  return [...by.values()];
}

/** What every receptor's own network is named with, before its source: `outside.slack`. */
const OUTSIDE = "outside.";

/**
 * Each receptor of `cells` with each cell that listens to it. A receptor
 * says what its source asks of its person on a network of its own,
 * `outside.<source>`, and a cell's record says the networks it joined, so
 * the cells on that network are the ones that hear it: the one thing the
 * node serves a page of who listens. A cell holding a sense on a unit of a
 * receptor's source is told by no record the page is served.
 */
function hearsOf(cells: readonly Fields[]): Want[] {
  const joined = cells.flatMap((cell) => {
    const [name, networks] = [text(cell, "name"), texts(cell, "networks") ?? []];
    const outside = networks.filter((network) => network.startsWith(OUTSIDE));
    return name === undefined ? [] : [{ name, receptor: cell["type"] === "receptor", outside }];
  });
  return joined
    .filter((each) => each.receptor)
    .flatMap(({ name: receptor, outside }) =>
      joined
        .filter((each) => !each.receptor && each.outside.some((one) => outside.includes(one)))
        .map(({ name: cell }) => ({ receptor, cell })),
    );
}

/** How a receptor's line to a cell it fed is drawn, and, thinner and fainter, to one that listens. */
const FED = { width: 0.8, alpha: 0.8 } as const;
const LISTENS = { width: 0.7, alpha: 0.5 } as const;

/**
 * Each line from a receptor of `web` to a cell, once: faint and thin to a
 * cell that listens to it, and as bright as a feeding is drawn to one it
 * fed in the last ten minutes, whether or not that cell listens.
 */
function heardOf(web: Pick<Web, "wants" | "hears">): Heard[] {
  const lines = new Map<string, Heard>();
  for (const want of web.hears) {
    lines.set(`${want.receptor}~${want.cell}`, { ...want, ...LISTENS });
  }
  for (const want of web.wants) {
    lines.set(`${want.receptor}~${want.cell}`, { ...want, ...FED });
  }
  return [...lines.values()];
}

/** The web `now` draws, or none until the node has said who talks with whom. */
function webOf(now: Now): Web | undefined {
  if (now.ties === null) {
    return undefined;
  }
  const cells = new Map(cellsOf(now).map((cell) => [cell.address, cell]));
  const makings = makingsOf(now);
  // A maker the node holds no cell for has ended: it is still a mark.
  const husks = new Set(makings.map((each) => each.by).filter((by) => !cells.has(by)));
  const drawn = (id: string): boolean => cells.has(id) || husks.has(id);
  const degrees = new Map<string, number>();
  const count = (id: string): void => {
    degrees.set(id, (degrees.get(id) ?? 0) + 1);
  };
  const pairs: Pair[] = [];
  for (const tie of now.ties) {
    const [a, b] = tie.ends;
    const talks = !(cells.get(a)?.receptor || cells.get(b)?.receptor);
    if (a !== b && talks && drawn(a) && drawn(b)) {
      pairs.push({ a, b, share: shareOf(tie.strength), fresh: freshOf(tie.at, now.at), tie });
      count(a);
      count(b);
    }
  }
  const fed = new Map<string, Want>();
  for (const { receptor, cell } of now.fed ?? []) {
    if (cells.get(receptor)?.receptor === true && cells.has(cell) && receptor !== cell) {
      fed.set(`${receptor}~${cell}`, { receptor, cell });
    }
  }
  const wants = [...fed.values()];
  const hears = hearsOf(now.cells).filter(
    (each) => cells.has(each.receptor) && cells.has(each.cell),
  );
  for (const want of heardOf({ wants, hears })) {
    count(want.receptor);
  }
  const marks = new Map<string, Mark>();
  for (const [id, cell] of cells) {
    const degree = degrees.get(id) ?? 0;
    const mine = (all: readonly Want[]): number => all.filter((it) => it.receptor === id).length;
    const audience = cell.receptor ? { listens: mine(hears), fed: mine(wants) } : undefined;
    const shape = drawnAs(cell, degree);
    // A bud grows on a cell the map can see: of one out of reach, nothing is known now.
    const bud =
      shape !== "unreached" && budded(cell.since, now.at) ? { budded: true as const } : {};
    const mark = { id, drawn: shape, degree, cell, ...bud };
    marks.set(id, audience === undefined ? mark : { ...mark, audience });
  }
  for (const id of husks) {
    marks.set(id, { id, drawn: "husk", degree: degrees.get(id) ?? 0, cell: null });
  }
  pairs.sort((one, other) => one.fresh - other.fresh || one.share - other.share);
  const forages = new Map(now.forages.map((each) => [each.cell, each]));
  const looks = new Map<string, Look[]>();
  for (const look of now.looks ?? []) {
    if (marks.has(look.cell)) {
      looks.set(look.cell, [...(looks.get(look.cell) ?? []), look]);
    }
  }
  const talks = new Map(
    (now.talks ?? []).filter((talk) => marks.has(talk.address)).map((talk) => [talk.address, talk]),
  );
  // A ring stands between two living cells: a husk asks nothing, and a receptor is asked nothing.
  const asked = (id: string): boolean => marks.get(id)?.cell?.receptor === false;
  const waits = (now.waits ?? []).filter((wait) => asked(wait.from) && asked(wait.on));
  for (const [id, owing] of owingOf(waits)) {
    const mark = marks.get(id);
    if (mark !== undefined) {
      marks.set(id, { ...mark, owing });
    }
  }
  // A cap stands on a living cell: a husk is gone, and a receptor lands nothing.
  for (const { address, ...landed } of now.landed ?? []) {
    const mark = marks.get(address);
    if (asked(address) && mark !== undefined) {
      marks.set(address, { ...mark, landed });
    }
  }
  // A strain is a living cell's: a husk is put nothing it could take.
  for (const [id, strained] of strainsOf(
    pairs.map((pair) => pair.tie),
    asked,
  )) {
    const mark = marks.get(id);
    if (mark !== undefined) {
      marks.set(id, { ...mark, strained });
    }
  }
  const kept = { marks, pairs, makings, wants, hears, forages, looks, talks, waits };
  return { at: now.at, past: now.past === true, ...kept };
}

/** The pairs of `web` that `id` is an end of, each with the mark at its other end. */
function talkOf(web: Web, id: string): readonly { readonly pair: Pair; readonly with: string }[] {
  return web.pairs.flatMap((pair) => {
    if (pair.a === id) {
      return [{ pair, with: pair.b }];
    }
    return pair.b === id ? [{ pair, with: pair.a }] : [];
  });
}

/**
 * The marks `id` is drawn with once it is opened: itself, each it talks
 * with, each it made or was made by, and each a receptor feeds or is fed by.
 */
function nearOf(web: Web, id: string): Set<string> {
  const near = new Set([id]);
  for (const each of talkOf(web, id)) {
    near.add(each.with);
  }
  for (const making of web.makings) {
    if (making.by === id) {
      near.add(making.cell);
    }
    if (making.cell === id) {
      near.add(making.by);
    }
  }
  for (const want of heardOf(web)) {
    if (want.receptor === id) {
      near.add(want.cell);
    }
    if (want.cell === id) {
      near.add(want.receptor);
    }
  }
  return near;
}

/** How a standing ranks among those the keys rest on first: needing him, then stuck. */
const RESTS_FIRST: readonly string[] = ["asks", "stuck"];

/** The cells of `web` that need him, by name, as the page steps through them. */
function needing(web: Web): string[] {
  return [...web.marks.values()]
    .filter((mark) => mark.cell?.standing === "asks" && !mark.cell.receptor)
    .sort((one, other) => {
      const [a, b] = [one.cell?.short ?? "", other.cell?.short ?? ""];
      return a < b ? -1 : Number(a > b) || (one.id < other.id ? -1 : 1);
    })
    .map((mark) => mark.id);
}

/**
 * The mark the keys rest on until a hand moves them: the first cell that
 * needs him, else the first stuck, else the busiest, so the page opens on
 * what is worth a look.
 */
function restOf(web: Web): string | null {
  const rank = (mark: Mark): number => {
    const at = RESTS_FIRST.indexOf(mark.cell?.standing ?? "");
    return at === -1 || mark.cell?.receptor ? RESTS_FIRST.length : at;
  };
  const [first] = [...web.marks.values()]
    .filter((mark) => mark.cell !== null)
    .sort(
      (one, other) =>
        rank(one) - rank(other) || other.degree - one.degree || (one.id < other.id ? -1 : 1),
    );
  return first?.id ?? null;
}

/** What the layout reads of each mark of `web`: its id, its radius and how many it talks with. */
function bodiesOf(web: Web, phone: boolean): Body[] {
  return [...web.marks.values()].map((mark) => ({
    id: mark.id,
    r: radiusOf(mark, phone),
    degree: mark.degree,
  }));
}

/** How hard a receptor is pulled to each cell it fed, or that listens to it. */
const WANT_PULL = 0.5;

/**
 * The pulls of `web`: a talking pair's, the stronger the pair, and a
 * receptor's to each cell it fed or that listens to it, so it is laid
 * beside who hears it. A making pulls nothing.
 */
function springsOf(web: Web): Spring[] {
  return [
    ...web.pairs.map((pair) => ({ a: pair.a, b: pair.b, weight: 0.35 + pair.share })),
    ...heardOf(web).map((want) => ({ a: want.receptor, b: want.cell, weight: WANT_PULL })),
  ];
}

export type { Drawn, Heard, Making, Mark, Pair, Want, Web };
export {
  bodiesOf,
  freshOf,
  heardOf,
  nearOf,
  needing,
  radiusOf,
  restOf,
  RING_LENGTH,
  shareOf,
  springsOf,
  talkOf,
  webOf,
  widthOf,
};

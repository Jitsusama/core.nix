// What a cell opens to, on the map and in the outline alike: its name, what
// it says and when; what it is for, in its quest's own words; a row for each
// plan it keeps, with how many of its steps are ticked; a row for who made
// it, for its strongest tie, for how many more it talks with and for its
// repository and tree; one quiet line of facts; and its ways out, each a
// word with its key. A receptor opens to the cells that took what it heard,
// and a husk to the cells it made, since the node holds nothing else of one.
// Decided from the web alone, apart from the drawing, so each can be tried
// alone.

import { cellLink } from "../../local-sites/kit/cell.ts";
import type { Document } from "./forage.ts";
import { contextWords } from "./health.ts";
import { repoName } from "./names.ts";
import { type Mark, talkOf, type Web } from "./web.ts";
import { age, dayClock } from "./when.ts";
import { type Cell, NUMBER, plural, turnedWords } from "./words.ts";

/** What a row is of, which its mark draws. */
type RowKind = "document" | "made" | "talk" | "more" | "place" | "cell";

/** A row inside an opened cell: what it names, what it says of it, and where it leads. */
interface Row {
  readonly kind: RowKind;
  readonly what: string;
  readonly says: string;
  /** Whether what it says is a folder, set as code. */
  readonly folder?: true;
  /** Whether what it names is its quest's own words, drawn as written. */
  readonly quoted?: true;
  /** The steps of a document, drawn as a strip of bars before what it says. */
  readonly strip?: Pick<Document, "ticked" | "steps">;
  /** Where pressing it goes, or nowhere for a row that only says. */
  readonly href: string | null;
}

/** A way out of a cell: where it goes, the words for it and the key that follows it. */
interface Way {
  readonly href: string;
  readonly words: string;
  readonly key: string;
}

/** A cell opened: its name's line, its rows, its facts and its ways out. */
interface Opened {
  readonly id: string;
  readonly name: string;
  readonly says: string;
  /** Whether what it says is what it asks of him, drawn in the person's colour. */
  readonly asks: boolean;
  /** How long ago its last turn ended, or it began, said short. */
  readonly when: string;
  /** What it is for, as its quest says it, or nothing where none is written or known. */
  readonly purpose: string;
  readonly rows: readonly Row[];
  readonly facts: readonly string[];
  readonly ways: readonly Way[];
}

/** What a mark the node holds no cell for is called. */
const ENDED = "A cell that has ended";

/** How many of the cells a husk made, or a receptor fed, are rows before the rest are counted. */
const LISTED = 3;

/**
 * How many of the documents a cell keeps are rows before the rest are
 * counted, though one more is a row too, since its name says more than
 * "1 more" would.
 */
const KEPT_LISTED = 6;

/** Where a cell is home on this page. */
function cellAddress(id: string): string {
  return `#cell=${encodeURIComponent(id)}`;
}

/** What a mark is called: its cell's name, or that it has ended. */
function nameOf(mark: Mark | undefined): string {
  return mark?.cell?.short ?? ENDED.toLowerCase();
}

/** What a cell says, in a phrase beside its name. */
function saysOf(cell: Cell): string {
  switch (cell.standing) {
    case "asks":
      return cell.wants ?? "needs you";
    case "stuck":
      return "stuck, waiting to be resumed";
    case "moving":
      return cell.doing ?? (cell.receptor ? "reading" : "in a turn");
    case "dormant":
      return "parked, its place kept";
    default:
      return cell.receptor ? (cell.doing ?? "listening") : "waiting for its next word";
  }
}

/** The sum of a tie's two counts, each end's, where they are numbers. */
function notes(counts: unknown): number {
  return Array.isArray(counts)
    ? counts.reduce((sum: number, each) => sum + (typeof each === "number" ? each : 0), 0)
    : 0;
}

/** How a making is said of the cell made, and when it began. */
function madeWords(how: "made" | "asked" | "split", since: string | null, at: string): string {
  const began = age(since, at);
  const ago = began === "" ? "" : ` ${began} ago`;
  if (how === "asked") {
    return `asked for it${ago}`;
  }
  return how === "split" ? `it split from this${ago}` : `made it${ago}`;
}

/** A home folder, on Linux or a Mac, at the start of a path. */
const HOME_FOLDER = /^\/(?:home|Users)\/[^/]+/u;

/** A folder with the home folder said as ~, as Joel types it. */
function tilde(path: string): string {
  return path.replace(HOME_FOLDER, "~");
}

/** A repository's key as mycelium-link takes one: a lowercase place, then a path. */
const LINKED_KEY = /^[a-z][a-z0-9+.-]*:[A-Za-z0-9._~/-]+$/u;
/** The longest key a link names a repository by. */
const LONGEST_KEY = 200;
/** A repository GitHub keeps, whose owner and name Code addresses it by. */
const GITHUB_KEY = /^github:(?<place>[^/]+\/[^/]+)$/u;

/**
 * Where Code is home to `repository`: by its owner and name where GitHub
 * keeps it, as Code's own address says one, else by its name alone.
 */
function codeAddress(repository: string): string {
  const place = GITHUB_KEY.exec(repository)?.groups?.["place"] ?? repoName(repository);
  return `../code/#repo=${encodeURIComponent(place)}`;
}

/** The row of the repository and tree `cell` works in, or none where it names none. */
function placeRow(cell: Cell): Row[] {
  const { repository } = cell;
  if (repository === null) {
    return [];
  }
  const linked = repository.length <= LONGEST_KEY && LINKED_KEY.test(repository);
  return [
    {
      kind: "place",
      what: `${repoName(repository)}${cell.branch === null ? "" : `, in the tree ${cell.branch}`}`,
      says: cell.cwd === null ? "" : tilde(cell.cwd),
      ...(cell.cwd === null ? {} : { folder: true as const }),
      // The launcher takes a repository up by its whole key; Code's page is the way beside it.
      href: linked ? `mycelium:repository/${repository}` : codeAddress(repository),
    },
  ];
}

/** The rows of who made the cell at `id`, its strongest tie and how many more it talks with. */
function talkRows(web: Web, id: string): Row[] {
  const rows: Row[] = [];
  const made = web.makings.find((each) => each.cell === id);
  if (made !== undefined) {
    const since = web.marks.get(id)?.cell?.since ?? null;
    rows.push({
      kind: "made",
      what: nameOf(web.marks.get(made.by)),
      says: madeWords(made.how, since, web.at),
      href: cellAddress(made.by),
    });
  }
  const talk = [...talkOf(web, id)].sort(
    (one, other) => other.pair.tie.strength - one.pair.tie.strength,
  );
  const [strongest, ...rest] = talk;
  if (strongest !== undefined) {
    const [hour, today] = [notes(strongest.pair.tie.hour), notes(strongest.pair.tie.today)];
    let says = `last heard ${age(strongest.pair.tie.at, web.at)} ago`;
    if (hour > 0) {
      says = `${plural(hour, "note")} between them this hour`;
    } else if (today > 0) {
      says = `${plural(today, "note")} between them today`;
    }
    rows.push({
      kind: "talk",
      what: nameOf(web.marks.get(strongest.with)),
      says,
      href: cellAddress(strongest.with),
    });
  }
  if (rest.length > 0) {
    const lately = rest.filter((each) => notes(each.pair.tie.hour) > 0).length;
    rows.push({
      kind: "more",
      what: `${rest.length} more it talks with`,
      says: lately > 0 ? `${lately} in the last hour` : "none in the last hour",
      href: null,
    });
  }
  return rows;
}

/**
 * What a document's row says: its kind in the node's word, then how many
 * of its steps are ticked. Steps only: a plan with every step ticked may
 * still be in build, so it is never said done, nor as a share.
 */
function keptWords(kept: Document): string {
  const steps =
    kept.steps === 0 ? "" : `${NUMBER.format(kept.ticked)} of ${plural(kept.steps, "step")}`;
  return [kept.kind, steps].filter(Boolean).join(" · ");
}

/**
 * A row for each document a cell keeps, plans first as its forage lists
 * them, each named by its title: its quest's words. They lead nowhere,
 * since no page is home to a plan.
 */
function keptRows(documents: readonly Document[]): Row[] {
  const listed = documents.length > KEPT_LISTED + 1 ? KEPT_LISTED : documents.length;
  const rows: Row[] = documents.slice(0, listed).map((kept) => ({
    kind: "document",
    what: kept.title,
    says: keptWords(kept),
    ...(kept.steps === 0 ? {} : { strip: { ticked: kept.ticked, steps: kept.steps } }),
    quoted: true,
    href: null,
  }));
  const more = documents.length - listed;
  return more > 0
    ? [...rows, { kind: "more", what: `${more} more it keeps`, says: "", href: null }]
    : rows;
}

/** Rows for the first few of `ids`, each a cell said as `says`, and a count of the rest. */
function cellRows(web: Web, ids: readonly string[], says: string): Row[] {
  const rows: Row[] = ids.slice(0, LISTED).map((id) => ({
    kind: "cell",
    what: nameOf(web.marks.get(id)),
    says,
    href: cellAddress(id),
  }));
  const more = ids.length - rows.length;
  return more > 0 ? [...rows, { kind: "more", what: `${more} more`, says, href: null }] : rows;
}

/** The one line of facts under a session's rows: how it stands, its context and its turns. */
function factsOf(cell: Cell, at: string): string[] {
  const last = cell.usage?.last_turn ?? null;
  const since = last === null ? "" : ` since ${dayClock(last, at)}`;
  let stands = "";
  if (cell.standing === "asks") {
    stands = `waiting on you${since}`;
  } else if (cell.standing === "quiet") {
    stands = last === null ? "" : `waiting${since}`;
  }
  return [stands, contextWords(cell), turnedWords(cell.usage)].filter(Boolean);
}

/**
 * The words of each way out of a cell, by what it does: talking to it in
 * the launcher, going to its own window, and its repository on Code. The
 * table of what Joel can do on each surface reads these names
 * (modules/mycelium/surfaces/acts.toml).
 */
const WAY_WORDS = {
  talk: "the launcher",
  go: "its window",
  code: "Code",
} as const;

/** The ways out of a session: the launcher's talk on it, its own window, and Code. */
function waysOf(cell: Cell): Way[] {
  const launcher = cellLink(cell.address, cell.host);
  const ways: Way[] = [];
  if (launcher !== null) {
    ways.push({ href: launcher, words: WAY_WORDS.talk, key: "o" });
    ways.push({ href: `${launcher}/go`, words: WAY_WORDS.go, key: "g" });
  }
  if (cell.repository !== null) {
    ways.push({ href: codeAddress(cell.repository), words: WAY_WORDS.code, key: "c" });
  }
  return ways;
}

/** What the mark at `id` opens to, or nothing where the web holds no such mark. */
function openedOf(web: Web, id: string): Opened | undefined {
  const mark = web.marks.get(id);
  if (mark === undefined) {
    return undefined;
  }
  const { cell } = mark;
  if (cell === null) {
    const made = web.makings.filter((each) => each.by === id).map((each) => each.cell);
    return {
      id,
      name: ENDED,
      says: `it made ${plural(made.length, "cell")} still here`,
      asks: false,
      when: "",
      purpose: "",
      rows: cellRows(web, made, "it made this"),
      facts: [],
      ways: [],
    };
  }
  if (cell.receptor) {
    const fed = web.wants.filter((each) => each.receptor === id).map((each) => each.cell);
    return {
      id,
      name: cell.short,
      says: saysOf(cell),
      asks: false,
      when: "",
      purpose: "",
      rows: cellRows(web, fed, "took what it heard"),
      facts: [fed.length === 0 ? "no cell took what it heard in the last ten minutes" : ""].filter(
        Boolean,
      ),
      ways: [],
    };
  }
  const forage = web.forages.get(id);
  return {
    id,
    name: cell.short,
    says: saysOf(cell),
    asks: cell.standing === "asks",
    when: age(cell.usage?.last_turn ?? cell.since, web.at),
    purpose: forage?.purpose ?? "",
    rows: [...keptRows(forage?.documents ?? []), ...talkRows(web, id), ...placeRow(cell)],
    facts: factsOf(cell, web.at),
    ways: waysOf(cell),
  };
}

export type { Opened, Row, RowKind, Way };
export { cellAddress, codeAddress, openedOf, saysOf };

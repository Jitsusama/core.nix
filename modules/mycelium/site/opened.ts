// What a cell opens to, on the map and in the outline alike, in the order
// the eye should meet it: its name; what it asks of him, or what is wrong
// with it, and since when; its ways out, each a word with its key; what it
// is for, in its quest's own words; a row for each plan it keeps, with how
// many of its steps are ticked; and last, said aside, a line each for who
// made it, who it talks with, who it owes an answer and waits on for one,
// and where it works, then how it stands, where it asks nothing, and one
// line of facts, the first what it landed today. A receptor opens to the cells
// that took what it heard, with who listens to it said aside, and a husk
// to the cells it made, since the node holds nothing else of one. Decided
// from the web alone, apart from the drawing, so each can be tried alone.

import { cellLink } from "../../local-sites/kit/cell.ts";
import { type Act, actsOf } from "./acts.ts";
import { budFact } from "./buds.ts";
import type { Document } from "./forage.ts";
import { contextWords } from "./health.ts";
import { landedFact } from "./landed.ts";
import type { Look } from "./looks.ts";
import type { Talk } from "./talks.ts";
import { brief, cut, repoName } from "./names.ts";
import { waitAsides } from "./waits.ts";
import { type Drawn, type Mark, type Pair, talkOf, type Web } from "./web.ts";
import { age, dayClock } from "./when.ts";
import { type Cell, NUMBER, plural, STANDING_WORD, strainWords, turnedWords } from "./words.ts";

/** What a row is of, which its mark draws. */
type RowKind = "talk" | "look" | "document" | "more" | "cell";

/** A row inside an opened cell: what it names, what it says of it, and where it leads. */
interface Row {
  readonly kind: RowKind;
  readonly what: string;
  readonly says: string;
  /** Whether what it names is its quest's own words, drawn as written. */
  readonly quoted?: true;
  /** The steps of a document, drawn as a strip of bars before what it says. */
  readonly strip?: Pick<Document, "ticked" | "steps">;
  /** How a cell's mark is drawn, and whether what it says asks or tells of trouble. */
  readonly drawn?: Drawn;
  readonly tone?: Opened["tone"];
  /** Where pressing it goes, or nowhere for a row that only says. */
  readonly href: string | null;
}

/** A thing a line said aside names, pressed to go to it. */
interface Named {
  readonly name: string;
  readonly href: string;
  /**
   * What resting on it says: a cell's name whole, where the line cut it, and the folder a
   * cell works in, said under its place too.
   */
  readonly title?: string;
  /** The tree a place is in, said after its name and a dot, part of the same press. */
  readonly tree?: string;
}

/**
 * A line said aside, under all an opened cell holds: who made it, who it
 * talks with, or where it works. A few words lead it; then what it names,
 * each pressed to go there; then how many more, or how long ago; and last
 * a quiet note, a dot before it.
 */
interface Aside {
  /** What it is of, which its mark draws. */
  readonly kind: "made" | "talk" | "wait" | "heard" | "place";
  readonly lead: string;
  readonly named: readonly Named[];
  readonly rest: string;
  readonly note: string;
}

/** A way out of a cell: where it goes, the words for it and the key that follows it. */
interface Way {
  readonly href: string;
  readonly words: string;
  readonly key: string;
}

/** A cell opened: its name, what it asks, its ways out, what it holds, and what is said aside. */
interface Opened {
  readonly id: string;
  readonly name: string;
  readonly says: string;
  /**
   * Whether what it says asks something of him or tells of trouble, and so
   * is said under its name in that ink.
   */
  readonly tone: "asks" | "alert" | "";
  /**
   * How it stands, where it asks nothing and so has no line under its name
   * to say it: what its turn does, since when it has waited, what it heard.
   * A quiet line over its facts.
   */
  readonly stands: string;
  /** Since when it has asked or been stuck, by the clock, or nothing. */
  readonly since: string;
  /** How long ago its last turn ended, or it began, said short. */
  readonly when: string;
  /** What it is for, as its quest says it, or nothing where none is written or known. */
  readonly purpose: string;
  readonly rows: readonly Row[];
  readonly asides: readonly Aside[];
  readonly facts: readonly string[];
  readonly ways: readonly Way[];
  /** What he can do to it where it is, each by a key: none but for a session in reach. */
  readonly acts: readonly Act[];
}

/** What a cell he paused, or a cell paused for him, says before how it stands. */
const PAUSED = "paused";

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
    case "unreached":
      return STANDING_WORD.unreached;
    case "moving":
      return cell.doing ?? (cell.receptor ? "reading" : "in a turn");
    case "dormant":
      return "parked, its place kept";
    default:
      return cell.receptor ? (cell.doing ?? "listening") : "waiting for its next word";
  }
}

/**
 * What a cell says in the few words `room` holds, as under its name on
 * the map: its own words cut at a word's end, and the page's never cut,
 * so where the page's phrase is longer than the room it is how the cell
 * stands, in the one word the page has for that.
 */
function saysBriefly(cell: Cell, room: number): string {
  const says = saysOf(cell);
  if (says === cell.wants || says === cell.doing) {
    return cut(says, room);
  }
  return says.length <= room ? says : STANDING_WORD[cell.standing];
}

/** The sum of a tie's two counts, each end's, where they are numbers. */
function notes(counts: unknown): number {
  return Array.isArray(counts)
    ? counts.reduce((sum: number, each) => sum + (typeof each === "number" ? each : 0), 0)
    : 0;
}

/** The words that lead who made a cell, by how the node knows of the making. */
const MADE_LEAD = { made: "made by", asked: "asked for by", split: "split from" } as const;

/** How many of the cells one talks with are named before the rest are counted. */
const TALK_NAMED = 2;

/**
 * How many characters of its name a cell is said aside in, cut at a word's
 * end as the map cuts a name (names.ts): two of them stand on a line with
 * what follows them, each as wide as the words it shows, so the line
 * reads as a list and the room after a name is a word's and no more.
 */
const ASIDE_NAME = 20;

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

/**
 * The name of a tree sprouted for new work, `sprout-1796500007919-0a1b2c3d`:
 * the word, the stamp of the moment it was made, which the line says it
 * to, and a tail of hex that tells it from another made that moment.
 */
const SPROUTED = /^(?<said>sprout-\d{10,})-[0-9a-f]{6,}$/u;

/**
 * A tree's name as a line says it: a sprout's is cut at its stamp, which
 * names it to a person, its tail being in the folder under it. Any other
 * is whole, though it ends as a sprout's does: what it ends in is its own.
 */
function treeName(branch: string): string {
  return SPROUTED.exec(branch)?.groups?.["said"] ?? branch;
}

/**
 * The line of the repository and tree `cell` works in, or none where it
 * names none: the repository, then the tree. The folder is what resting
 * on the place says, and the line under it (rows.ts).
 */
function placeAside(cell: Cell): Aside[] {
  const { repository } = cell;
  if (repository === null) {
    return [];
  }
  const linked = repository.length <= LONGEST_KEY && LINKED_KEY.test(repository);
  const place: Named = {
    name: repoName(repository),
    // The launcher takes a repository up by its whole key; Code's page is the way beside it.
    href: linked ? `mycelium:repository/${repository}` : codeAddress(repository),
    ...(cell.cwd === null ? {} : { title: tilde(cell.cwd) }),
    ...(cell.branch === null ? {} : { tree: treeName(cell.branch) }),
  };
  return [{ kind: "place", lead: "", named: [place], rest: "", note: "" }];
}

/** What a cell's talk came to: its notes this hour, else today's, else when it last heard. */
function notesWords(talk: readonly { readonly pair: Pair }[], at: string): string {
  const sum = (count: (tie: Pair["tie"]) => unknown): number =>
    talk.reduce((all, each) => all + notes(count(each.pair.tie)), 0);
  const [hour, today] = [sum((tie) => tie.hour), sum((tie) => tie.today)];
  if (hour > 0) {
    return `${plural(hour, "note")} this hour`;
  }
  if (today > 0) {
    return `${plural(today, "note")} today`;
  }
  // A moment as the node writes one sorts as text, so the last of them sorted is the latest.
  const heard = talk.map((each) => each.pair.tie.at).sort();
  return `last heard ${age(heard.at(-1), at)} ago`;
}

/**
 * How the cells one talks with past those named are said: `more` of them
 * counted, or, where the only one left is who made it, named on the line
 * above, that it is its maker; and where it talks with no other, alone.
 */
function restWords(named: number, more: number, maker: boolean): string {
  if (more === 0) {
    return "";
  }
  if (maker && more === 1) {
    return named === 0 ? "its maker alone" : "and its maker";
  }
  return `and ${NUMBER.format(more)} more`;
}

/** The cell `other` of `web` as a line said aside names it: cut short, leading to that cell. */
function namedOf(web: Web, other: string): Named {
  const mark = web.marks.get(other);
  const whole = nameOf(mark);
  // What a maker that has ended is called is the page's own words, which are never cut.
  const name = mark?.cell ? brief(whole, ASIDE_NAME) : whole;
  return { name, href: cellAddress(other), ...(name === whole ? {} : { title: whole }) };
}

/** The words that lead who listens to a receptor. */
const HEARD_BY = "heard by";

/**
 * The line of who listens to the receptor at `id`, said aside as a cell's
 * talk is: the first two by name, each leading to that cell, then how
 * many more. Quiet and one line, since who listens stands for hours and
 * what it fed, its rows, is what moved. None where no cell listens.
 */
function heardAside(web: Web, id: string): Aside[] {
  const cells = web.hears.filter((each) => each.receptor === id).map((each) => each.cell);
  const said = cells.slice(0, TALK_NAMED);
  const rest = restWords(said.length, cells.length - said.length, false);
  const named = said.map((cell) => namedOf(web, cell));
  return cells.length === 0 ? [] : [{ kind: "heard", lead: HEARD_BY, named, rest, note: "" }];
}

/**
 * The lines of who made the cell at `id` and who it talks with: its two
 * strongest ties by name, each leading to that cell, then how many more,
 * and what all its talk came to. Who made it is named on its own line, so
 * among those it talks with it is counted and not named again.
 */
function talkAsides(web: Web, id: string): Aside[] {
  const asides: Aside[] = [];
  const named = (other: string): Named => namedOf(web, other);
  const made = web.makings.find((each) => each.cell === id);
  if (made !== undefined) {
    const began = age(web.marks.get(id)?.cell?.since ?? null, web.at);
    asides.push({
      kind: "made",
      lead: MADE_LEAD[made.how],
      named: [named(made.by)],
      rest: began === "" ? "" : `${began} ago`,
      note: "",
    });
  }
  const talk = [...talkOf(web, id)].sort(
    (one, other) => other.pair.tie.strength - one.pair.tie.strength,
  );
  const others = talk.filter((each) => each.with !== made?.by);
  if (talk.length > 0) {
    const said = others.slice(0, TALK_NAMED);
    asides.push({
      kind: "talk",
      lead: "talks with",
      named: said.map((each) => named(each.with)),
      rest: restWords(said.length, talk.length - said.length, others.length < talk.length),
      note: notesWords(talk, web.at),
    });
  }
  return asides;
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

/**
 * A row for the newest thing he said to the cell: his words, and how they
 * stand or what the session said back. It leads nowhere.
 */
function talkRows(talk: Talk | undefined): Row[] {
  return talk === undefined
    ? []
    : [{ kind: "talk", what: talk.words, says: talk.stands, quoted: true, href: null }];
}

/**
 * A row for each look the cell pointed him at that still waits: its title and
 * what it says happened, a session's words. It leads nowhere: his launcher
 * opens a look, never this page.
 */
function lookRows(looks: readonly Look[]): Row[] {
  return looks.map(({ title, says }) => ({
    kind: "look",
    what: title,
    says,
    quoted: true,
    href: null,
  }));
}

/** Whether what `cell` says asks something of him, or tells of trouble. */
function toneOf(cell: Cell): Opened["tone"] {
  if (cell.standing === "asks") {
    return "asks";
  }
  return cell.standing === "stuck" ? "alert" : "";
}

/**
 * Rows for the first few of `ids`, and a count of the rest: each a cell as
 * its row at rest in the outline is, wearing its own mark and saying what
 * it does, in the ink of who must act where it asks. What ties them to the
 * thing opened is said once, over them, not on each.
 */
function cellRows(web: Web, ids: readonly string[]): Row[] {
  const rows: Row[] = ids.slice(0, LISTED).map((id) => {
    const mark = web.marks.get(id);
    const cell = mark?.cell ?? null;
    return {
      kind: "cell",
      what: nameOf(mark),
      says: cell === null ? "" : saysOf(cell),
      href: cellAddress(id),
      ...(mark === undefined ? {} : { drawn: mark.drawn }),
      ...(cell === null ? {} : { tone: toneOf(cell) }),
    };
  });
  const more = ids.length - rows.length;
  return more > 0 ? [...rows, { kind: "more", what: `${more} more`, says: "", href: null }] : rows;
}

/**
 * Since `when`, by the clock, or nothing where a record says none, or one
 * that is no time: the clock's formatter throws on that, and a record's
 * word is whatever was told.
 */
function sinceWords(when: string | null, at: string): string {
  return when === null || Number.isNaN(Date.parse(when)) ? "" : `since ${dayClock(when, at)}`;
}

/** Since when a session's last turn ended, by the clock, or nothing where it had none. */
function sinceOf(cell: Cell, at: string): string {
  return sinceWords(cell.usage?.last_turn ?? null, at);
}

/** What a cell out of reach says after since when, where it had parked before. */
const HAD_PARKED = "it had parked";

/**
 * How a session that asks nothing stands, the line over its facts: one
 * that waits says since when, where it has ended a turn, one out of reach
 * since when its machine has been, and that it had parked where it had,
 * and any other what it says of itself. One that asks, or is stuck, says
 * so under its name, with since when, so here it says nothing.
 */
function standsOf(cell: Cell, at: string): string {
  if (toneOf(cell) !== "") {
    return "";
  }
  if (cell.out !== undefined) {
    const reach = [saysOf(cell), sinceWords(cell.out.since, at)].filter(Boolean).join(" ");
    return cell.out.parked ? `${reach}; ${HAD_PARKED}` : reach;
  }
  const since = sinceOf(cell, at);
  const stands = cell.standing === "quiet" && since !== "" ? `waiting ${since}` : saysOf(cell);
  return cell.paused === true ? `${PAUSED}; ${stands}` : stands;
}

/** The one line of facts a session ends on: what it landed today, its context and its turns. */
function factsOf(cell: Cell, mark: Mark, web: Web): string[] {
  const landed = landedFact(mark.landed, web.at);
  const facts = [...budFact(web, mark), ...strainWords(mark.strained), ...landed];
  return [...facts, contextWords(cell), turnedWords(cell.usage)].filter(Boolean);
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

/** What a receptor's cells took, and since when the node tells of it. */
const HEARD = "what it heard in the last ten minutes";

/** What a thing opened says of a part it has nothing to say of. */
const UNSAID = "";

/** What every thing opened says where it says nothing of its own. */
const BARE = {
  tone: UNSAID,
  since: UNSAID,
  when: UNSAID,
  purpose: UNSAID,
  asides: [],
  ways: [],
  acts: [],
} as const satisfies Partial<Opened>;

/** What the mark at `id` opens to, or nothing where the web holds no such mark. */
function openedOf(web: Web, id: string): Opened | undefined {
  const mark = web.marks.get(id);
  if (mark === undefined) {
    return undefined;
  }
  const { cell } = mark;
  if (cell === null) {
    const made = web.makings.filter((each) => each.by === id).map((each) => each.cell);
    const says = `it made ${plural(made.length, "cell")} still here`;
    return {
      ...BARE,
      id,
      name: ENDED,
      says,
      stands: says,
      rows: cellRows(web, made),
      facts: [],
    };
  }
  if (cell.receptor) {
    const fed = web.wants.filter((each) => each.receptor === id).map((each) => each.cell);
    const says = saysOf(cell);
    return {
      ...BARE,
      id,
      name: cell.short,
      says,
      stands: says,
      rows: cellRows(web, fed),
      asides: heardAside(web, id),
      facts: [
        ...budFact(web, mark),
        `${fed.length === 0 ? "no cell" : plural(fed.length, "cell")} took ${HEARD}`,
      ],
    };
  }
  const forage = web.forages.get(id);
  const tone = toneOf(cell);
  return {
    id,
    name: cell.short,
    says: saysOf(cell),
    tone,
    stands: standsOf(cell, web.at),
    since: tone === "" ? "" : sinceOf(cell, web.at),
    when: age(cell.usage?.last_turn ?? cell.since, web.at),
    purpose: forage?.purpose ?? "",
    rows: [
      ...talkRows(web.talks.get(id)),
      ...lookRows(web.looks.get(id) ?? []),
      ...keptRows(forage?.documents ?? []),
    ],
    asides: [
      ...talkAsides(web, id),
      ...waitAsides(web.waits, id, { at: web.at, named: (other) => namedOf(web, other) }),
      ...placeAside(cell),
    ],
    facts: factsOf(cell, mark, web),
    ways: waysOf(cell),
    acts: web.past === true ? [] : actsOf(cell),
  };
}

export type { Aside, Named, Opened, Row, RowKind, Way };
export { cellAddress, codeAddress, openedOf, saysBriefly, saysOf };

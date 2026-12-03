// What each cell is called on the map, what each kind of network its cells
// share is called and found by, and the group a cell in no network gathers
// in, decided from the records apart from the drawing (view.js), so each can
// be tried on its own.

/** Words that never end a cut, since each leads into what was cut off. */
const SMALL: ReadonlySet<string> = new Set([
  "a",
  "an",
  "and",
  "as",
  "at",
  "by",
  "for",
  "from",
  "in",
  "into",
  "of",
  "on",
  "or",
  "the",
  "to",
  "with",
]);

/** How many characters of a title a cell's short name keeps. */
const NAME_ROOM = 26;

/** A window's title cut short, with an ellipsis written as three stops. */
const CUT_SHORT = /\u2026|\.\.\./u;
const CUT_SHORT_EVERY = /\u2026|\.\.\./gu;
/** An ellipsis ending a title, where a cut leaves one; one inside it was written. */
const CUT_AT_END = /(?:\u2026|\.\.\.)\s*$/u;

/** What splits a title into words, and the stop a cut never ends on. */
const SPACES = /\s+/u;
const TRAILING_STOP = /[:,;]$/u;

/**
 * What a window's title is split by, and the fewest parts one has when it
 * names the session between the program and the folder ("π - name - dir").
 */
const WINDOW_SPLIT = " - ";
const WINDOW_NAMED = 3;

/**
 * Words of `text` up to `room` characters, cut at a whole word and never
 * ending on a small one.
 */
const cut = (text: string, room: number): string => {
  const kept: string[] = [];
  let length = 0;
  for (const word of text.split(SPACES)) {
    if (length + word.length > room && kept.length > 0) {
      break;
    }
    kept.push(word);
    length += word.length + 1;
  }
  while (kept.length > 1 && SMALL.has((kept.at(-1) ?? "").toLowerCase())) {
    kept.pop();
  }
  return kept.join(" ").replace(TRAILING_STOP, "");
};

/**
 * Pi's own window title opens with its letter, and names the program and
 * the folder, never the work, so it is never a cell's name.
 */
const PI_WINDOW = "\u03c0 - ";

/**
 * A lane's window as start-world titles it, "π - <quest> <owner> <title>":
 * pi's letter, the quest's id and its owner's mesh address, then the title
 * whole, which may itself hold " - ", so it is never split as a window of
 * the program, the name and the folder is. The title is taken whole and
 * trimmed after, since a pattern asking it to hold a word somewhere inside
 * would try each place for it in turn, on a window a peer writes. The
 * quest is its whole id or, as quests are minted from 9 Dec 2026, its six
 * letters and digits alone (85PKB2).
 */
const START_WORLD = /^\u03c0 - (?:QEST-\d{8}-[0-9A-Z]+|[0-9A-Z]{6}) [0-9A-Z]+ (?<title>.+)$/u;

/** What splits a repository's key into its parts, and a branch into its. */
const REPO_PARTS = /[:/]/u;
const BRANCH_PARTS = "/";

/** What a cell's short name was read from, best first. */
type NamedFrom =
  | "window"
  | "purpose"
  | "plan"
  | "subject"
  | "quest"
  | "repository"
  | "starter"
  | "place";

/** A cell's short name, and what it was read from. */
interface Name {
  readonly short: string;
  readonly from: NamedFrom;
}

/**
 * A cell as the drawing holds it, of what its name is read from: its
 * window and purpose as the drawing reads them, the fields its record
 * says as the node said them, and who started it, by address.
 */
interface Nameable {
  readonly window?: string | null | undefined;
  readonly purpose?: string | null | undefined;
  readonly machine?: string | null | undefined;
  readonly plan?: unknown;
  readonly subjects?: unknown;
  readonly quest?: unknown;
  readonly repo?: unknown;
  readonly trees?: unknown;
  readonly cwd?: unknown;
  readonly starter?: string | null | undefined;
}

/** A work tree a cell holds, of what its name reads: its repository's key and its branch. */
interface Tree {
  readonly repo: string;
  readonly branch: string | null;
}

/** Whether `value` is a record of fields, as the node sends an object. */
const isRecord = (value: unknown): value is Readonly<Record<string, unknown>> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

/** `value` as words that say something: none for a blank, pi's window title or another kind. */
const saying = (value: unknown): string | null => {
  if (typeof value !== "string") {
    return null;
  }
  const said = value.trim();
  return said && !said.startsWith(PI_WINDOW) ? said : null;
};

/** A repository's name, its key's last part (`oars` of `github:harbour/oars`), as the node names it. */
const repoName = (key: string): string => key.split(REPO_PARTS).filter(Boolean).at(-1) ?? key;

/** The trees a cell holds, each with a repository, in the order it said them. */
const treesOf = (trees: unknown): readonly Tree[] =>
  Array.isArray(trees)
    ? trees.flatMap((tree: unknown) => {
        const repo = isRecord(tree) ? saying(tree["repo"]) : null;
        return isRecord(tree) && repo ? [{ repo, branch: saying(tree["branch"]) }] : [];
      })
    : [];

/**
 * The repository a cell works in, whole: its own word, as the tree of that
 * name it holds says it whole (`github:harbour/oars` for `oars`), else its
 * first tree's. The node may name a repository by its last part alone, and
 * a tree by its whole key, and the two are one repository. Where its trees
 * name two whole repositories of that part, its own word is kept as it is,
 * so the node's order of its trees never moves it from one to the other.
 */
const wholeRepositoryOf = (cell: Pick<Nameable, "repo" | "trees">): string | null => {
  const own = saying(cell.repo);
  const trees = treesOf(cell.trees);
  if (own) {
    const wholes = new Set(trees.map((tree) => tree.repo).filter((repo) => repoName(repo) === own));
    return wholes.size === 1 ? ([...wholes][0] ?? own) : own;
  }
  return trees[0]?.repo ?? null;
};

/** The repository a cell works in, by name: its whole repository's last part. */
const repositoryOf = (cell: Pick<Nameable, "repo" | "trees">): string | null => {
  const whole = wholeRepositoryOf(cell);
  return whole ? repoName(whole) : null;
};

/** The repository a cell works in, with its tree's branch's last part where it holds one. */
const repositoryWords = (cell: Nameable): string | null => {
  const repo = repositoryOf(cell);
  const branch = treesOf(cell.trees)
    .find((tree) => tree.branch && repoName(tree.repo) === repo)
    ?.branch?.split(BRANCH_PARTS)
    .filter(Boolean)
    .at(-1);
  return repo && branch ? `${branch} in ${repo}` : repo;
};

/** Where a cell runs in plain words: its folder's last part on its machine. */
const placeWords = (cell: Nameable): string => {
  const folder = (saying(cell.cwd) ?? "").split("/").filter(Boolean).at(-1);
  return `${folder || "a cell"} on ${cell.machine || "no machine"}`;
};

/**
 * A title as its whole: one cut short, ending in an ellipsis, gives way
 * to the cell's purpose where that begins with the words the cut kept and
 * goes on past them, since the purpose then says what the window could not
 * fit. An ellipsis inside a title was written there, so it cuts nothing.
 */
const wholeOf = (title: string, purpose: string | null): string => {
  if (!CUT_AT_END.test(title)) {
    return title;
  }
  const kept = title.replace(CUT_AT_END, "").trim();
  return purpose?.startsWith(kept) && purpose.length > kept.length ? purpose : title;
};

/**
 * The title a window in start-world's form holds, or nothing for another
 * window. A line break after the title is trimmed before the pattern reads
 * it, since the pattern's end would not pass one.
 */
const startedTitle = (window: string | null | undefined): string | null =>
  START_WORLD.exec((window ?? "").trimEnd())?.groups?.["title"]?.trim() || null;

/** The words in a window's title between the program and the folder ("name" of "π - name - dir"). */
const windowMiddle = (window: string | null | undefined): string => {
  const parts = (window ?? "").split(WINDOW_SPLIT);
  return parts.length >= WINDOW_NAMED ? parts.slice(1, -1).join(WINDOW_SPLIT) : "";
};

/**
 * What a cell with no window or title of its own says of itself, best
 * first: what its plan does next, its first subject, its quest, its
 * repository and tree, and who started it.
 */
const RUNGS: readonly (readonly [NamedFrom, (cell: Nameable) => string | null])[] = [
  ["plan", (cell) => (isRecord(cell.plan) ? saying(cell.plan["next"]) : null)],
  [
    "subject",
    (cell) =>
      (Array.isArray(cell.subjects) ? cell.subjects.map(saying).find(Boolean) : null) ?? null,
  ],
  ["quest", (cell) => saying(cell.quest)],
  ["repository", repositoryWords],
  ["starter", (cell) => (saying(cell.starter) ? `started by ${saying(cell.starter)}` : null)],
];

/** The rungs whose words are cut to a name's room, as a title is. */
const CUT_RUNGS: ReadonlySet<NamedFrom> = new Set(["plan", "subject"]);

/**
 * A session's short name: the title a window in start-world's form holds,
 * cut short as a project's title is; else the one its window goes by
 * ("Git upkeep" of "π - Git upkeep - kestrel"), else its project's title
 * cut short, else the window's own where it was cut mid-word. A cell with
 * none of those, as a World lane whose only title is pi's window, goes by
 * the best it says of itself (RUNGS), and one saying nothing by where it
 * runs, never by its code nor as unnamed.
 */
const nameOf = (cell: Nameable): Name => {
  const started = startedTitle(cell.window);
  if (started) {
    return { short: cut(wholeOf(started, saying(cell.purpose)), NAME_ROOM), from: "purpose" };
  }
  const middle = windowMiddle(cell.window);
  if (middle && !CUT_SHORT.test(middle)) {
    return { short: middle, from: "window" };
  }
  const purpose = saying(cell.purpose);
  if (purpose) {
    return { short: cut(purpose, NAME_ROOM), from: "purpose" };
  }
  const kept = middle.replace(CUT_SHORT_EVERY, "").trim();
  if (kept) {
    return { short: kept, from: "window" };
  }
  for (const [from, said] of RUNGS) {
    const words = said(cell);
    if (words) {
      return { short: CUT_RUNGS.has(from) ? cut(words, NAME_ROOM) : words, from };
    }
  }
  return { short: placeWords(cell), from: "place" };
};

/** The form a machine is drawn in, as health.ts's machineForm says it; none where unlisted. */
type Form = "basin" | "lent" | "shut" | null | undefined;

/** A group of cells in no network, as the drawing gathers them. */
interface Gathering {
  readonly key: string;
  readonly name: string;
  readonly carries: string;
}

/** A network or group as the page holds it, of whether it is gathered and its cells. */
interface Gathered<Cell> {
  readonly gathered?: boolean;
  readonly cells: readonly Cell[];
}

/** A cell as the drawing holds it, of what its group is read from. */
interface Gatherable {
  readonly repo?: unknown;
  readonly trees?: unknown;
  readonly machine?: string | null | undefined;
}

/**
 * The group a cell in no network gathers in: its repository's, keyed by
 * the whole repository, so two of one name stay apart, and named by its
 * last part; else its machine's, named as what the machine is: lanes on
 * one lent or borrowed from a basin, sessions on bare metal or one the
 * node doesn't list. Each kind's keys begin apart (#repository., #machine),
 * and no network's key begins with #, so no two groups share one, and a
 * cell keeps its group's key from one reading to the next. A cell naming
 * its repository by its last part alone gathers with the one repository of
 * that name `wholes` holds, so one repository is never drawn as two.
 */
const gatheringOf = (
  cell: Gatherable,
  form: Form,
  wholes: ReadonlyMap<string, string> = new Map(),
): Gathering => {
  const named = wholeRepositoryOf(cell);
  const whole = named && named === repoName(named) ? (wholes.get(named) ?? named) : named;
  if (whole) {
    const repo = repoName(whole);
    const at = whole === repo ? "" : ` at ${whole}`;
    return {
      key: `#repository.${whole}`,
      name: repo,
      carries: `cells working in the ${repo} repository${at}, in no network`,
    };
  }
  const on = cell.machine || "";
  const kind = form === "lent" || form === "basin" ? "Lanes" : "Sessions";
  return {
    key: on ? `#machine.${on}` : "#machine",
    name: `${kind} on ${on || "no machine"}`,
    carries: on ? `cells on ${on} in no network` : "cells on no known machine, in no network",
  };
};

/**
 * The whole repository each last part names among `cells`' trees and their
 * own words, where only one does: what a cell naming its repository by that
 * part alone works in. A cell whose own word is whole names it too, since a
 * cell holding no tree still says where it works. A part two repositories
 * share names neither.
 */
const wholesOf = (cells: Iterable<Pick<Nameable, "repo" | "trees">>): Map<string, string> => {
  const seen = new Map<string, Set<string>>();
  for (const cell of cells) {
    const own = saying(cell.repo);
    const named = [...treesOf(cell.trees).map((tree) => tree.repo), ...(own ? [own] : [])];
    for (const repo of named) {
      const part = repoName(repo);
      if (part !== repo) {
        seen.set(part, (seen.get(part) ?? new Set()).add(repo));
      }
    }
  }
  return new Map(
    [...seen].flatMap(([part, repos]): [string, string][] =>
      repos.size === 1 ? [[part, [...repos][0] ?? part]] : [],
    ),
  );
};

/**
 * The network a cell in no network is drawn in: that of the cell that
 * started it, else of whoever started that one, and on up, as `networkOf`
 * says each is drawn in; none where nobody up the line is in one, or the
 * line loops back.
 */
const homeOf = <Home>(
  address: string,
  startedBy: ReadonlyMap<string, string>,
  networkOf: (address: string) => Home | null,
): Home | null => {
  const seen = new Set([address]);
  for (let at = startedBy.get(address); at !== undefined && !seen.has(at); at = startedBy.get(at)) {
    const home = networkOf(at);
    if (home !== null) {
      return home;
    }
    seen.add(at);
  }
  return null;
};

/**
 * The groups in no network with cells on one machine, each holding only that
 * machine's: a repository's group gathers cells from every machine they run
 * on, and a machine's drawer counts its own in each, in its glance and in
 * its rows alike.
 */
const gatheredOn = <Cell extends { machine?: string | null }, Hub extends Gathered<Cell>>(
  hubs: Iterable<Hub>,
  machine: string,
): Hub[] =>
  [...hubs]
    .filter((hub) => hub.gathered === true)
    .map((hub) => ({ ...hub, cells: hub.cells.filter((cell) => cell.machine === machine) }))
    .filter((hub) => hub.cells.length > 0);

/**
 * What each kind of shared thing a network gathers round is called in words.
 * The model keeps only the networks whose kind is named here, so the panel
 * and the map's drawing never meet a kind without its word.
 */
const SHARED_WORD: Readonly<Record<string, string>> = {
  project: "quest",
  repository: "repository",
  group: "group",
  ties: "network of ties",
};

/**
 * The word for a kind of shared thing, or none for a kind it doesn't name.
 * Only the word list's own kinds count, so a kind such as `constructor`,
 * which every object inherits, finds no word and is never drawn.
 */
const sharedWordOf = (kind: string): string | undefined =>
  Object.hasOwn(SHARED_WORD, kind) ? SHARED_WORD[kind] : undefined;

/**
 * What find reads a shared network by: its title and its whole name, the
 * two its knot is labelled by, so a network the map names is one find finds.
 */
const foundBy = (n: { readonly key: string; readonly title?: string | null }): string =>
  `${n.title ?? ""} ${n.key}`;

export type { Form, Gathering, Name, NamedFrom };
export { cut, foundBy, gatheredOn, gatheringOf, homeOf, nameOf, SMALL, sharedWordOf, wholesOf };

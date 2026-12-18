// What each cell is called on the map, and the repository and tree it works
// in, decided from its record apart from the drawing, so each can be tried on
// its own.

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

/** What a name cut short ends in: three full stops, as the map writes every cut. */
const STOPS = "...";

/**
 * How many characters of its name a cell says on the map: at rest; whole,
 * where the keys are on it; and shorter, where it must be said and the
 * longer finds no place.
 */
const SAID = { rest: 28, whole: 64, shorter: 20 } as const;

/**
 * What tells a text's characters apart as a reader sees them: a letter
 * with its accent is one, and so are pictures joined as one, though each
 * is several of the units a string counts.
 */
const SEEN = new Intl.Segmenter(undefined, { granularity: "grapheme" });

/**
 * A text whose every unit is a character of its own: Latin letters, plain
 * or accented as one, digits and marks, none that joins the one before it.
 * Most names are, and telling a text's characters apart costs enough that
 * a fleet's names, each cut in several rooms at every drawing, showed it.
 */
const PLAIN = /^[\u0020-\u024f]*$/u;

/** The characters of `text`, as a reader sees them. */
const lettersOf = (text: string): string[] =>
  PLAIN.test(text) ? [...text] : Array.from(SEEN.segment(text), (each) => each.segment);

/**
 * `text` in at most `room` characters: whole where it fits, else its words
 * up to a whole one, its stops inside the room, and a first word longer
 * than the room cut inside itself, between two characters as a reader sees
 * them and never inside one, which would be drawn as a box. What the map
 * says of a long name beside its mark, where the whole of it would lie
 * across the web.
 */
const brief = (text: string, room: number): string => {
  // A text has no more characters than it has units, so most names are whole unread.
  if (text.length <= room || lettersOf(text).length <= room) {
    return text;
  }
  const kept = room - STOPS.length;
  return `${lettersOf(cut(text, kept)).slice(0, kept).join("")}${STOPS}`;
};

/**
 * Whether `words`, the name `whole` as the map would say it at rest, tells
 * its cell from another: whole, though it is one word or was written with
 * stops of its own, or cut to two words at the least before its stops. One
 * word and an ellipsis ("Sound...") says less than the mark's ring and the
 * foot's count do, so it is not worth the ground it takes; but a name
 * whose first word is longer than the cut holds has no word's end to be
 * cut at, and is said cut inside that word sooner than never.
 */
const telling = (words: string, whole: string): boolean => {
  if (words === whole || !words.endsWith(STOPS)) {
    return true;
  }
  const said = words.slice(0, -STOPS.length).trim();
  // Its first word as a cut would end on it: `cut` keeps that word whatever the room.
  const first = cut(whole, 0);
  return said.split(SPACES).length > 1 || lettersOf(first).length > lettersOf(said).length;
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
 * quest is its whole id, under the prefix it was made with or the one a
 * hypha's id takes next, or its six letters and digits alone (85PKB2).
 */
const START_WORLD =
  /^\u03c0 - (?:(?:QEST|HYPH)-\d{8}-[0-9A-Z]+|[0-9A-Z]{6}) [0-9A-Z]+ (?<title>.+)$/u;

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
  readonly hypha?: unknown;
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

/**
 * The branch of the tree a cell holds in the repository it works in, by its
 * last part, or none where it holds no tree there or the tree names none.
 */
const branchOf = (cell: Pick<Nameable, "repo" | "trees">): string | null => {
  const repo = repositoryOf(cell);
  return (
    treesOf(cell.trees)
      .find((tree) => tree.branch && repoName(tree.repo) === repo)
      ?.branch?.split(BRANCH_PARTS)
      .filter(Boolean)
      .at(-1) ?? null
  );
};

/** The repository a cell works in, with its tree's branch's last part where it holds one. */
const repositoryWords = (cell: Nameable): string | null => {
  const repo = repositoryOf(cell);
  const branch = branchOf(cell);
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
  // A quest is a hypha in the mycelium's words, and a record says it by either name while
  // its writers change over: the new one first, the old where the new says nothing.
  ["quest", (cell) => saying(cell.hypha) ?? saying(cell.quest)],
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
 * none of those, as a heavy checkout's lane whose only title is pi's window, goes by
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

export type { Name, NamedFrom };
export { branchOf, brief, cut, nameOf, repoName, SAID, telling, wholeRepositoryOf };

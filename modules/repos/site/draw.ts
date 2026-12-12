// The outline drawn: a row for each repository that is active, the ones at rest folded into one
// row, and each row opened in place under itself as deep as it goes: a repository to its
// changes, its trees and its checkouts, a tree to the cells at work in it, each with a quiet
// line of facts and, on the one open deepest, the ways out of it. The marks are marks.ts's and
// which rows are active, and what each says, outline.ts's; how words go into markup is
// words.ts's. The cursor is never in the markup: the kit's walk marks it on the rows drawn
// (walk.ts and outline.ts there, whose openings say what markup they read), so moving it
// draws nothing.

import { cellLink } from "../../local-sites/kit/cell.ts";
import type { Homes } from "./homes.ts";
import { atWork, leads } from "./joins.ts";
import { listedOf as treesListed } from "./listed.ts";
import { bud, COPSE, crown, leaf, leafBeside, standsAs, THREAD, TRUNK } from "./marks.ts";
import {
  type Cell,
  type Change,
  type Checkout,
  type Grove,
  plural,
  type Repository,
  type Season,
  type Tree,
  treeAddress,
  WAITING,
} from "./model.ts";
import { AT_REST, foundIn, idOf, listedOf, partsOf, phraseOf } from "./outline.ts";
import { usedBriefly, usedFully } from "./using.ts";
import { weighedFully } from "./weight.ts";
import { code, counted, escaped, fact, tilde, type Way, ways, when } from "./words.ts";

/** What every part of the outline reads besides its own. */
interface Context {
  /** The time it's drawn at, which every age is told against. */
  readonly now: number;
  /** The home folder, said as ~. */
  readonly home: string | undefined;
  /** Where the mycelium keeps each cell's home. */
  readonly homes: Homes;
}

/** What the reader has made of the outline, which a drawing shows. */
interface Shown {
  /** The rows opened in place, the outermost first: each holds the next. */
  readonly path: readonly string[];
  /** The folds opened: the repositories at rest, a repository's resting or gone trees. */
  readonly unfolded: ReadonlySet<string>;
  /** What the find holds, which narrows the repositories to those named like it. */
  readonly query: string;
}

/** What a drawing reads all the way down. */
interface Drawing extends Context {
  readonly grove: Grove;
  readonly shown: Shown;
  /** The trees on the open path, which stay listed however a season is shortened. */
  readonly keep: ReadonlySet<string>;
}

const GITHUB_KEY = /^github:(?<place>.+)$/u;

/** What a row is, for `node` to draw: its name among the rows, its cells and what it opens to. */
interface Row {
  readonly id: string;
  readonly level: number;
  readonly classes: string;
  /** Where it's home, when it has an address a link can carry; else it's pressed, not followed. */
  readonly href?: string | undefined;
  /** What names it to the page besides its id, as attributes. */
  readonly naming?: string;
  readonly cells: string;
  /** What it holds once open; a fold holds nothing, and opens what follows it. */
  readonly inside?: (deepest: boolean) => string;
}

/** One row of the outline, and under it what it holds when it's on the open path. */
function node(row: Row, { path, unfolded }: Shown): string {
  const folds = row.inside === undefined;
  const open = folds ? unfolded.has(row.id) : path.includes(row.id);
  const deepest = path.at(-1) === row.id;
  const classes = `node ${row.classes}${open ? " open" : ""}${deepest ? " deepest" : ""}`;
  const line = row.level === 1 ? "line" : "kid";
  const pressed =
    row.href === undefined
      ? `<button type="button" class="${line}" tabindex="-1">${row.cells}</button>`
      : `<a class="${line}" href="${escaped(row.href)}" tabindex="-1">${row.cells}</a>`;
  const held =
    open && row.inside !== undefined
      ? `<div class="${row.level === 1 ? "in" : "deep"}" role="group">${row.inside(deepest)}</div>`
      : "";
  return `<div class="${classes}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${row.level}" aria-expanded="${open}" aria-selected="false"${row.naming ?? ""}>${pressed}${held}</div>`;
}

/** A fold: one quiet row standing for the rows that follow it once it's opened. */
function fold(
  { id, mark, words }: { readonly id: string; readonly mark: string; readonly words: string },
  shown: Shown,
): string {
  return node(
    {
      id,
      level: 2,
      classes: "fold quiet",
      cells: `<span class="g">${mark}</span><span class="what">${escaped(counted(words))}</span>`,
    },
    shown,
  );
}

/** How a cell stands, in words. */
function standingOf(cell: Cell): string {
  return WAITING.has(cell.standing) ? "waits on you" : cell.standing.replaceAll("-", " ");
}

/** A cell at work, opened to how it stands, where else it works and the ways to it. */
function cellNode(cell: Cell, holder: string, level: number, drawing: Drawing): string {
  const { grove, homes, home, shown } = drawing;
  const at = homes(cell.name);
  const owner = grove.repositories.find((each) => each.cells.includes(cell));
  const others = (
    owner === undefined ? [] : (leads(owner, grove.repositories).get(cell.name) ?? [])
  )
    .map((key) => grove.repositories.find((each) => each.key === key))
    .filter((each): each is Repository => each !== undefined)
    .map((each) => `<a href="${escaped(each.address)}">${escaped(each.name)}</a>`);
  const also = others.length === 0 ? "" : `also at work in ${others.join(", ")}`;
  const launcher = cellLink(cell.name, grove.machine);
  return node(
    {
      id: idOf("cell", holder, cell.name),
      level,
      classes: WAITING.has(cell.standing) ? "cell asks" : "cell",
      href: at === undefined ? undefined : `../${at}`,
      naming: ` data-key="cell:${escaped(cell.name)}"`,
      cells: `<span class="g">${THREAD}</span><span class="what code" translate="no">${escaped(cell.name)}</span><span class="says">${escaped(cell.title)}</span>`,
      inside: (deepest) =>
        fact([escaped(standingOf(cell)), `in ${code(tilde(cell.cwd, home))}`, also]) +
        (deepest
          ? ways([
              launcher === null ? undefined : { href: launcher, words: "the launcher", key: "o" },
              launcher === null
                ? undefined
                : { href: `${launcher}/go`, words: "its window", key: "w" },
              at === undefined ? undefined : { href: `../${at}`, words: "the map", key: "m" },
            ])
          : ""),
    },
    shown,
  );
}

/** The cells at work among `cells`, each a row under what holds them. */
function cellNodes(
  cells: readonly Cell[],
  holder: string,
  level: number,
  drawing: Drawing,
): string {
  return atWork(cells)
    .map((each) => cellNode(each, holder, level, drawing))
    .join("");
}

/** The name of where `url` is kept, as a way out says it. */
function hostOf(url: string): string {
  try {
    const { hostname } = new URL(url);
    return hostname === "github.com" ? "GitHub" : hostname;
  } catch {
    return "its remote";
  }
}

/** A change: its bud, number and title, how it stands, and opened, what fails and where it is. */
function changeNode(change: Change, repository: Repository, shown: Shown): string {
  const asks = change.checks === "failing" || change.review !== "none" ? " asks" : "";
  const number = change.number === undefined ? "" : `<span class="no">#${change.number}</span> `;
  const failed = change.failed.map(code).join(", ");
  return node(
    {
      id: idOf("change", repository.key, change.key),
      level: 2,
      classes: `change ${change.checks}`,
      href: change.url,
      cells: `<span class="g">${bud(change)}</span><span class="what">${number}${escaped(change.title)}</span><span class="says${asks}">${escaped(standsAs(change))}</span>`,
      inside: (deepest) =>
        fact([
          change.branch === "" ? "" : `on ${code(change.branch)}`,
          failed === "" ? "" : `fails ${failed}`,
        ]) +
        (deepest && change.url !== undefined
          ? ways([{ href: change.url, words: hostOf(change.url), key: "r" }])
          : ""),
    },
    shown,
  );
}

/** What a tree's row says after its branch: when it was written, and the cells at work in it. */
function treeSays(tree: Tree, now: number): string {
  const written =
    tree.season === "gone"
      ? "its folder is gone"
      : tree.writtenAt === undefined
        ? ""
        : `written ${when(tree.writtenAt, now)} ago`;
  const cells = atWork(tree.cells).length;
  return [written, cells === 0 ? "" : escaped(counted(`${plural(cells, "cell")} at work`))]
    .filter(Boolean)
    .join(" · ");
}

/** One tree: its leaf and branch, and opened, the cells in it, its folder and its change. */
function treeNode(tree: Tree, drawing: Drawing): string {
  const { now, home, shown } = drawing;
  const id = idOf("tree", tree.path);
  const branch = tree.branch ?? (tree.commit === undefined ? "" : tree.commit.slice(0, 10));
  const { change } = tree;
  const number = change?.number === undefined ? "its change" : `#${change.number}`;
  const forChange =
    change === undefined
      ? ""
      : `for ${change.url === undefined ? number : `<a href="${escaped(change.url)}">${number}</a>`}`;
  return node(
    {
      id,
      level: 2,
      classes: `tree ${tree.season}`,
      href: treeAddress(tree.path),
      naming: ` data-path="${escaped(tree.path)}" data-home="code/${escaped(treeAddress(tree.path))}"`,
      cells: `<span class="g">${leaf(tree.season)}</span><span class="what code" translate="no">${escaped(branch)}${tree.snapshot ? ' <span class="snap">snapshot</span>' : ""}</span><span class="says">${treeSays(tree, now)}</span>`,
      inside: (deepest) =>
        cellNodes(tree.cells, id, 3, drawing) +
        fact([code(tilde(tree.path, home)), forChange, escaped(counted(usedFully(tree.using)))]) +
        (deepest && change?.url !== undefined
          ? ways([{ href: change.url, words: hostOf(change.url), key: "r" }])
          : ""),
    },
    shown,
  );
}

/** A checkout's branch and how far it is from its remote, in words. */
function driftOf(checkout: Checkout): string {
  return [
    checkout.bare ? "bare" : checkout.branch === undefined ? "" : `on ${code(checkout.branch)}`,
    checkout.behind ? `${checkout.behind} behind` : "",
    checkout.ahead ? `${checkout.ahead} ahead` : "",
  ]
    .filter(Boolean)
    .join(", ");
}

/** One checkout of several, or one a cell works in: its folder, and opened, what it weighs. */
function checkoutNode(checkout: Checkout, drawing: Drawing): string {
  const id = idOf("checkout", checkout.path);
  return node(
    {
      id,
      level: 2,
      classes: "checkout",
      naming: ` data-path="${escaped(checkout.path)}"`,
      cells: `<span class="g">${TRUNK}</span><span class="what code" translate="no">${escaped(tilde(checkout.path, drawing.home))}</span><span class="says">${driftOf(checkout)}</span>`,
      inside: () =>
        cellNodes(checkout.cells, id, 3, drawing) +
        fact([
          escaped(counted(weighedFully(checkout.weight))),
          escaped(counted(usedFully(checkout.using))),
        ]),
    },
    drawing.shown,
  );
}

/** What a season's fold says of the trees it stands for. */
const FOLDED: { readonly [season in Season]: string } = {
  today: "more written today",
  week: "more written this week",
  resting: "resting",
  gone: "gone",
};

/**
 * A repository's trees of one `season`. Those written today and this week are listed, the ones
 * worth it first and twelve at most, the rest behind a fold; the resting and the gone stand
 * behind a fold whole, and each opens at the same level.
 */
function seasonNodes(repository: Repository, season: Season, drawing: Drawing): string {
  const { shown, keep } = drawing;
  const trees = repository.trees.filter((each) => each.season === season);
  if (trees.length === 0) {
    return "";
  }
  const quiet = season === "resting" || season === "gone";
  const id = idOf("fold", repository.key, season);
  const listed = quiet ? trees.filter((each) => keep.has(each.path)) : treesListed(trees, keep);
  const rest = trees.filter((each) => !listed.includes(each));
  const drawn = (these: readonly Tree[]): string =>
    these.map((each) => treeNode(each, drawing)).join("");
  if (rest.length === 0) {
    return drawn(listed);
  }
  const words = quiet
    ? `${plural(rest.length, "tree")} ${FOLDED[season]}`
    : `${rest.length.toLocaleString("en-CA")} ${FOLDED[season]}`;
  const row = fold({ id, mark: leafBeside(season), words }, shown);
  return drawn(listed) + row + (shown.unfolded.has(id) ? drawn(rest) : "");
}

/** Whether `repository`'s checkouts are rows of their own, rather than said among its facts. */
function checkoutsListed(repository: Repository): boolean {
  return (
    repository.checkouts.length > 1 ||
    repository.checkouts.some((each) => atWork(each.cells).length > 0)
  );
}

/** The repositories `repository`'s cells work across, each linked, with how many join them. */
function joinedBy(repository: Repository, grove: Grove): string {
  const leading = leads(repository, grove.repositories);
  return repository.joined
    .map((key) => grove.repositories.find((each) => each.key === key))
    .filter((each): each is Repository => each !== undefined)
    .map((each) => {
      const cells = [...leading.values()].filter((keys) => keys.includes(each.key)).length;
      const by = cells === 0 ? "" : ` by ${escaped(counted(plural(cells, "cell")))}`;
      return `joined to <a href="${escaped(each.address)}">${escaped(each.name)}</a>${by}`;
    })
    .join(" · ");
}

/** The longest key a mycelium: link names a repository by, as mycelium-link takes one. */
const LONGEST_KEY = 200;
/** A key as mycelium-link takes one: a lowercase place, then a path of plain letters. */
const LINKED_KEY = /^[a-z][a-z0-9+.-]*:[A-Za-z0-9._~/-]+$/u;

/**
 * Where the launcher takes the repository up, since a page never acts: there it's pulled, its
 * gone trees forgotten and its store gathered. Nothing for a key the link couldn't carry
 * whole, which the launcher would refuse.
 */
function launcherOf(repository: Repository): Way | undefined {
  const { key } = repository;
  return key.length > LONGEST_KEY || !LINKED_KEY.test(key)
    ? undefined
    : { href: `mycelium:repository/${key}`, words: "the launcher", key: "o" };
}

/** Where `repository`'s remote keeps it, when that is somewhere a link reaches. */
function remoteOf(repository: Repository): Way | undefined {
  const github = GITHUB_KEY.exec(repository.key)?.groups?.["place"];
  return github === undefined
    ? undefined
    : { href: `https://github.com/${github}`, words: "GitHub", key: "r" };
}

/** The quiet line of a repository open: its one checkout, what works in it, where it joins. */
function repositoryFacts(repository: Repository, drawing: Drawing): string {
  const { home, grove } = drawing;
  const [only] = checkoutsListed(repository) ? [] : repository.checkouts;
  const checkout =
    only === undefined
      ? []
      : [
          [code(tilde(only.path, home)), driftOf(only)].filter(Boolean).join(" "),
          escaped(counted(weighedFully(only.weight))),
        ];
  const trunk =
    repository.trunk === undefined
      ? "no trunk named"
      : only?.branch === repository.trunk
        ? ""
        : `its trunk is ${code(repository.trunk)}`;
  return fact([
    ...checkout,
    trunk,
    escaped(counted(usedBriefly(repository.using))),
    repository.cutIn === undefined ? "" : `most trees in ${code(tilde(repository.cutIn, home))}`,
    joinedBy(repository, grove),
  ]);
}

/** What a repository holds once open: its changes, its checkouts, its trees, then its facts. */
function insideRepository(repository: Repository, deepest: boolean, drawing: Drawing): string {
  const seasons: readonly Season[] = ["today", "week", "resting", "gone"];
  return [
    ...repository.changes.map((each) => changeNode(each, repository, drawing.shown)),
    ...(checkoutsListed(repository)
      ? repository.checkouts.map((each) => checkoutNode(each, drawing))
      : []),
    ...seasons.map((each) => seasonNodes(repository, each, drawing)),
    repositoryFacts(repository, drawing),
    deepest ? ways([launcherOf(repository), remoteOf(repository)]) : "",
  ].join("");
}

/** One repository as a row: its tree, its name, its one phrase and its age. */
function repositoryNode(
  repository: Repository,
  active: boolean,
  largest: number,
  drawing: Drawing,
): string {
  const { asks, rest } = phraseOf(repository, active);
  const said = [
    asks === "" ? "" : `<span class="asks">${escaped(counted(asks))}</span>`,
    escaped(counted(rest)),
  ]
    .filter(Boolean)
    .join(", ");
  return node(
    {
      id: idOf("repository", repository.key),
      level: 1,
      classes: active ? "repo" : "repo resting",
      href: repository.address,
      naming: ` data-key="${escaped(repository.key)}" data-home="code/${escaped(repository.address)}"`,
      cells: `<span class="sap">${crown(repository, largest)}</span><span class="name" translate="no">${escaped(repository.name)}</span><span class="says">${said}</span>${when(repository.writtenAt, drawing.now)}`,
      inside: (deepest) => insideRepository(repository, deepest, drawing),
    },
    drawing.shown,
  );
}

/** The row folding the repositories at rest: how many, and when the last was written. */
function atRest(count: number, restedAt: number | undefined, drawing: Drawing): string {
  const last =
    restedAt === undefined ? "" : `, the last written ${when(restedAt, drawing.now, true)} ago`;
  const says = `${escaped(counted(plural(count, "repository", "repositories")))}${last}`;
  return node(
    {
      id: AT_REST,
      level: 1,
      classes: "repo fold group",
      cells: `<span class="sap">${COPSE}</span><span class="name">At rest</span><span class="says">${says}</span>`,
    },
    drawing.shown,
  );
}

/** The trees named on the open path, which stay listed while they hold it. */
function keptOn(path: readonly string[]): ReadonlySet<string> {
  const kept = new Set<string>();
  for (const id of path) {
    const [kind, tree] = partsOf(id);
    if (kind === "tree" && tree !== undefined) {
      kept.add(tree);
    }
  }
  return kept;
}

/**
 * The outline: the active repositories, then the ones at rest behind their fold, or, while the
 * find holds a name, every repository named like it; and what stands there when none is.
 */
function outline(grove: Grove, shown: Shown, context: Context): string {
  const drawing: Drawing = { ...context, grove, shown, keep: keptOn(shown.path) };
  const largest = Math.max(1, ...grove.repositories.map((each) => each.trees.length));
  const { active, resting, restedAt } = listedOf(grove, context.now);
  const row = (repository: Repository): string =>
    repositoryNode(repository, active.includes(repository), largest, drawing);
  if (shown.query.trim() !== "") {
    const found = foundIn(grove, shown.query);
    return found.length === 0
      ? `<p class="empty">No repository is named like ${escaped(shown.query.trim())}.</p>`
      : found.map(row).join("");
  }
  if (grove.repositories.length === 0) {
    return '<p class="empty">No repository is read here yet; one shows once the repos daemon finds it under its roots.</p>';
  }
  const folded = resting.length === 0 ? "" : atRest(resting.length, restedAt, drawing);
  const opened = shown.unfolded.has(AT_REST) ? resting.map(row).join("") : "";
  return active.map(row).join("") + folded + opened;
}

export { type Context, outline, type Shown };

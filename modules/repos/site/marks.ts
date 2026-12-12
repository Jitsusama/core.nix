// The marks Code draws: a repository as a tree whose crown holds its own trees as leaves, its
// changes as buds and the mycelium's threads at its roots; a tree's season as a leaf, a twig or
// a stump; a change as a bud. Every mark carries a true count, and alike things are drawn
// alike, so one reads against the next. Each says in words what its shape says, for a screen
// reader, where it stands alone.

import { atWork } from "./joins.ts";
import type { Change, Repository, Season } from "./model.ts";

// A tree's season is told by its leaf's shape as well as its colour: filled
// while written today, outlined this week, a bare twig resting, a stump gone.
const LEAF: { readonly [season in Season]: string } = {
  today:
    '<path class="leaf today" d="M3 13C3 7 7 3 13 3c0 6-4 10-10 10z"/><path class="vein" d="M3 13 9 7"/>',
  week: '<path class="leaf week" d="M3 13C3 7 7 3 13 3c0 6-4 10-10 10z"/>',
  resting: '<path class="twig" d="M3 13 13 3M8 8l4 1M6 10l-1-4"/>',
  gone: '<ellipse class="stump" cx="8" cy="10" rx="5" ry="2.4"/><path class="stump" d="M3 10V7.5M13 10V7.5"/><ellipse class="rings" cx="8" cy="7.5" rx="5" ry="2.4"/>',
};

const SEASON_WORDS: { readonly [season in Season]: string } = {
  today: "written today",
  week: "written this week",
  resting: "resting",
  gone: "gone",
};

/** A tree's mark, its season said in words to a screen reader. */
function leaf(season: Season): string {
  return `<svg class="mk" viewBox="0 0 16 16" role="img" aria-label="${SEASON_WORDS[season]}">${LEAF[season]}</svg>`;
}

/** A season's mark with nothing said, beside words that say it. */
function leafBeside(season: Season): string {
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true">${LEAF[season]}</svg>`;
}

// A change is a bud: dashed and closed while its checks run, open with a
// centre once they pass, split when one fails, ringed in the person's hue
// while it waits on a review. Shape tells as well as colour.
const BUD: { readonly [state in Change["checks"]]: string } = {
  passing:
    '<circle class="bud passing" cx="8" cy="8" r="5"/><circle class="heart" cx="8" cy="8" r="1.8"/>',
  pending: '<circle class="bud pending" cx="8" cy="8" r="5"/>',
  failing: '<path class="bud failing" d="M8 3a5 5 0 1 0 0 10M9.6 3.3a5 5 0 0 1 0 9.4"/>',
  none: '<circle class="bud none" cx="8" cy="8" r="5"/>',
};

const CHECKS_WORDS: { readonly [state in Change["checks"]]: string } = {
  passing: "its checks pass",
  pending: "its checks run",
  failing: "a check fails",
  none: "no checks run",
};

const REVIEW_WORDS: { readonly [state in Change["review"]]: string } = {
  approved: "approved",
  changes_asked: "changes asked for",
  waiting: "waiting on a review",
  none: "",
};

/** How a change stands, in words: its checks, its review, and that it's a draft. */
function standsAs(change: Change): string {
  return [CHECKS_WORDS[change.checks], REVIEW_WORDS[change.review], change.draft ? "a draft" : ""]
    .filter(Boolean)
    .join(", ");
}

/** A change's bud, ringed while it waits on a review, beside the words that say how it stands. */
function bud(change: Change): string {
  const ring = change.review === "waiting" ? '<circle class="asked" cx="8" cy="8" r="7.2"/>' : "";
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true">${BUD[change.checks]}${ring}</svg>`;
}

/** A cell at work: two threads under the ground. */
const THREAD =
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path class="thread" d="M8 2v5c0 3-3 4-5 7M8 7c0 3 3 4 5 7"/></svg>';

/** A checkout: a trunk on its ground, which trees are cut from. */
const TRUNK =
  '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path class="trunk" d="M8 13V4"/><path class="ground" d="M2 13h12"/></svg>';

const GOLDEN = Math.PI * (3 - Math.sqrt(5));
const CROWN_LEAVES = 48;

/** A point `radius` from the crown's middle along `angle`, as a path's numbers. */
function point(radius: number, angle: number, cx: number, cy: number): readonly [number, number] {
  return [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)];
}

/**
 * One repository as a tree. Its crown's area grows with how many trees it holds, against the
 * largest beside it; its leaves are the trees written today (filled) and this week (outlined),
 * set on a sunflower's spiral so they keep their places; its buds are its changes; each thread
 * under the ground is a cell at work in it. Its row says the same in words.
 */
function crown(repository: Repository, largest: number): string {
  const { today, week, resting, gone } = repository.seasons;
  const total = today + week + resting + gone;
  const cx = 40;
  const cy = 34;
  const radius = 9 + 21 * Math.sqrt(total / Math.max(1, largest));
  const leaves: string[] = [];
  const shown = Math.min(today + week, CROWN_LEAVES);
  for (let index = 0; index < shown; index += 1) {
    const out = (radius - 4) * Math.sqrt((index + 0.5) / Math.max(shown, 6));
    const [x, y] = point(out, index * GOLDEN, cx, cy);
    const turn = Math.round((index * GOLDEN * 180) / Math.PI) % 360;
    const kind = index < today ? "today" : "week";
    leaves.push(
      `<ellipse class="leaf ${kind}" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" rx="3.2" ry="1.7" transform="rotate(${turn} ${x.toFixed(1)} ${y.toFixed(1)})"/>`,
    );
  }
  const buds = repository.changes.slice(0, 7).map((change, index, all) => {
    const angle = -Math.PI / 2 + (index - (all.length - 1) / 2) * 0.42;
    const [x, y] = point(radius + 1.5, angle, cx, cy);
    return `<circle class="bud ${change.checks}" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="2.4"/>`;
  });
  const stumps = Array.from({ length: Math.min(gone, 4) }, (_, index) => {
    const x = index % 2 === 0 ? 28 - index * 3 : 52 + index * 3;
    return `<ellipse class="stump" cx="${x}" cy="76" rx="2.6" ry="1.2"/>`;
  });
  const threads = atWork(repository.cells)
    .slice(0, 6)
    .map((_, index, all) => {
      const spread = (index - (all.length - 1) / 2) * 9;
      return `<path class="thread" d="M40 78c0 6 ${(spread / 2).toFixed(1)} 8 ${spread.toFixed(1)} 12"/>`;
    });
  const top = cy + radius;
  const grows = today + week > 0 ? " grows" : "";
  return `<svg class="crown${grows}" viewBox="0 0 80 92" aria-hidden="true">
    <path class="trunk" d="M40 78V${Math.min(70, top).toFixed(1)}"/>
    <circle class="canopy" cx="${cx}" cy="${cy}" r="${radius.toFixed(1)}"/>
    ${leaves.join("")}${buds.join("")}
    <path class="ground" d="M8 78h64"/>${stumps.join("")}${threads.join("")}
  </svg>`;
}

/** The repositories at rest, as one drawing: three small trees on one ground. */
const COPSE = `<svg class="crown" viewBox="0 0 80 92" aria-hidden="true">
    <path class="trunk" d="M22 78V60"/><circle class="canopy" cx="22" cy="52" r="8"/>
    <path class="trunk" d="M42 78V52"/><circle class="canopy" cx="42" cy="41" r="11"/>
    <path class="trunk" d="M61 78V63"/><circle class="canopy" cx="61" cy="56" r="7"/>
    <path class="ground" d="M8 78h64"/></svg>`;

export { bud, COPSE, crown, leaf, leafBeside, SEASON_WORDS, standsAs, THREAD, TRUNK };

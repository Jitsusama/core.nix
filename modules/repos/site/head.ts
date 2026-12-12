// The words the page says of itself as its records move: the tab's title,
// which counts what's worth a look, and the one small line at the foot saying
// where it was read and how fresh it is. The head's own words never move, so
// they're the markup's (index.html).

import type { Standing } from "../../local-sites/kit/feed.ts";
import { said } from "../../local-sites/kit/status.ts";
import { type Grove, plural } from "./model.ts";

/** The tab's title: the page's name, and how many things are worth a look when any is. */
function tabOf(grove: Grove): string {
  return grove.worth.length === 0
    ? "Code"
    : `Code: ${plural(grove.worth.length, "thing")} worth a look`;
}

const STATES: readonly Standing["state"][] = ["broken", "stale", "connecting", "live"];

/** The worst of the watches' standings, the one the page says. */
function worst(standings: Iterable<Standing>): Standing | undefined {
  return [...standings].sort(
    (one, other) => STATES.indexOf(one.state) - STATES.indexOf(other.state),
  )[0];
}

/** The foot's line: where it was read, how fresh, and what couldn't be. */
function footOf(
  grove: Grove | undefined,
  now: Standing | undefined,
  heard: Iterable<string>,
): string {
  const where = grove === undefined ? "" : `Read on ${grove.machine}.`;
  const problems = [...(grove?.unread ?? []), ...heard];
  const trouble = problems.length > 0 ? `Couldn't read ${problems.join("; ")}.` : "";
  return [where, now === undefined ? "" : said(now), trouble].filter(Boolean).join(" ");
}

export { footOf, tabOf, worst };

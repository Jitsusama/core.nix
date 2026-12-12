// What the outline says of each repository before it's opened: whether it's active or at rest,
// and the one phrase after its name, what asks first, else what happened, else how big it is.
// And how each row is named, so the cursor, what's open and the address find it again in the
// next drawing. Nothing here touches the page, so each is tried in Node
// (tests/outline.test.ts).

import { atWork } from "./joins.ts";
import { type Grove, plural, type Repository, seasonOf, WAITING } from "./model.ts";
import { weighedBriefly, weightOfAll } from "./weight.ts";

/** What a row is named by: its kind, then what tells it from every other of that kind. */
function idOf(...parts: readonly string[]): string {
  return JSON.stringify(parts);
}

/** The parts `id` was named from, or none for one no row was named by. */
function partsOf(id: string): readonly string[] {
  try {
    const parts: unknown = JSON.parse(id);
    return Array.isArray(parts) && parts.every((each) => typeof each === "string") ? parts : [];
  } catch {
    return [];
  }
}

/** The row folding the repositories at rest. */
const AT_REST = idOf("fold", "rest");

/** One of `count` said as `one`, more as `many` with their count. */
function some(count: number, one: string, many: string): string {
  if (count === 0) {
    return "";
  }
  return count === 1 ? one : `${count.toLocaleString("en-CA")} ${many}`;
}

/** What asks something of the reader in `repository`, the most pressing first. */
function asksOf(repository: Repository): readonly string[] {
  const { cells, changes } = repository;
  const count = (of: readonly unknown[]): number => of.length;
  return [
    some(
      count(cells.filter((each) => WAITING.has(each.standing))),
      "a cell waits on you",
      "cells wait on you",
    ),
    some(
      count(changes.filter((each) => each.checks === "failing")),
      "a check fails",
      "changes' checks fail",
    ),
    some(
      count(changes.filter((each) => each.review === "changes_asked")),
      "a change was sent back",
      "changes were sent back",
    ),
    some(
      count(changes.filter((each) => each.review === "waiting")),
      "a change waits on a review",
      "changes wait on a review",
    ),
  ].filter(Boolean);
}

/** How big it is: its trees, or its checkouts when none was cut from them. */
function sizeOf(repository: Repository): string {
  return repository.trees.length > 0
    ? plural(repository.trees.length, "tree")
    : plural(repository.checkouts.length, "checkout");
}

/** What happened in `repository`, when nothing asks: what was written, else what works there. */
function happenedOf(repository: Repository): string {
  const { today, week } = repository.seasons;
  if (today > 0) {
    return `${plural(today, "tree")} written today`;
  }
  if (week > 0) {
    return `${plural(week, "tree")} this week`;
  }
  const cells = atWork(repository.cells).length;
  if (cells > 0) {
    return `${plural(cells, "cell")} at work`;
  }
  const running = repository.changes.filter((each) => each.checks === "pending").length;
  if (running > 0) {
    return some(running, "a change's checks run", "changes' checks run");
  }
  return repository.trees.length === 0 ? "written this week" : sizeOf(repository);
}

/** What a repository's row says after its name: what asks, apart, then the rest. */
interface Phrase {
  /** What asks of the reader, drawn in the colour of what fails; empty when nothing does. */
  readonly asks: string;
  /** What follows it, or stands alone: what happened, how big it is, that upkeep is due. */
  readonly rest: string;
}

/** The one phrase of `repository`'s row, `active` or at rest. */
function phraseOf(repository: Repository, active: boolean): Phrase {
  const weight = weightOfAll(repository.checkouts.map((each) => each.weight));
  if (!active) {
    return {
      asks: "",
      rest: [sizeOf(repository), weighedBriefly(weight)].filter(Boolean).join(", "),
    };
  }
  const asks = asksOf(repository).join(", ");
  const due = weight?.due === true ? "upkeep due" : "";
  const first = asks === "" ? happenedOf(repository) : "";
  return { asks, rest: [first, due].filter(Boolean).join(", ") };
}

/**
 * Whether `repository` is active at `now`: a tree of it, or it where none was cut, was written
 * today or this week; a change of it asks or its checks run; or a cell is at work in it.
 */
function isActive(repository: Repository, now: number): boolean {
  const { today, week } = repository.seasons;
  const written =
    repository.trees.length === 0
      ? ["today", "week"].includes(seasonOf(true, repository.writtenAt, now))
      : today + week > 0;
  return (
    written ||
    asksOf(repository).length > 0 ||
    repository.changes.some((each) => each.checks === "pending") ||
    atWork(repository.cells).length > 0
  );
}

/** The grove as the outline lists it: the active in their places, then those at rest. */
interface Listed {
  readonly active: readonly Repository[];
  readonly resting: readonly Repository[];
  /** When the newest of those at rest was written, where any says. */
  readonly restedAt: number | undefined;
}

/** `grove`'s repositories as the outline lists them at `now`, each keeping its place. */
function listedOf(grove: Grove, now: number): Listed {
  const active = grove.repositories.filter((each) => isActive(each, now));
  const resting = grove.repositories.filter((each) => !isActive(each, now));
  const written = resting
    .map((each) => each.writtenAt)
    .filter((each): each is number => each !== undefined);
  return { active, resting, restedAt: written.length === 0 ? undefined : Math.max(...written) };
}

/** The repositories of `grove` whose owner and name hold `query`, in their places. */
function foundIn(grove: Grove, query: string): readonly Repository[] {
  const words = query.trim().toLowerCase();
  return grove.repositories.filter((each) =>
    `${each.owner ?? ""}/${each.name}`.toLowerCase().includes(words),
  );
}

export {
  AT_REST,
  asksOf,
  foundIn,
  idOf,
  isActive,
  type Listed,
  listedOf,
  partsOf,
  type Phrase,
  phraseOf,
  sizeOf,
};

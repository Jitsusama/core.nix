// Each cell of a reading as the page holds it, read off its record once: its
// name, how it stands, what it asks or does, where it runs and works, and
// what it has used. A record is untyped JSON from the node, so each field is
// taken only when it is what it should be. A receptor is a cell of the
// realm's edge, where mail, calls or the calendar come in: it stands as at
// work while it reads and as waiting while it listens, and says what it
// heard in place of what a turn does.

import { type Fields, isObject, number, object, text } from "../../local-sites/kit/records.ts";
import { oneCopyEach } from "./lineage.ts";
import type { Now } from "./model.ts";
import { branchOf, nameOf, wholeRepositoryOf } from "./names.ts";
import { type Answers, type Cell, plural, type Standing, type Usage } from "./words.ts";

/** How the node says a cell stands, as the page's own word for it. */
const STANDING_OF: Readonly<Record<string, Standing>> = {
  "needs-you": "asks",
  stuck: "stuck",
  moving: "moving",
  quiet: "quiet",
  dormant: "dormant",
  unreachable: "unreached",
};

/**
 * How many choices of a want the map offers, one for each digit's key.
 * A want that offers more is answered in the launcher: half its choices
 * would read as all of them.
 */
const CHOICES = 9;

/**
 * What the cell `record` is of is answered by, where it says: its want
 * and every choice by its value, each read only when it is what it should
 * be, so a record that says one choice the page can't read offers none.
 */
function answersOf(record: Fields): Answers | undefined {
  const want = text(record, "want");
  const said = record["choices"];
  if (want === undefined || !Array.isArray(said) || said.length > CHOICES) {
    return undefined;
  }
  const choices = said.flatMap((each) => {
    const value = isObject(each) ? text(each, "value") : undefined;
    return value === undefined || !isObject(each)
      ? []
      : [{ value, label: text(each, "label") ?? value }];
  });
  if (choices.length === 0 || choices.length < said.length) {
    return undefined;
  }
  const raised = number(record, "raised");
  const counted = raised !== undefined && Number.isSafeInteger(raised) && raised > 0;
  const more = text(record, "asked") !== undefined;
  return { want, raised: counted ? raised : null, choices, more };
}

/** Pi's own window title, which names the program and the folder, never the work. */
const PI_WINDOW = "\u03c0 - ";

/** What the node calls a cell that said nothing of itself. */
const UNNAMED = "unnamed session";

/** What a receptor heard, in the node's own counts: how much came in this hour and today. */
function heardWords(counts: Fields): string {
  const [hour, today] = [number(counts, "hour") ?? 0, number(counts, "today") ?? 0];
  if (today === 0) {
    return "nothing heard today";
  }
  return hour > 0
    ? `heard ${plural(hour, "thing")} this hour, ${today} today`
    : `heard ${plural(today, "thing")} today`;
}

/** A cell's usage, each figure only where it is one. */
function usageOf(record: Fields): Usage | null {
  const said = object(record, "usage");
  if (said === undefined) {
    return null;
  }
  const context = object(said, "context");
  const used = context === undefined ? undefined : number(context, "used");
  return {
    cost_today: number(said, "cost_today") ?? null,
    turns_today: number(said, "turns_today") ?? null,
    last_turn: text(said, "last_turn") ?? null,
    context:
      context === undefined || used === undefined
        ? null
        : { used, limit: number(context, "limit") ?? null },
  };
}

/** How a cell stands: a receptor by whether it reads, a session as the node says. */
function standingOf(record: Fields, receptor: boolean): Standing {
  if (receptor) {
    return record["state"] === "reading" ? "moving" : "quiet";
  }
  const said = text(record, "standing") ?? "";
  return (Object.hasOwn(STANDING_OF, said) ? STANDING_OF[said] : undefined) ?? "quiet";
}

/** One cell's record as the page holds it, `stand` the basin's stand its machine is one of. */
function cellOf(record: Fields, address: string, stand: string | undefined): Cell {
  const receptor = record["type"] === "receptor";
  const title = text(record, "title") ?? "";
  const window = text(record, "window");
  // A cell with no window of its own whose title is pi's is named by that window.
  const windowed = window === undefined && title.startsWith(PI_WINDOW);
  const host = text(record, "machine") ?? null;
  const starter = text(record, "started_by") ?? null;
  const named = nameOf({
    window: window ?? (windowed ? title : null),
    // What it is for: its quest's title, else what it said it works on;
    // never a window's title, nor the node's stand-in for one that said nothing.
    purpose: windowed || title === UNNAMED ? null : title || null,
    machine: host,
    plan: record["plan"],
    subjects: record["subjects"],
    hypha: record["hypha"],
    quest: record["quest"],
    repo: record["repo"],
    trees: record["trees"],
    cwd: record["cwd"],
    starter,
  });
  const counts = object(record, "counts");
  const standing = standingOf(record, receptor);
  // A paused cell says so beside however it stands, and one a hold keeps stands as that alone.
  const paused = !receptor && (record["paused"] === true || record["standing"] === "paused");
  // What a cell out of reach says beside its standing: since when, and whether it had parked.
  const since = text(record, "unreachable_since") ?? null;
  const out = { since, parked: record["parked"] === true };
  const answers = standing === "asks" ? answersOf(record) : undefined;
  return {
    address,
    short: named.short,
    named: named.from,
    receptor,
    standing,
    wants: text(record, "asks") ?? null,
    doing: receptor ? heardWords(counts ?? {}) : (text(record, "doing") ?? null),
    machine: stand ?? host,
    host,
    since: text(record, "since") ?? null,
    repository: wholeRepositoryOf(record),
    branch: branchOf(record),
    cwd: text(record, "cwd") ?? null,
    usage: receptor ? null : usageOf(record),
    ...(standing === "unreached" ? { out } : {}),
    ...(paused ? { paused } : {}),
    ...(answers === undefined ? {} : { answers }),
  };
}

/**
 * The cells of `now`, each once by its address: a cell moving between
 * machines can arrive from both for a while, and is one cell.
 */
function cellsOf(now: Pick<Now, "cells" | "machines">): Cell[] {
  const standOf = new Map<string, string>();
  for (const machine of now.machines) {
    const members = machine["members"];
    for (const member of Array.isArray(members) ? members : []) {
      const name = isObject(member) ? text(member, "name") : undefined;
      const stand = text(machine, "name");
      if (name !== undefined && stand !== undefined) {
        standOf.set(name, stand);
      }
    }
  }
  return oneCopyEach(now.cells).flatMap((record) => {
    const address = text(record, "name");
    return address === undefined
      ? []
      : [cellOf(record, address, standOf.get(text(record, "machine") ?? ""))];
  });
}

export { cellsOf };

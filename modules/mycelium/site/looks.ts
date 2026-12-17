// What the map reads of his look list (the to-do daemon's `look` kind): each
// thing a session pointed him at that still waits, under the cell that did.
// The daemon says a look as its session's file, whole, and the feed passes
// it so; the map draws only its title and what it says happened, as text,
// and never where it leads, which only his launcher opens: a page that
// followed a stranger's address would be led by it. A look is read only
// whole, as the launcher reads one, and one that no longer waits, or whose
// time has passed, is left out. Its quest names the cell that asked: a
// cell's address is the last part of its quest's id.

import { type Fields, type Held, number, object, text } from "../../local-sites/kit/records.ts";
import { purposeOf } from "./forage.ts";

/** A look that waits on him: the cell that pointed him at it, and what it says. */
interface Look {
  readonly id: string;
  /** The address of the cell that asked, or nothing where its look names no quest. */
  readonly cell: string;
  readonly title: string;
  /** What it says happened, else why it matters, else nothing. */
  readonly says: string;
}

/** The only version of a look's file the map reads, as the launcher's. */
const VERSION = 1;

/** When a look says it lapses, in milliseconds since the epoch: none where it says no time. */
function lapseOf(file: Fields): number | undefined {
  const at = number(file, "expiresAt") ?? Date.parse(text(file, "expiresAt") ?? "");
  return Number.isFinite(at) ? at : undefined;
}

/** The look `record` says, where it is whole and waits at `at`: else none. */
function lookOf(record: Fields, at: number): Look | undefined {
  const file = object(record, "look");
  if (file === undefined || number(file, "v") !== VERSION || text(file, "state") !== "waiting") {
    return undefined;
  }
  const id = text(file, "id") ?? "";
  const title = purposeOf(text(file, "title"));
  const whole = id !== "" && title !== "" && text(file, "target") && text(file, "kind");
  if (!whole || (lapseOf(file) ?? Number.POSITIVE_INFINITY) <= at) {
    return undefined;
  }
  const says = purposeOf(text(file, "happened")) || purposeOf(text(file, "why"));
  const cell = (text(file, "quest") ?? "").split("-").at(-1) ?? "";
  return { id, cell, title, says };
}

/** The looks in `held` that wait at `at`, in the daemon's order; none until it is told. */
function looksOf(held: Held | undefined, at: number): Look[] {
  return (held?.all() ?? []).flatMap((record) => lookOf(record, at) ?? []);
}

export type { Look };
export { looksOf };

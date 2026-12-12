// Whether the map reaches every cell the node holds, judged from what the
// page drew of a reading beside the reading itself. Joel found cells the map
// drew wrongly after their audit was reported done, so this says each miss
// by name. Laid out by talk, a cell sits where its talk puts it, so what the
// map could get wrong is the drawing itself: a cell the node holds with no
// mark on the map, or no name to find it by; a session named by nothing but
// where it runs; a cell drawn with no line to the cell the node says made
// it; and a cell drawn talking with no one though the node ties it to a cell
// drawn.
//
// Opened with `?reach` in its address, the page writes its answer on the
// root element as `data-reach` each time it draws a reading, for the map's
// build test and `mycelium-map-check` to read. Otherwise it does nothing.

import { text } from "../../local-sites/kit/records.ts";
import { oneCopyEach } from "./lineage.ts";
import type { Now } from "./model.ts";
import type { Web } from "./web.ts";

/**
 * Why a cell fails: it has no mark on the map or no name to be found by, it
 * is a session named only by where it runs, it is drawn with no line to its
 * maker, or it is drawn talking with no one though it talks.
 */
type Why = "unreachable" | "unnamed" | "apart from its maker" | "alone though it talks";

/**
 * One cell the map misses, with whom to tell: the cell itself where it has
 * no mark, since its own record is what the page couldn't draw; for a
 * session named only by where it runs, the cell that made it, and nobody
 * where none did; and nobody for a cell drawn wrongly, since the node said
 * where it belongs and the page drew it otherwise, which no cell can mend.
 * No cell is in an orchestration on a map that draws none, so that is
 * always none; it stays in the answer for the readers that ask for it.
 */
interface Failure {
  readonly cell: string;
  readonly orchestration: null;
  readonly owner?: string;
  readonly why: Why;
}

/**
 * The map's answer for one reading. `by` is the layout that was judged,
 * by talk, since a reader that counts one layout's misses must know which
 * answered. `talk` is how many ties the reading said.
 */
interface Reach {
  readonly at: string;
  readonly by: "talk";
  readonly cells: number;
  readonly count: number;
  readonly failures: readonly Failure[];
  readonly talk: number | null;
}

/** What the page drew of a reading, of what this reads: its web, and which marks have a place. */
interface Drawing {
  readonly web: Web;
  readonly placed: ReadonlySet<string>;
}

/**
 * What a failure calls a cell with no name, as words every reader of the
 * answer takes, with the machine that listed it, where it says one.
 */
function namelessOn(machine: string | undefined): string {
  return machine ? `a cell with no name on ${machine}` : "a cell with no name";
}

/** Why the page misses the cell named `name` as it drew `drawing`; null when it doesn't. */
function missed(name: string, now: Now, { web, placed }: Drawing): Why | null {
  const mark = web.marks.get(name);
  if (mark === undefined || !placed.has(name)) {
    return "unreachable";
  }
  if (mark.cell !== null && !mark.cell.receptor && mark.cell.named === "place") {
    return "unnamed";
  }
  const maker = now.made.find((each) => each.cell === name)?.by;
  const lined = web.makings.some((each) => each.cell === name && each.by === maker);
  if (maker !== undefined && !(lined && placed.has(maker))) {
    return "apart from its maker";
  }
  // A receptor is never talked to, so a tie naming one is no talk of the web's.
  const talks = (id: string): boolean => {
    const cell = web.marks.get(id)?.cell;
    return placed.has(id) && !(cell?.receptor ?? false);
  };
  const tied = (now.ties ?? []).some(
    ({ ends, strength }) =>
      strength > 0 && ends[0] !== ends[1] && ends.includes(name) && ends.every(talks),
  );
  return tied && mark.degree === 0 ? "alone though it talks" : null;
}

/** Each cell of `now` that `drawing`, the map drawn of it, misses. */
function reachOf(now: Now, drawing: Drawing): Reach {
  // A cell moving between machines can come from both for a while; the
  // page holds it once, under its one address, so it's judged once. A
  // cell with no name is one the page drops, so it's judged here on its
  // own, and found unreachable, rather than left out by the rule that
  // lost it.
  const named = oneCopyEach(now.cells).flatMap((cell) => text(cell, "name") ?? []);
  const nameless = now.cells.filter((cell) => !text(cell, "name"));
  const failures: Failure[] = nameless.map((cell) => ({
    cell: namelessOn(text(cell, "machine")),
    orchestration: null,
    why: "unreachable",
  }));
  for (const name of named) {
    const why = missed(name, now, drawing);
    if (why === "unreachable") {
      failures.push({ cell: name, orchestration: null, owner: name, why });
    } else if (why === "unnamed") {
      const maker = now.made.find((each) => each.cell === name && each.by !== name)?.by;
      failures.push({
        cell: name,
        orchestration: null,
        ...(maker === undefined ? {} : { owner: maker }),
        why,
      });
    } else if (why !== null) {
      failures.push({ cell: name, orchestration: null, why });
    }
  }
  return {
    at: now.at,
    by: "talk",
    cells: named.length + nameless.length,
    count: failures.length,
    failures,
    talk: now.ties === null ? null : now.ties.length,
  };
}

/** Whether the page was opened to say its reach. */
function asked(search: string): boolean {
  return new URLSearchParams(search).has("reach");
}

export type { Drawing, Failure, Reach };
export { asked, reachOf };

// Where the name of the cell the keys are on stands: the one name that is
// always said. It is tried whole, then cut shorter and shorter, each with
// its line of facts under it and then without, till one stands clear of the
// web, by its mark or off it on a hair; and only where none does is it laid
// by its mark over the least of the web, cut as a name at rest is so it
// hides little. The names at rest it meets give way to it. Decided from
// what said.ts finds, apart from what the scene asks for (scene.ts).

import { brief, SAID } from "./names.ts";
import { type Among, cursorClear, givingWay, least, type Named } from "./said.ts";
import type { Naming } from "./spots.ts";

/**
 * The rooms the name the keys are on is tried in with its line of facts
 * under it, till one stands clear: no shorter than a name at rest, since
 * less over a line of facts reads as the facts' own. Without that line it
 * is tried as short as a name that must be said is cut, sooner than lie
 * over the web. And, only where none stands clear and it lies by its mark,
 * the rooms it is cut to there, till one fits the ground.
 */
const FITS = [SAID.whole, 48, 36, SAID.rest];
const BARE = [...FITS, SAID.shorter];
const SETTLES = [SAID.rest, SAID.shorter];

/** No name: what the keys' own keeps off where it must stand over one that needs him. */
const NONE: ReadonlySet<string> = new Set();

/** The keys' own name to place: whose, its words whole, and what it stands among. */
interface Fitting<Asked> {
  readonly id: string;
  readonly whole: string;
  /** The line of facts said under it, or nothing. */
  readonly sub: string;
  /**
   * What it keeps off: the marks that talk, the faint ones apart, which it
   * may lie over, the plainest lines, and its own lit ties.
   */
  readonly ground: Among;
  /** The names at rest as they stand, which give way where it meets them. */
  readonly standing: readonly Named[];
  /** Those of them that need him, which it never stands over while a place clear of them is. */
  readonly firm: ReadonlySet<string>;
  /** The name as asked for, cut to `words`. */
  readonly cut: (words: string) => Asked;
  /** That cut as a name to place, the facts `sub` under it. */
  readonly naming: (asked: Asked, sub: string) => readonly Naming[];
}

/** The keys' own name as it stands: its cut, its place, its facts, and the names that give way. */
interface Fitted<Asked> {
  readonly asked: Asked;
  readonly named: Named;
  readonly sub: string;
  readonly hidden: ReadonlySet<string>;
}

/**
 * The keys' own name over those standing: the longest cut of it that
 * stands clear of the web, by its mark or off it on a hair. It stands
 * beside the names at rest where a place by its mark does; where the only
 * one beside them is off on a hair it takes the nearest place clear of
 * the web instead, and each quiet name it meets there gives way: the keys'
 * own wins its place, but not from a cell that needs him, whose name may
 * have no other, while any cut of it has a place clear of those too. Its
 * line of facts is said under it where the two stand
 * clear together, and left out sooner than the name lie over the web.
 * Only with no cut clear is it said by its mark, over the least of the
 * web, without its facts.
 */
function ownOf<Asked>(fit: Fitting<Asked>): Fitted<Asked> | undefined {
  const { ground, standing, firm } = fit;
  const said = (asked: Asked, named: Named, sub: string): Fitted<Asked> => ({
    asked,
    named,
    sub,
    hidden: givingWay(named, standing, fit.id),
  });
  const cutsOf = (rooms: readonly number[], sub: string) =>
    rooms.flatMap((room) => {
      const asked = fit.cut(brief(fit.whole, room));
      return fit.naming(asked, sub).map((naming) => ({ asked, naming, sub }));
    });
  const bare = cutsOf(BARE, "");
  const each = fit.sub === "" ? [bare] : [cutsOf(FITS, fit.sub), bare];
  // Over none that needs him first; and sooner over one of those than over the web.
  const tries = (firm.size > 0 ? [firm, NONE] : [NONE]).flatMap((held) =>
    each.map((cuts) => [cuts, held] as const),
  );
  for (const [cuts, held] of tries) {
    // Where its shortest cut stands nowhere clear, no longer one does: a web that fills
    // its ground is asked once, not once for each cut.
    const shortest = cuts.at(-1)?.naming;
    const anywhere = shortest !== undefined && cursorClear(shortest, ground, standing, held).over;
    for (const { asked, naming, sub } of anywhere ? cuts : []) {
      const { beside, over } = cursorClear(naming, ground, standing, held);
      const taken = beside?.lead === undefined ? (beside ?? over) : over;
      if (taken !== undefined) {
        return said(asked, taken, sub);
      }
    }
  }
  for (const { asked, naming, sub } of cutsOf(SETTLES, "")) {
    const named = least(naming, ground, []);
    if (named !== undefined) {
      return said(asked, named, sub);
    }
  }
  return undefined;
}

export type { Fitted };
export { ownOf };

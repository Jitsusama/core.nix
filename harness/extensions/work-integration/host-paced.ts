/**
 * How a host's own sweep paces its takes, on a machine where no sweeper
 * outside the hosts starts.
 *
 * Two kinds of ended tree go only by a run that paces its takes: one
 * holding work, which is put aside under a ref first, and one on a
 * branch no remote holds. The sweeper outside every host is that run
 * (`scripts/pi-sweep.ts`), and it never starts on a machine with no
 * `/proc`, as a Mac has none. There those trees had no road: on 16
 * December a Mac's sweep kept 31 trees for changes nobody committed,
 * each saying it paced no removals, and 32 on branches no remote held.
 *
 * So a host's sweep paces its own, by the same rules and the same
 * reads as the sweeper outside, held closer:
 *
 * - Only where no sweeper's word stands beside the sweep's lock,
 *   whatever that sweeper loads. A word written within the week, read
 *   or not, or dated ahead, is a sweeper's: there the host's sweep is
 *   as it was.
 * - At most {@link SWEEP_NUMBERS.hostPacedTakes} tries a run at those
 *   two kinds, each tree past that kept for the next run, which judges
 *   it first, since the run is on a thread its sessions share. A
 *   removal itself runs off that thread.
 * - None of them in a run whose quests' claims couldn't all be read,
 *   which the sweeper outside refuses to run for: a quest left out
 *   claims nothing, and its trees would go as nobody's.
 * - One sweep at a time on the machine, under the sweep's own lock, and
 *   every sweep rests after any sweep. A lock another sweep took over,
 *   as after a laptop's long sleep, is asked of before each try.
 * - Another provider is told nothing of a tree's sessions, as before:
 *   what it would free on that word waits for a sweeper outside.
 *
 * A paced host also finishes removals stopped part way, ten a sweep by
 * the sweep's own rules for them, as nothing else would on such a
 * machine; and it waits its pause between its idle takes and before a
 * snapshot emptied of all but deleted files, which it took before and
 * which count against no bound.
 *
 * How a host knows no process works in a tree, with no `/proc`: each
 * such tree is asked again under its record's lock, just before it
 * goes (`takenUpAgain` in `lib/core/work/sweep.ts`). The sessions'
 * records, the mesh and the hosts' rosters are read afresh, and then
 * `busyAmong` (`lib/core/work/busy-among.ts`) reads what `lsof` lists
 * of this account's processes: each one's working folder, program and
 * open files (`lib/core/work/open-files.ts`). Where it can't know,
 * because `lsof` failed, ran past its five seconds, warned of
 * anything, left the asking process out of its listing or spelt that
 * process's own folder another way than this process does, the tree
 * stays, kept as «the machine can't say which processes hold it»,
 * which the sweep's line counts among its reasons, and the run asks
 * no more of it: every later tree stays the same way, unlisted
 * (`blindEndsBounded` in `lib/core/work/sweep-paced.ts`). Another
 * account's processes are not listed, as `/proc` shows none of theirs
 * either.
 */

import { SWEEP_NUMBERS } from "../../lib/core/work/sweep-numbers.ts";
import { sweeperWordThere } from "../../lib/core/work/sweep-rest.ts";

/** What a host's sweep is asked for where it paces its own takes. */
export interface HostPaced {
	/** Waited on between two takes the run paces. */
	betweenIdleTakes: () => Promise<void>;
	/** The most takes one run tries of those only a paced run makes. */
	pacedTakes: number;
}

/**
 * The pause and the bound for a host's sweep, or nothing where a
 * sweeper outside the hosts has said it starts on this machine: its
 * word beside the sweep's `lock`, written within the week it stands
 * or dated ahead of `now`, whether or not it reads and whatever
 * providers it names. `wait` is the pause's clock, a timer's by
 * default, which yields the thread to the host's sessions.
 */
export function hostPaced(
	lock: string,
	now: number,
	wait: (ms: number) => Promise<void> = (ms) =>
		new Promise((done) => setTimeout(done, ms)),
): HostPaced | Record<string, never> {
	// Asked of no provider: any sweeper outside that starts here paces
	// what it loads, and what it doesn't load a host takes as it did.
	if (sweeperWordThere(lock, now)) return {};
	return {
		betweenIdleTakes: () => wait(SWEEP_NUMBERS.hostPacedPauseSeconds * 1000),
		pacedTakes: SWEEP_NUMBERS.hostPacedTakes,
	};
}

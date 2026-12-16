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
 * - Only where no sweeper outside has said it starts on this machine,
 *   whatever it loads. Where one has, the host's sweep is as it was.
 * - At most {@link SWEEP_NUMBERS.hostPacedTakes} such takes a run, each
 *   tree past that kept for the next run, since the run is on a thread
 *   its sessions share. A removal itself runs off that thread.
 * - One sweep at a time on the machine, under the sweep's own lock, so
 *   two hosts never pace beside each other, and every sweep rests after
 *   any sweep.
 * - It finishes no removal another run stopped part way: those wait
 *   for a sweeper outside, as before.
 *
 * How a host knows no process works in a tree, with no `/proc`: each
 * such tree is asked again under its record's lock, just before it
 * goes (`takenUpAgain` in `lib/core/work/sweep.ts`). The sessions'
 * records, the mesh and the hosts' rosters are read afresh, and then
 * `busyAmong` (`lib/core/work/busy-among.ts`) reads what `lsof` lists
 * of this account's processes: each one's working folder, program and
 * open files (`lib/core/work/open-files.ts`). Where it can't know,
 * because `lsof` failed, ran past its five seconds, warned of
 * anything or left the asking process out of its listing, the tree
 * stays, kept as «the machine can't say which processes hold it»,
 * which the sweep's line counts among its reasons. Another account's
 * processes are not listed, as `/proc` shows none of theirs either.
 */

import { SWEEP_NUMBERS } from "../../lib/core/work/sweep-numbers.ts";
import { sweeperHereSince } from "../../lib/core/work/sweep-rest.ts";

/** What a host's sweep is asked for where it paces its own takes. */
export interface HostPaced {
	/** Waited on between two takes the run paces. */
	betweenIdleTakes: () => Promise<void>;
	/** The most such takes one run tries. */
	pacedTakes: number;
}

/**
 * The pause and the bound for a host's sweep, or nothing where a
 * sweeper outside the hosts has said it starts on this machine: its
 * word beside the sweep's `lock`, within the week it stands, whatever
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
	if (sweeperHereSince(lock, now, []) !== undefined) return {};
	return {
		betweenIdleTakes: () => wait(SWEEP_NUMBERS.hostPacedPauseSeconds * 1000),
		pacedTakes: SWEEP_NUMBERS.hostPacedTakes,
	};
}

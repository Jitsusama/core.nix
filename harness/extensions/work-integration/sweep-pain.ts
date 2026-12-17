/**
 * What a tree sweep says of itself into the machine's count of its own
 * pains (`lib/internal/pain/`): once a run, where the run failed or
 * left trees unjudged.
 *
 * A sweep that failed, or ran out of its moment before it judged, said
 * so only in its log and its runner's journal, which nobody reads until
 * a disk hurts. On 10 December one machine's sweep took 16 trees in
 * thirteen runs and left 52 ended trees unjudged, and a watcher cell
 * reading that machine's logs was all that found it. The count takes a
 * program's own line, five alike in a day are sore, and the next
 * session on the machine is then told to put the pain to the network.
 *
 * Two sentences, each sore at its own five, since they send whoever
 * takes the need to different lines of the sweep's log:
 *
 * - a run that failed, the outside runner's that would not sweep at
 *   all among them;
 * - a run that left trees unjudged: one that ended partly, a fault
 *   having kept the idle snapshots or the other providers' trees from
 *   being judged, and one that stopped judging with ended trees left,
 *   worktrees or another provider's.
 *
 * Nothing is said of a run that did what a sweep is for and took none:
 * one that rested, was turned away by another's lock, stood down for a
 * call or an armed act, before it began or part way, or kept trees by
 * rule, a host's pace among the rules. Nor of the idle trees a run
 * leaves, whose share is bounded by count on purpose. Those are every
 * machine's daily runs, and a count of them would ring on all of them.
 *
 * The sentences are fixed words, on purpose. What a run met, an
 * error's text or a path, is a stranger's to shape and never goes into
 * the count, since a session is told a pain's words in the harness's
 * voice; the sweep's log holds the rest.
 *
 * It is said in the sweep's own process, by the count's door for a
 * program inside the package, so it needs nothing of the PATH or the
 * environment a unit gives its runner, and is kept where the account
 * and realm the sweep runs as keep theirs. As root it says nothing, as
 * the count's command does not: root's files there are ones the
 * sessions can't use. It never fails a sweep and holds its end no
 * longer than {@link PAIN_SAID_WITHIN_MS}: a line that can't be kept
 * is lost, and the run ends as it did. The wait is bounded, not the
 * work: a say still going at the bound goes on behind the run, and its
 * line lands late or, where the process ends first, not at all.
 */

import type { SweepOutcome } from "../../lib/core/work/sweep.ts";
import { sayProgramPain } from "../../lib/internal/pain/said.ts";
import type { SweepEnd } from "./sweep.ts";

/** The sweep's own name in the count, as the glossary names it. */
const SWEEP = "tree-sweep";

/** What a run that failed says, of which the count keeps six words. */
const SWEEP_FAILED = "A sweep failed before its end";

/** What a run that left trees unjudged says. */
const SWEEP_LEFT_UNJUDGED = "A sweep left trees unjudged";

/** The longest a run's end waits on its line being kept. */
const PAIN_SAID_WITHIN_MS = 2000;

/** What of a run's outcome says it stopped judging with ended trees left. */
type Left = Pick<SweepOutcome, "endedLeft" | "othersLeft" | "stoodDownFor">;

/** What a run that ended so says of itself, or nothing where it is no pain. */
function painOf(end: SweepEnd, swept: Left | undefined): string | undefined {
	if (end === "failed") return SWEEP_FAILED;
	if (end === "partly") return SWEEP_LEFT_UNJUDGED;
	if (end !== "ran" || swept === undefined) return undefined;
	// The same stop, counted by share: worktrees, and other providers'.
	const left = swept.endedLeft !== undefined || swept.othersLeft !== undefined;
	// A run that stood down leaves ended trees too, and on purpose.
	return left && swept.stoodDownFor === undefined
		? SWEEP_LEFT_UNJUDGED
		: undefined;
}

/**
 * Say the pain of a run that ended `end`, with the outcome `swept`
 * where it reached one, into the machine's count, or nothing where the
 * run is no pain. Never throws, and settles within
 * {@link PAIN_SAID_WITHIN_MS} whether or not the line was kept by
 * then.
 */
export async function saySweepPain(end: SweepEnd, swept?: Left): Promise<void> {
	const said = painOf(end, swept);
	if (said === undefined || process.getuid?.() === 0) return;
	let late: NodeJS.Timeout | undefined;
	try {
		await Promise.race([
			sayProgramPain({ kind: "failed", name: SWEEP, said }),
			new Promise<void>((settle) => {
				late = setTimeout(settle, PAIN_SAID_WITHIN_MS);
			}),
		]);
	} catch {
		// The door throws nothing as it stands; were it to, the line is
		// lost and the sweep still ends as it did.
	} finally {
		clearTimeout(late);
	}
}

/**
 * How work grows with what it is given, for a test that holds work to
 * the length of its input.
 *
 * A bound in seconds on such work measures the machine as much as the
 * code: a case that took three seconds at rest took nine on a lent room
 * under load, while the fault it was written against took a quarter of
 * a minute. Here the same amount of input is timed twice in one run, as
 * many small texts and as one large one, and both are slowed alike. Work
 * that does no more than its input is long takes as long either way.
 * Work that walks the rest again from each part of it takes as many
 * times longer over the large text as that is longer than a small one.
 *
 * The time is the process's own on the processor, which a wait for a
 * processor adds nothing to, and the least of a few goes each way,
 * since whatever else the process does in a go only adds to it.
 */

/** How many goes each way, the least of which is kept. */
const GOES = 3;

/** The processor time `work` takes this process, in microseconds. */
function processorTime(work: () => void): number {
	const from = process.cpuUsage();
	work();
	const { user, system } = process.cpuUsage(from);
	return user + system;
}

/**
 * How many times longer `work` takes over one input of `large` than
 * over as much input in pieces of `small`: near one where it does no
 * more than its input is long, and near `large / small` where each
 * part of an input costs the whole of it. One go at `small` comes
 * first and is not timed, so that none is timed before the code is
 * compiled.
 */
export function timesLonger(
	work: (size: number) => void,
	small: number,
	large: number,
): number {
	work(small);
	const pieces = Math.round(large / small);
	const least = (go: () => void) =>
		Math.min(...Array.from({ length: GOES }, () => processorTime(go)));
	const inPieces = least(() => {
		for (let piece = 0; piece < pieces; piece += 1) work(small);
	});
	// A go too short to read counts as a microsecond, never as none.
	return least(() => work(large)) / Math.max(1, inPieces);
}

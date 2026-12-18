/**
 * What a call's work waits on the person for, and the job it runs on
 * as once it has moved to the background.
 *
 * A call still running after a minute becomes a job
 * (lib/jobs/hand-off.ts), and a job said only that it ran. A script's
 * call met an approval panel, the script moved to the background, and
 * its session, told nothing more than `running`, took it for hung,
 * stopped it and made the call again: the person was asked twice for
 * one thing.
 *
 * What asks the person is built far from what moves a call, and
 * often in another package, so neither can hand the other anything
 * by argument. A call that may move carries a note of its asks
 * instead, which travels with it beside its signal
 * (`call-signal.ts`, `callAsks`): each approval panel its work
 * stands at is on the note for as long as the panel stands, and so
 * is its job once it has one. The job reads the note to say what it
 * waits on, and an asking refused because the same act already
 * stands reads it to name the job the first asking is under
 * (lib/guardian/asked-already.ts).
 */

/** An approval a call's work waits on, as the panel that asks names it. */
export interface CallAsk {
	/** What the panel asks a yes for. */
	readonly title: string;
	/** The guard that asks, where one does. */
	readonly guard?: string;
}

/** The job a call's work runs on as, as its session names it. */
export interface CallJob {
	readonly id: string;
	/** What its session reads it as, e.g. `background script`. */
	readonly noun: string;
}

/** One call's note: what its work asks the person now, and its job. */
export interface CallAsks {
	/** The approvals its work waits on now, in the order asked. */
	readonly standing: CallAsk[];
	/** Its job, once the call has moved to the background. */
	job?: CallJob;
}

/**
 * What a call whose work stands at an approval panel waits on, in
 * the words its job's state is said in: each guard that asks, once,
 * and a panel no guard asks by its title. Nothing while none stands.
 */
export function waitsOnApproval(asks: CallAsks): string | undefined {
	const names = new Set(
		asks.standing.map((ask) => ask.guard ?? `"${oneLine(ask.title)}"`),
	);
	if (names.size === 0) return undefined;
	return `waits on the person's approval of ${[...names].join(" and ")}`;
}

/** The longest a panel's title is said at in a job's state. */
const TITLE_CHARS = 80;

/**
 * A title on one line, with no control character, and cut to
 * {@link TITLE_CHARS}, since it can carry words a stranger wrote and
 * the state is the harness speaking, in a terminal too.
 */
export function oneLine(title: string): string {
	const line = title.replace(/[\s\p{Cc}]+/gu, " ").trim();
	return line.length <= TITLE_CHARS
		? line
		: `${line.slice(0, TITLE_CHARS - 1).trimEnd()}\u2026`;
}

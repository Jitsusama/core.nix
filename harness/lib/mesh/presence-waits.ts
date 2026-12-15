/**
 * The jobs a presence says its session waits on, as the session says
 * them and as a reader takes them (lib/jobs/waits.ts says what one
 * is).
 *
 * A job's label is its command as typed, and a presence is read by
 * every peer and node and crosses a link whole, so a label is said
 * with its credentials out of sight, on one line and no longer than a
 * step's detail, and read again on one line with only the times that
 * read as times.
 */

import { scrubSecrets } from "../internal/secrets/secrets.ts";
import { isJobWait, type JobWait } from "../jobs/waits.ts";
import { cutWhole, oneLine } from "./one-line.ts";
import { DETAIL_CHARS } from "./step.ts";

/** The most jobs a presence says its session waits on. */
const MOST_WAITS = 12;

/**
 * The jobs a session waits on as its presence says them, which every
 * peer and node reads: the first MOST_WAITS, each label with its
 * credentials put out of sight, on one line and no longer than a
 * step's detail, since a shell job's label is its command as typed.
 * Where more wait than are said, none says `laidAgain`: a reader that
 * finds it on every wait said would take the session to lose nothing,
 * and a job left unsaid may be one that holds a carry.
 */
export function waitsToSay(waits: readonly JobWait[]): readonly JobWait[] {
	const whole = waits.length <= MOST_WAITS;
	return waits.slice(0, MOST_WAITS).map(({ laidAgain, ...wait }) => ({
		...wait,
		label: cutWhole(oneLine(scrubSecrets(wait.label).text), DETAIL_CHARS),
		...(whole && laidAgain === true ? { laidAgain } : {}),
	}));
}

/**
 * The jobs a presence says it waits on, each held to a wait's shape
 * with its label on one line and only the times that read as times, or
 * nothing when none is well formed.
 */
export function waitsSaid(value: unknown): { waits?: readonly JobWait[] } {
	if (!Array.isArray(value)) return {};
	const waits = value
		.filter(isJobWait)
		.map(({ job, label, since, until, laidAgain }) => ({
			job,
			label: oneLine(label),
			...(readsAsTime(since) ? { since } : {}),
			...(readsAsTime(until) ? { until } : {}),
			...(laidAgain === true ? { laidAgain } : {}),
		}));
	return waits.length > 0 ? { waits } : {};
}

/** Whether a wait's time is one a reader can place. */
function readsAsTime(time: string | undefined): time is string {
	return time !== undefined && Number.isFinite(Date.parse(time));
}

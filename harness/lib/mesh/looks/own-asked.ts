/**
 * Asking their hosts how changes a quest's sessions proposed stand,
 * and keeping what each says beside the change (own-landed.ts):
 * GitHub in one query for each {@link MOST_PULLS_ASKED}, every other
 * host a change at a time through the review provider that claims
 * the change's URL.
 *
 * Two ask through here, so both keep one record and neither reads a
 * host its own way. A session's clock asks of the changes that are
 * due, for the count on the quest's strip
 * (extensions/mesh-workflow/peer/own-landed.ts). The seal asks of
 * every change that may be open, as its quest concludes, since it
 * holds the conclude for the person's word on them (own-open.ts).
 *
 * A host that can't be asked now leaves how its changes stood, and
 * keeps beside each why it gave no answer. Only the clock's ask
 * counts that as a try: the tries say how long the clock waits to
 * ask again, and a conclude tried over and over while a host is down
 * would otherwise put the clock's next ask an hour off.
 */

import { type Change, resolveReference } from "../../core/review/index.ts";
import {
	type Due,
	keepStands,
	keepUnanswered,
	MOST_PULLS_ASKED,
	NO_ANSWER,
	ownQueryFor,
	type Stands,
	saidStands,
	standsFrom,
	standsOf,
} from "./own-landed.ts";

/** What a host other than GitHub said of a change, or none where nothing claims it. */
export type HostedOf = (url: string) => Promise<
	| {
			readonly state: Stands["state"];
			readonly base?: string;
			readonly head?: string;
			readonly title?: string;
			readonly mergeCommit?: string;
	  }
	| undefined
>;

/** How the hosts of a quest's changes are reached. */
export interface HostAsks {
	/** Runs `gh` with `args`: what it printed, and what it said of failing. */
	readonly gh: (
		args: readonly string[],
	) => Promise<{ readonly stdout: string; readonly stderr: string }>;
	/** How a host other than GitHub is read. */
	readonly hosted: HostedOf;
	/** That an ask left unanswered is no try of the clock's, as the seal's is not. */
	readonly offTheClock?: true;
}

/**
 * A change as the host whose review provider claims its URL has it,
 * or none when no provider claims it or the host is slower than
 * `patienceMs`.
 */
export async function hostedChange(
	change: string,
	patienceMs: number,
): Promise<Change | undefined> {
	const found = resolveReference(change);
	if (!found.resolved || !found.provider.changes) return undefined;
	const fetched = found.provider.changes.fetch(found.change);
	const late = new Promise<undefined>((settle) => {
		setTimeout(() => settle(undefined), patienceMs).unref();
	});
	return Promise.race([fetched, late]);
}

/** Why an ask failed, in a line. */
function whyFailed(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** Keep that none of `changes` was answered for at the ask begun `now`. */
function noneAnswered(
	changes: readonly { readonly file: string }[],
	now: number,
	why: string,
	counted: boolean,
): void {
	for (const change of changes) {
		try {
			keepUnanswered(change, now, why, counted);
		} catch {
			// Unwritable now: asked again by whoever asks next.
		}
	}
}

/** Ask GitHub, in one query, how `pulls` stand, and keep what it says. */
async function askGitHub(
	asks: HostAsks,
	pulls: Due["pulls"],
	now: number,
): Promise<void> {
	const counted = asks.offTheClock !== true;
	let said: unknown;
	try {
		const ran = await asks.gh([
			"api",
			"graphql",
			// The query names pull requests of github.com alone, whatever
			// host gh would otherwise ask.
			"--hostname",
			"github.com",
			"-f",
			`query=${ownQueryFor(pulls.map((one) => one.pull))}`,
		]);
		// Not on its exit: one pull request GitHub can't find makes gh
		// exit 1 with the others' answers still in its data.
		if (ran.stdout.trim() === "") {
			noneAnswered(pulls, now, ran.stderr.trim() || NO_ANSWER, counted);
			return;
		}
		said = JSON.parse(ran.stdout);
	} catch (error) {
		// GitHub unreachable or its answer unreadable: asked again later.
		noneAnswered(pulls, now, whyFailed(error), counted);
		return;
	}
	const read = standsFrom(pulls.length, said, now);
	pulls.forEach((change, at) => {
		const answered = read[at];
		if (answered === undefined) return;
		try {
			if (saidStands(answered)) keepStands(change, answered);
			else keepUnanswered(change, now, answered.why, counted);
		} catch {
			// Unwritable now: asked again by whoever asks next.
		}
	});
}

/** Ask each other host, a change at a time, how `changes` stand. */
async function askElsewhere(
	asks: HostAsks,
	changes: Due["elsewhere"],
	now: number,
): Promise<void> {
	const answers = await Promise.allSettled(
		changes.map((change) => asks.hosted(change.url)),
	);
	changes.forEach((change, at) => {
		const answer = answers[at];
		try {
			if (answer?.status === "fulfilled" && answer.value !== undefined) {
				keepStands(change, standsOf(answer.value, now));
			} else {
				keepUnanswered(
					change,
					now,
					answer?.status === "rejected" ? whyFailed(answer.reason) : NO_ANSWER,
					asks.offTheClock !== true,
				);
			}
		} catch {
			// Unwritable now: asked again by whoever asks next.
		}
	});
}

/**
 * Ask the hosts of every change in `due` how it stands, at the ask
 * begun `now`, and keep what each says: how the change stands, or
 * why its host gave no answer. It never throws; a change whose
 * answer can't be kept is left as it was.
 */
export async function askHosts(
	due: Due,
	asks: HostAsks,
	now: number,
): Promise<void> {
	const queries: Due["pulls"][] = [];
	for (let at = 0; at < due.pulls.length; at += MOST_PULLS_ASKED) {
		queries.push(due.pulls.slice(at, at + MOST_PULLS_ASKED));
	}
	await Promise.all([
		...queries.map((pulls) => askGitHub(asks, pulls, now)),
		askElsewhere(asks, due.elsewhere, now),
	]);
}

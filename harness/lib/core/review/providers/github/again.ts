/**
 * Asking GitHub again where it failed rather than answered.
 *
 * A host that fails for a moment answers the next call, and until 17
 * December each session found that out by hand: a write the host broke
 * on was refused, and the session asked again, five times in two
 * minutes for one pull request. So a write that can be told to have
 * taken, or not, is asked again here, a few times and a few seconds
 * apart, and a session meets a refusal only once that is spent. The
 * refusal then says so, and how long to leave it, since a host still
 * failing after that has gone on for minutes.
 *
 * Only a failure of the host's is asked again. Its no to what was
 * asked is the answer, and is thrown as it came.
 */

import { setTimeout as sleep } from "node:timers/promises";
import { saidHostFailing } from "../../../exec/host-failing.ts";

/** How many times a write the host fails on is asked in all. */
export const HOST_ASKED_AT_MOST = 3;

/**
 * How long is left between one asking and the next: past what a host
 * that dropped one call needs, and with {@link HOST_ASKED_AT_MOST}
 * short enough that the session waits under half a minute for its
 * answer.
 */
export const HOST_AGAIN_MS = 10_000;

/** How many milliseconds make a second. */
const MS_PER_SECOND = 1000;

/** A wait of so many milliseconds. */
export type Wait = (ms: number) => Promise<void>;

/** The wait every caller but a test leaves between askings. */
export const waited: Wait = async (ms) => {
	await sleep(ms);
};

/** How a write is asked again. */
export interface Again<T> {
	/** The wait left between askings. */
	readonly wait: Wait;
	/**
	 * What the write left on the host, where it took all the same: a
	 * host can break after doing what was asked, and a second asking
	 * would then do it twice or be refused for it. Undefined where it
	 * didn't take. One that can't be read counts as not taken, since the
	 * asking after it says more than the read could.
	 */
	readonly took: () => Promise<T | undefined>;
}

/**
 * The answer to `ask`, asked again where the host failed. After each
 * failure of the host's the wait is left, and `took` is read: what it
 * finds is the answer. Otherwise the write is asked again, at most
 * {@link HOST_ASKED_AT_MOST} times in all, and past that the last
 * failure is thrown, saying how often it was asked and what to do now.
 * Anything else `ask` throws is thrown as it came, at once.
 */
export async function askedAgain<T>(
	ask: () => Promise<T>,
	{ wait, took }: Again<T>,
): Promise<T> {
	for (let asked = 1; ; asked++) {
		let said: string;
		try {
			return await ask();
		} catch (error) {
			said = error instanceof Error ? error.message : String(error);
			if (!saidHostFailing(said)) throw error;
		}
		const last = asked >= HOST_ASKED_AT_MOST;
		// The last asking is read back at once: nothing follows it for a
		// wait to be left before.
		if (!last) await wait(HOST_AGAIN_MS);
		let left: T | undefined;
		let unread = false;
		try {
			left = await took();
		} catch {
			// A host failing its writes may fail this read too: the write
			// then counts as not taken, and the refusal says it wasn't read.
			unread = true;
		}
		if (left !== undefined) return left;
		if (last) throw new Error(`${said}\n${spent(asked, unread)}`);
	}
}

/** What a refusal says once every asking is spent. */
function spent(asked: number, unread: boolean): string {
	const over = ((asked - 1) * HOST_AGAIN_MS) / MS_PER_SECOND;
	const back = unread
		? "whether it took all the same couldn't be read back"
		: "read back, it was not done";
	return `It was asked ${asked} times over ${over} s here and the host failed each time; ${back}. That once more is spent: leave five minutes before asking again.`;
}

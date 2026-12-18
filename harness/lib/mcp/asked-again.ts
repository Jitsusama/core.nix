/**
 * A tool's call asked again where a connection fault failed it and
 * asking twice is safe.
 *
 * A machine that can open no more connections for a moment fails every
 * call made in that moment, though none reached its server: the cure is
 * to ask again a little later, which each session did by hand. So a
 * call whose connection never opened is asked again whatever its tool,
 * since it was never sent. A call whose open connection was lost may
 * have run, so it is asked again only where its tool only reads, and a
 * call that may write is asked no more once it may have been sent.
 * Anything else that fails a call (a server's own answer, a time limit,
 * a stop) ends it too.
 */

import { type ConnectionFault, connectionFaultOf } from "./fault.ts";

/** The most a call is asked, the first time included. */
export const MAX_ASKS = 4;

/** The wait before the second ask, which doubles before each one after. */
const FIRST_WAIT_MS = 1000;

/** A wait of `ms` that `signal` ends early by rejecting with its reason. */
export type Pause = (ms: number, signal?: AbortSignal) => Promise<void>;

/** How a call is asked: what it may repeat, and what stops it. */
export interface Asking {
	/** Whether the call's tool is said to only read. */
	onlyReads: boolean;
	/** The call's own stop: once it fires, nothing more is asked or waited for. */
	signal?: AbortSignal;
	/** The wait between asks; a test hands one that ends at once. */
	pause?: Pause;
	/** A number from 0 up to 1 that spreads each wait; a test hands a fixed one. */
	spread?: () => number;
}

/** What became of a call: its answer, or the failure that ended it. */
export type Asked<T> =
	| { answered: true; answer: T }
	| {
			answered: false;
			/** The last failure, or the stop's reason where the call was stopped. */
			failure: unknown;
			/** The connection fault that failure names, where it names one. */
			fault?: ConnectionFault;
			/** How many times the call was made. */
			asked: number;
	  };

/** A wait of `ms`, ended at once by `signal` with its reason. */
const timedPause: Pause = (ms, signal) =>
	new Promise((resolve, reject) => {
		if (signal?.aborted) {
			reject(signal.reason);
			return;
		}
		const stopped = () => {
			clearTimeout(timer);
			reject(signal?.reason);
		};
		const timer = setTimeout(() => {
			signal?.removeEventListener("abort", stopped);
			resolve();
		}, ms);
		signal?.addEventListener("abort", stopped, { once: true });
	});

/**
 * The wait before the ask after `asked` of them: double the one before,
 * and between half of that and the whole by `spread`, so sessions that
 * failed in the same moment don't all ask again in the same one.
 */
function waitAfter(asked: number, spread: number): number {
	const whole = FIRST_WAIT_MS * 2 ** (asked - 1);
	return Math.round(whole * (0.5 + spread / 2));
}

/** Whether a call `fault` failed may be made again without running twice. */
function safeAgain(fault: ConnectionFault, onlyReads: boolean): boolean {
	return fault.sent === "never" || onlyReads;
}

/**
 * Make a call with `ask` and, where a connection fault fails it and
 * asking twice is safe, make it again: at most `MAX_ASKS` times, after a
 * wait that grows. A stop ends it at once, mid-wait too, and is its
 * failure then, whatever fault the last ask ended on: a stopped call is
 * told it was stopped, not to ask again. Never throws: a failure is the
 * outcome.
 */
export async function askedAgain<T>(
	ask: () => Promise<T>,
	how: Asking,
): Promise<Asked<T>> {
	const pause = how.pause ?? timedPause;
	const spread = how.spread ?? Math.random;
	for (let asked = 1; ; asked++) {
		try {
			return { answered: true, answer: await ask() };
		} catch (failure) {
			const fault = connectionFaultOf(failure);
			if (fault !== undefined && how.signal?.aborted === true) {
				return { answered: false, failure: how.signal.reason, asked };
			}
			const again =
				fault !== undefined &&
				safeAgain(fault, how.onlyReads) &&
				asked < MAX_ASKS;
			if (!again) return { answered: false, failure, fault, asked };
			try {
				await pause(waitAfter(asked, spread()), how.signal);
			} catch (stopped) {
				return { answered: false, failure: stopped, asked };
			}
		}
	}
}

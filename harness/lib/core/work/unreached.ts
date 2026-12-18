/**
 * A push the remote's host never took up, tried again.
 *
 * A host may turn a connection down before a word is said on it, or
 * answer the push's first ask with a status of its own breaking. Git
 * then ends at once, having sent nothing, and says only that it could
 * not reach the remote. On 18 December 2026 a host's older front
 * turned down about half the new connections from an address some
 * sixty machines left by, and answered others 503, while its status
 * page read all operational: one push was refused twice and went on
 * its fourth asking, and five were refused in two sessions within
 * four minutes. Each was a whole push asked again by hand, with
 * nothing saying that the same push a second later could go.
 *
 * So a push git says was never taken up is made again as it was made
 * first, a few times and spaced (`publish.ts`). The answer says how
 * many times the host turned it away before it went, and one turned
 * away every time says what that means: nothing reached the remote,
 * and neither the branch nor the sign-in is at fault.
 *
 * Only git's own words of a push that sent nothing are read: a
 * connection the host refused, over https or ssh, and a first ask
 * answered 502, 503 or 504. A connection that timed out is left as it
 * ended, since each try of one may cost minutes. So is a push that
 * broke once its commits were on their way, which git says as an RPC
 * that failed: the remote may hold them all the same.
 */

import type { ExecResult } from "../exec/index.ts";

/** What git says of a connection its host refused, over https and over ssh. */
const TURNED_DOWN =
	/Failed to connect to \S+ port \d+(?: after \d+ ms)?: (?:Could not connect to server|Couldn't connect to server|Connection refused)|ssh: connect to host \S+ port \d+: Connection refused/;

/** What git says of a first ask the host answered with its own breaking. */
const HOST_BROKE =
	/^fatal: unable to access '[^']*': The requested URL returned error: 50[234]\b/m;

/** What git says of a push that broke with its commits on their way. */
const SENDING_BROKE = "RPC failed";

/**
 * Whether a push ended with its remote's host never having taken it
 * up: the connection refused, or the first ask answered 502, 503 or
 * 504, and nothing sent.
 */
export function unreached(result: ExecResult): boolean {
	const said = `${result.stderr}\n${result.stdout}`;
	return (
		result.code !== 0 &&
		!said.includes(SENDING_BROKE) &&
		(TURNED_DOWN.test(said) || HOST_BROKE.test(said))
	);
}

/** How long the second try of an unreached push waits. */
const FIRST_WAIT_MS = 1000;

/**
 * How many more tries an unreached push gets, each waiting twice as
 * long as the one before: five tries in all, over fifteen seconds. A
 * host that turns away half of what comes takes one of five 31 times
 * in 32.
 */
const FURTHER_TRIES = 4;

/** How long each further try waits, in milliseconds, in order. */
const WAITS: readonly number[] = Array.from(
	{ length: FURTHER_TRIES },
	(_, nth) => FIRST_WAIT_MS * 2 ** nth,
);

/** Waits `ms` before a further try. */
export type Waits = (ms: number) => Promise<void>;

/** Waits by the clock. */
const byTheClock: Waits = (ms) =>
	new Promise<void>((resolve) => setTimeout(resolve, ms));

/** How a push ended once its host took it up, or never did. */
export interface Reached {
	/** How the last try ended. */
	readonly result: ExecResult;
	/** How many tries the host never took up. */
	readonly turnedAway: number;
	/** What it means that every try was turned away; nothing where one was taken up. */
	readonly means?: string;
}

/**
 * Makes `push`, and makes it again after one, two, four and eight
 * seconds for as long as its host never takes it up.
 * A try that ends any other way, well or badly, is the last.
 */
export async function reaching(
	push: () => Promise<ExecResult>,
	waits: Waits = byTheClock,
): Promise<Reached> {
	let result = await push();
	let turnedAway = 0;
	for (const ms of WAITS) {
		if (!unreached(result)) return { result, turnedAway };
		turnedAway += 1;
		await waits(ms);
		result = await push();
	}
	if (!unreached(result)) return { result, turnedAway };
	turnedAway += 1;
	const seconds = WAITS.reduce((sum, ms) => sum + ms, 0) / 1000;
	return {
		result,
		turnedAway,
		means: `The remote's host never took the push up: it turned away each of ${turnedAway} tries over ${seconds} seconds, by refusing the connection or answering that it was failing, before anything was sent. Nothing reached the remote, and neither the branch nor the sign-in is at fault. A host may turn away a share of what comes from an address many machines leave by, so the same push may go a little later. Git said last:`,
	};
}

/**
 * What an answer says of a push that went once its host had turned
 * `turnedAway` tries away.
 */
export function reachedLate(turnedAway: number): string {
	return `at try ${turnedAway + 1}: the remote's host turned the ${turnedAway === 1 ? "first" : `first ${turnedAway}`} away before anything was sent`;
}

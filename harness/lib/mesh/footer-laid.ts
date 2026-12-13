/**
 * Whether a session's windows draw its line, said only once its own
 * node is read to hold a footer that says so.
 *
 * A footer says who draws the line: pi, or the windows that frame
 * the session. Pi's status line stands its own line down on the word
 * that such a footer was laid. A footer handed to the session's
 * presence is not yet one a window can read: its node may be slow to
 * take it, may drop it, or may be another node than a moment ago.
 * Stood down on the hand-off alone, the session then has no line
 * anywhere.
 *
 * So the word is said by what the node holds. A footer that says pi
 * draws is told at once, since pi drawing its own line needs no
 * window. One that says the windows draw is told only once the
 * session's cell at its node is read to hold it: the cell is read
 * every {@link TONE_READ_EVERY_MS}, {@link TONE_READS} times at the
 * most, and a node that never shows it in {@link TONE_WAITS} such
 * waits is read no more until another stands there. Once told, a
 * look, made each minute, reads the cell once: where it holds no
 * such footer, or another node stands behind the socket, the word is
 * taken back and pi draws. A read nobody answers changes nothing,
 * and with no socket nothing is read and pi draws.
 *
 * Known wrong, each held by no cure here:
 *
 * - Pi and a window both draw the line from the node's taking of the
 *   footer until the read that shows it, half a second and a read at
 *   the most on a node within its pace, and for good on a node that
 *   never showed it within its waits.
 * - A node that loses the footer after it was told leaves the
 *   session with no line until the next look, a minute at the most.
 * - The read is of this machine's node alone: what a window on
 *   another machine holds of the footer is not read here.
 */

import { isRecord } from "../internal/record.ts";
import {
	cellLineAt,
	ownFooterFrom,
	TONE_READ_EVERY_MS,
	TONE_READS,
	TONE_WAITS,
} from "./footer-tone.ts";

/**
 * Whether a node's answer `line` says `session`'s cell holds a footer
 * that has its windows draw the line; nothing where it is no answer
 * that lists records. A cell with no footer, or one that says pi
 * draws, has pi draw.
 */
export function windowsDrawFrom(
	line: string,
	addresses: readonly string[],
	session: string,
): boolean | undefined {
	const footer = ownFooterFrom(line, addresses, session);
	if (footer === undefined) return undefined;
	return isRecord(footer) && footer.drawn === false;
}

/** Whether the node serving `socket` holds, for `session`, a footer that has its windows draw the line. */
export async function windowsDrawAt(
	socket: string | undefined,
	addresses: readonly string[],
	session: string,
): Promise<boolean | undefined> {
	const line = await cellLineAt(socket, addresses);
	return line === undefined
		? undefined
		: windowsDrawFrom(line, addresses, session);
}

/** What a watcher reads by, waits with and tells through. */
export interface LaidWatching {
	/** Whether the session's cell holds a footer that has its windows draw; nothing where none answers. */
	read(): Promise<boolean | undefined>;
	/** Which node stands behind the socket now. */
	node(): string | undefined;
	/** Runs `run` once `afterMs` have passed; the answer takes that back. */
	later(afterMs: number, run: () => void): () => void;
	/** Say whether pi draws the session's line. */
	tell(drawn: boolean): void;
}

/** What tells who draws a session's line by what its node holds. */
export interface LaidWatcher {
	/** A footer was handed to the session's presence, saying `drawn`. */
	said(drawn: boolean): void;
	/** See whether the node still holds what was told of it. */
	look(): void;
	/** Read and tell nothing more. */
	stop(): void;
}

/** A watcher for one session, which reads and tells through `at`. */
export function laidWatcher(at: LaidWatching): LaidWatcher {
	/** What the footer last handed over says; nothing before the first. */
	let wanted: boolean | undefined;
	/** What was last told; nothing before the first. */
	let told: boolean | undefined;
	let stopped = false;
	/** Whether a wait for the cell to show the footer is under way. */
	let waiting = false;
	/** Counts the reads begun anew, so one answered late is told from what stands. */
	let begun = 0;
	let cancel: (() => void) | undefined;
	/** The node read, and how many waits ended there with nothing shown. */
	let watched: string | undefined;
	let misses = 0;

	const tell = (drawn: boolean) => {
		if (drawn === told) return;
		told = drawn;
		at.tell(drawn);
	};
	/** Take the word back, where it was that the windows draw. */
	const back = () => {
		if (told === false) tell(true);
	};
	const halt = () => {
		cancel?.();
		cancel = undefined;
		begun += 1;
		waiting = false;
	};

	/** Read the cell until it shows the footer, `left` times at the most. */
	const readOn = (mine: number, left: number): void => {
		const heed = (windows: boolean | undefined) => {
			if (stopped || mine !== begun) return;
			if (at.node() !== watched) waiting = false;
			else if (windows === true) {
				waiting = false;
				misses = 0;
				tell(false);
			} else if (left <= 1) {
				waiting = false;
				misses += 1;
			} else {
				cancel = at.later(TONE_READ_EVERY_MS, () => readOn(mine, left - 1));
			}
		};
		at.read().then(heed, () => heed(undefined));
	};

	/** Begin a wait at the node that stands, where one is left to it. */
	const watch = () => {
		const node = at.node();
		if (node !== watched) {
			halt();
			back();
			watched = node;
			misses = 0;
		}
		if (node === undefined || waiting || misses >= TONE_WAITS) return;
		waiting = true;
		begun += 1;
		readOn(begun, TONE_READS);
	};

	return {
		said(drawn) {
			if (stopped) return;
			wanted = drawn;
			if (drawn) {
				halt();
				tell(true);
			} else if (told !== false || at.node() !== watched) watch();
		},
		look() {
			if (stopped || wanted !== false) return;
			if (told !== false || at.node() !== watched) {
				watch();
				return;
			}
			begun += 1;
			const mine = begun;
			const heed = (windows: boolean | undefined) => {
				if (!stopped && mine === begun && windows === false) back();
			};
			at.read().then(heed, () => heed(undefined));
		},
		stop() {
			stopped = true;
			cancel?.();
			cancel = undefined;
		},
	};
}

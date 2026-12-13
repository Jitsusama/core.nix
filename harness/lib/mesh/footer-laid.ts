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
 * waits is read no more until another stands there. A wait that no
 * read answered is counted against no node, and the next begins
 * only at a look. Once told, a look, made each minute, reads the
 * cell once: where it is not read to hold such a footer, a read
 * nobody answers among them, or another node stands behind the
 * socket, the word is taken back and pi draws, and the next look
 * waits on the cell again. With no socket nothing is read and pi
 * draws. The footer a try of tones says (footer-tone.ts) is taken
 * as one that has pi draw, since a node from before tones drops it
 * and no window then has a line. A cell's footer counts only in the
 * shape a window reads one by (presence-footer.ts).
 *
 * Known wrong, each held by no cure here:
 *
 * - Pi and a window both draw the line from the node's taking of the
 *   footer until the read that shows it, half a second and a read at
 *   the most on a node within its pace, and for good on a node that
 *   never showed it within its waits.
 * - A node that loses the footer after it was told, or answers no
 *   more, leaves the session with no line until the next look, a
 *   minute at the most.
 * - A wait reads over two and a half seconds, and a node may take
 *   a footer in three: one that slow shows it only to the next
 *   wait, begun as the footer is next said or at the next look,
 *   and both lines are drawn until then.
 * - Pi's line comes back, and goes again, around each try of its
 *   tones: once for a node a process meets that takes them, and at
 *   each load of a session whose footer warns on one that doesn't.
 * - The read is of this machine's node alone: what a window on
 *   another machine holds of the footer is not read here.
 */

import {
	cellLineAt,
	ownFooterFrom,
	TONE_READ_EVERY_MS,
	TONE_READS,
	TONE_WAITS,
} from "./footer-tone.ts";
import { footerSaid } from "./presence-footer.ts";

/**
 * Whether a node's answer `line` says `session`'s cell holds a footer
 * that has its windows draw the line; nothing where it is no answer
 * that lists records. A cell with no footer, one that says pi draws,
 * or one no window would read has pi draw.
 */
export function windowsDrawFrom(
	line: string,
	addresses: readonly string[],
	session: string,
): boolean | undefined {
	const footer = ownFooterFrom(line, addresses, session);
	if (footer === undefined) return undefined;
	return footerSaid(footer).footer?.drawn === false;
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
	/** A footer was handed to the session's presence, saying `drawn`; what was told is told again where it stands. */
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
	/** Whether the last wait ended with no read answered: no wait begins then but at a look. */
	let unheard = false;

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

	/** Read the cell until it shows the footer, `left` times at the most; `heard` says a read of this wait was answered. */
	const readOn = (mine: number, left: number, heard: boolean): void => {
		const heed = (windows: boolean | undefined) => {
			if (stopped || mine !== begun) return;
			const answered = heard || windows !== undefined;
			if (at.node() !== watched) waiting = false;
			else if (windows === true) {
				waiting = false;
				misses = 0;
				tell(false);
			} else if (left <= 1) {
				waiting = false;
				if (answered) misses += 1;
				else unheard = true;
			} else {
				cancel = at.later(TONE_READ_EVERY_MS, () =>
					readOn(mine, left - 1, answered),
				);
			}
		};
		at.read().then(heed, () => heed(undefined));
	};

	/** Begin a wait at the node that stands, where one is left to it; `looking` says a look asks. */
	const watch = (looking: boolean) => {
		const node = at.node();
		if (node !== watched) {
			halt();
			back();
			watched = node;
			misses = 0;
			unheard = false;
		}
		if (looking) unheard = false;
		if (node === undefined || waiting) return;
		if (unheard || misses >= TONE_WAITS) return;
		waiting = true;
		begun += 1;
		readOn(begun, TONE_READS, false);
	};

	return {
		said(drawn) {
			if (stopped) return;
			wanted = drawn;
			if (drawn) {
				halt();
				tell(true);
			} else if (told !== false || at.node() !== watched) watch(false);
			// A status line started anew forgot the word, and hears it here.
			else at.tell(false);
		},
		look() {
			if (stopped || wanted !== false) return;
			if (told !== false || at.node() !== watched) {
				watch(true);
				return;
			}
			begun += 1;
			const mine = begun;
			// A node that answers nothing may be gone behind its socket.
			const heed = (windows: boolean | undefined) => {
				if (!stopped && mine === begun && windows !== true) back();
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

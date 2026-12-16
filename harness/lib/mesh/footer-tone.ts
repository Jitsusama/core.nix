/**
 * A tone in a session's footer, said only as a try read back from
 * its own node.
 *
 * A part of a footer may say a tone, so a window that draws the line
 * colours what warns as pi's own line does (presence-footer.ts). A
 * reader of another program takes a footer whole or not at all, and a
 * node built before tones takes a part's third key for a stray and
 * drops the footer: the session's one line then goes missing in every
 * window that draws it. No session knows which node stands behind
 * its socket, nor that tomorrow's is today's.
 *
 * So a tone is said as a try, by the ruling of the node's lead on
 * 13 December 2026. Until a try has passed the footer is said with
 * no tone. Once the session's cell at its node is read to hold that
 * plain footer, the footer is said once with its tones and the cell
 * read again: where it holds a part with a tone the try passed, and
 * tones are said from then on; where it holds no footer, or none with
 * a tone by the last read, the footer is said again without them in
 * the same pass, and no tone after. A try is made once for each node
 * a trier meets, told apart by when its socket was made, never on a
 * clock, and none at the node another trier of its process last
 * passed at ({@link tonePasses}): a host is one process for every
 * session it holds, and a try has pi draw its line again until it is
 * over (footer-laid.ts). A failure is kept by no other trier, since
 * a try may fail for slowness. With no socket there is no try and no
 * tone. A node that
 * never shows the plain footer is never tried, and after
 * {@link TONE_WAITS} waits is read no more. A read answered once
 * another node stands behind the socket is no verdict of either.
 *
 * What one failed try costs: on an older node the session's footer
 * is missing at a viewer from the node's taking of the toned footer
 * until its taking of the plain one, four seconds at the most. The
 * cell is read {@link TONE_READ_EVERY_MS} after the last read was
 * answered, an answer is waited on {@link TONE_READ_PATIENCE_MS},
 * and a node takes a change within its own pace, three seconds as
 * its lead bounds it. So a node that drops the footer at the moment
 * a read has just shown it has the plain one said within half a
 * second and half a second more, and takes it within three.
 *
 * Known wrong, each held by no cure here:
 *
 * - A trier lives as long as its session's load of this code, so an
 *   older node costs those seconds again at each start and each
 *   reload of a session whose footer warns.
 * - A node replaced by an older one while a toned footer stands is
 *   handed that footer untried. The session says its footer only
 *   when it changes, so the tones are taken back at its next look,
 *   made each minute: a minute at the most with no line.
 * - A try reads this machine's node alone. What an older node on
 *   another machine does with a toned footer passed to it is not
 *   read here.
 * - A node slower than its bound, which takes the toned footer after
 *   the last read, is taken as one that takes no tones.
 */

import { statSync } from "node:fs";
import { processGlobal } from "../internal/process/process-global.ts";
import { isRecord } from "../internal/record.ts";
import { isTone, type SaidFooter } from "../internal/session/footer.ts";
import { getAt } from "./node.ts";

/** How long after a read of the cell the next is made, in milliseconds. */
export const TONE_READ_EVERY_MS = 500;

/** How long one read of the cell is waited on, in milliseconds. */
export const TONE_READ_PATIENCE_MS = 500;

/**
 * The most reads of the cell one wait makes: three seconds of waits
 * between them, and six at the most where no read is answered.
 */
export const TONE_READS = 6;

/**
 * The most waits for the plain footer made at one node: one that
 * never shows it in that many keeps no footer, and is read no more.
 */
export const TONE_WAITS = 4;

/**
 * What a session's cell at its node holds of its footer: one with a
 * part that says a tone, one with none that does, or no footer.
 */
export type CellFooter = "toned" | "plain" | "none";

/** Whether any part of `footer` says a tone. */
export function isToned(footer: SaidFooter): boolean {
	return [...footer.left, ...footer.right].some(
		(part) => part.tone !== undefined,
	);
}

/**
 * `footer` with no part saying a tone, each part's words and rank as
 * they were, and whether its person set it by hand.
 */
export function untoned(footer: SaidFooter): SaidFooter {
	const quiet = (parts: SaidFooter["left"]) =>
		parts.map(({ tone: _tone, ...part }) => part);
	return {
		drawn: footer.drawn,
		left: quiet(footer.left),
		right: quiet(footer.right),
	};
}

/**
 * The footer `session`'s cell holds in a node's answer to a `get` of
 * the cells of `addresses`, as the node keeps it: null where the cell
 * has none or no cell is there, and nothing where the line is no
 * answer that lists records, as a refusal or a node that knows no
 * cells gives. A session answers to more than one address and its
 * cell is kept by the one it signs with, while a name it lists can
 * be one another session's cell is kept by: so its own is the record
 * that says the session's id, and no other is read.
 */
export function ownFooterFrom(
	line: string,
	addresses: readonly string[],
	session: string,
): Record<string, unknown> | null | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		// No answer this reader knows.
		return undefined;
	}
	if (!isRecord(answer) || !Array.isArray(answer.records)) return undefined;
	const keys = new Set(addresses.map((address) => `cell:${address}`));
	for (const record of answer.records) {
		if (!isRecord(record) || typeof record.key !== "string") continue;
		if (!keys.has(record.key) || record.id !== session) continue;
		return isRecord(record.footer) ? record.footer : null;
	}
	return null;
}

/** What a node's answer `line` says `session`'s footer holds of tones ({@link ownFooterFrom}). */
export function cellFooterFrom(
	line: string,
	addresses: readonly string[],
	session: string,
): CellFooter | undefined {
	const footer = ownFooterFrom(line, addresses, session);
	if (!footer) return footer === null ? "none" : undefined;
	const parts = [footer.left, footer.right].flatMap(
		(side: unknown): unknown[] => (Array.isArray(side) ? side : []),
	);
	return parts.some((part) => isRecord(part) && isTone(part.tone))
		? "toned"
		: "plain";
}

/** The answer line of the node serving `socket` to a `get` of the cells of `addresses`; nothing where none answers or no address is given. */
export async function cellLineAt(
	socket: string | undefined,
	addresses: readonly string[],
): Promise<string | undefined> {
	if (addresses.length === 0) return undefined;
	return await getAt(
		socket,
		addresses.map((address) => `cell:${address}`),
		TONE_READ_PATIENCE_MS,
	);
}

/** What the node serving `socket` says `session`'s cell, kept by one of `addresses`, holds of its footer. */
export async function cellFooterAt(
	socket: string | undefined,
	addresses: readonly string[],
	session: string,
): Promise<CellFooter | undefined> {
	const line = await cellLineAt(socket, addresses);
	return line === undefined
		? undefined
		: cellFooterFrom(line, addresses, session);
}

/**
 * Which making of the node's socket stands at `socket` now: a node
 * binds its socket anew at each start, so the file's number and the
 * time it was made tell one node from the next. The number alone
 * doesn't, since a runtime folder hands a freed one out again.
 * Nothing where no socket is there.
 */
export function socketMade(socket: string | undefined): string | undefined {
	if (socket === undefined) return undefined;
	try {
		const made = statSync(socket);
		return `${made.ino}:${made.ctimeMs}`;
	} catch {
		// No socket there now.
		return undefined;
	}
}

/** The node this process's triers last read to take tones, at the most one. */
export const tonePasses = processGlobal<Set<string>>(
	"agentic-harness.mesh.footer-tone-passes",
	() => new Set(),
);

/** What a trier says through, reads by and waits with. */
export interface ToneTrying {
	/**
	 * Say the session's footer to its presence, as given; `trying`
	 * says it is a try's, which the node may drop whole.
	 */
	say(footer: SaidFooter, trying?: true): void;
	/** What the session's cell at its node holds now; nothing where none answers. */
	read(): Promise<CellFooter | undefined>;
	/** Which node stands behind the socket now ({@link socketMade}). */
	node(): string | undefined;
	/** Runs `run` once `afterMs` have passed; the answer takes that back. */
	later(afterMs: number, run: () => void): () => void;
	/**
	 * The node a trier of this process last read to take tones, kept
	 * here by each that passes: at that node no trier tries again.
	 */
	passes?: Set<string>;
}

/** What says a session's footer with its tones only where a try passed. */
export interface ToneTrier {
	/** The footer as it stands now. */
	offer(footer: SaidFooter): void;
	/**
	 * See whether another node stands behind the socket than the one
	 * the last try was made on: its tones are then taken back in this
	 * call, and the next footer offered tries again.
	 */
	look(): void;
	/** Say and read nothing more. */
	stop(): void;
}

/** How a trier stands toward the node it last looked at. */
type Verdict = "untried" | "trying" | "passed" | "failed";

/** A trier for one session, which says through `at`. */
export function toneTrier(at: ToneTrying): ToneTrier {
	let latest: SaidFooter | undefined;
	let verdict: Verdict = "untried";
	/** The node the verdict is of, once a try began. */
	let triedOn: string | undefined;
	/** Whether a wait for the plain footer is under way. */
	let waiting = false;
	let stopped = false;
	/** Counts the waits begun, so a read answered late is told from the wait that stands. */
	let begun = 0;
	let cancel: (() => void) | undefined;
	/** The node the waits are counted at, and how many began there. */
	let waitedOn: string | undefined;
	let waits = 0;

	const stale = (mine: number) => stopped || mine !== begun;
	const sayAs = (tones: boolean) => {
		if (latest !== undefined) at.say(tones ? latest : untoned(latest));
	};
	const settle = (next: "passed" | "failed") => {
		verdict = next;
		if (next === "passed" && triedOn !== undefined) {
			at.passes?.clear();
			at.passes?.add(triedOn);
		}
		sayAs(next === "passed");
	};
	/** Take back what is under way, as before any try at this node. */
	const forget = () => {
		cancel?.();
		cancel = undefined;
		begun += 1;
		waiting = false;
		verdict = "untried";
	};

	/** Whether the node a try was made on stands there no more: its tones are then taken back. */
	const gone = (): boolean => {
		if (at.node() === triedOn) return false;
		forget();
		sayAs(false);
		return true;
	};

	/** Read the cell until it says whether the tone was taken. */
	const awaitTone = (mine: number, left: number): void => {
		const read = (cell: CellFooter | undefined) => {
			if (stale(mine) || gone()) return;
			if (cell === "toned") settle("passed");
			else if (cell === "none" || left <= 1) settle("failed");
			else {
				cancel = at.later(TONE_READ_EVERY_MS, () => awaitTone(mine, left - 1));
			}
		};
		at.read().then(read, () => read(undefined));
	};

	/** Say the footer with its tones, once, over a cell read to hold it plain. */
	const tryOn = (mine: number, node: string): void => {
		waiting = false;
		if (latest === undefined || !isToned(latest) || at.node() !== node) return;
		verdict = "trying";
		triedOn = node;
		at.say(latest, true);
		cancel = at.later(TONE_READ_EVERY_MS, () => awaitTone(mine, TONE_READS));
	};

	/** Read the cell until it holds the plain footer; the try waits on that. */
	const awaitPlain = (mine: number, node: string, left: number): void => {
		const read = (cell: CellFooter | undefined) => {
			if (stale(mine)) return;
			if (cell === "plain") tryOn(mine, node);
			else if (left <= 1) waiting = false;
			else {
				cancel = at.later(TONE_READ_EVERY_MS, () =>
					awaitPlain(mine, node, left - 1),
				);
			}
		};
		at.read().then(read, () => read(undefined));
	};

	return {
		offer(footer) {
			latest = footer;
			if (stopped) return;
			const node = at.node();
			if (verdict !== "untried" && node !== triedOn) forget();
			if (verdict === "untried" && node !== undefined && at.passes?.has(node)) {
				forget();
				verdict = "passed";
				triedOn = node;
			}
			if (verdict === "trying") return;
			sayAs(verdict === "passed");
			if (verdict !== "untried" || node === undefined) return;
			if (waiting || !isToned(footer)) return;
			if (node !== waitedOn) {
				waitedOn = node;
				waits = 0;
			}
			if (waits >= TONE_WAITS) return;
			waits += 1;
			waiting = true;
			begun += 1;
			awaitPlain(begun, node, TONE_READS);
		},
		look() {
			if (!stopped && verdict !== "untried") gone();
		},
		stop() {
			stopped = true;
			cancel?.();
			cancel = undefined;
		},
	};
}

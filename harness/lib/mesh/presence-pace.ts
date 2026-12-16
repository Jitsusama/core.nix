/**
 * The pace a session tells its presence's words at: those only a
 * person reads, on a strip or a line, which no node acts on.
 *
 * Every telling of a presence costs its node a round of each watch
 * that reads it. On 16 December 2026 one node was told a presence
 * anew 293 times in 60 s by 70 sessions, and the keys that moved
 * were `footer` 215 times, `usage` 175, `step` 114 and `stepDetail`
 * 111, against 43 of `state`: about nine tellings in ten moved only
 * words, at 18.8% of the node's processor. A node that begins no
 * judgement on such a telling still pays for hearing it, so the
 * telling itself is held, here, where it starts.
 *
 * The words are a footer's words, the usage and the step, in short
 * and in full. They are told at most once in {@link WORDS_EVERY_MS}:
 * at once where none were told in that long, and otherwise when that
 * long is up, as they then stand, so a run of changes is told as its
 * first and its last. Anything else that moves is told at once and
 * carries the words with it, so they are exact at each start and end
 * of a run, and at each job, want, pause, park and end.
 *
 * A footer is not all words. Who draws the line, each part's rank
 * and tone and which parts there are, are read back by the session
 * itself from its node within seconds (footer-laid.ts,
 * footer-tone.ts), and a part its person set by hand, as the model,
 * is looked for on the line the moment the key is pressed: both are
 * told at once.
 *
 * Known wrong: a word that moves within the pace of the last told
 * is up to {@link WORDS_EVERY_MS} late where a window draws it from
 * the node: a branch switched to, a status an extension says, the
 * meter. A telling that carries words counts as theirs, so a run
 * begun within the pace of words told says busy at once and its
 * first step that much later. A process killed while it holds words
 * never tells them.
 */

import type { SaidFooter } from "../internal/session/footer.ts";
import type { Presence } from "./presence.ts";
import type { Footer, FooterPart } from "./presence-footer.ts";

/**
 * How long after words were told the next are, in milliseconds. Half
 * a minute is the pace a step was always said at, and the age usage
 * already reached mid-run: a meter, a total and a step that old read
 * the same at a glance, and each is exact once the run ends. Shorter
 * gains little, since a working session moved its words about three
 * times a minute; longer, a row names a tool that ended a minute ago.
 */
export const WORDS_EVERY_MS = 30_000;

/** A presence as a peer says it, before the time of its telling. */
export type SaidPresence = Omit<Presence, "at">;

/** What a session's tellings are paced by. */
export interface WordsPace {
	/**
	 * How long `said` waits before it is told, in milliseconds: none
	 * where it moves more than words from what was last told, or no
	 * words were told in {@link WORDS_EVERY_MS}.
	 */
	waits(said: SaidPresence): number;
	/** Take `said` as told now. */
	told(said: SaidPresence): void;
}

/** The ranks of the parts of `footer` that say their person set them by hand. */
export function ranksByHand(footer: SaidFooter): ReadonlySet<number> {
	return new Set(
		[...footer.left, ...footer.right]
			.filter((part) => part.byHand === true)
			.map((part) => part.rank),
	);
}

/** A part of a footer as a node or its session acts on it: its words only where set by hand. */
function partActedOn(byHand: ReadonlySet<number>) {
	return ({ text, rank, tone }: FooterPart) => ({
		rank,
		...(tone ? { tone } : {}),
		...(byHand.has(rank) ? { text } : {}),
	});
}

/** `said` with its words taken out: what is told at once when it moves. */
function actedOn(said: SaidPresence, byHand: ReadonlySet<number>): string {
	const {
		footer,
		usage: _usage,
		step: _step,
		stepDetail: _stepDetail,
		...rest
	} = said;
	const part = partActedOn(byHand);
	const shape = (one: Footer) => ({
		drawn: one.drawn,
		left: one.left.map(part),
		right: one.right.map(part),
	});
	return JSON.stringify({
		...rest,
		...(footer ? { footer: shape(footer) } : {}),
	});
}

/** The words of `said`, as one text to tell a change by. */
function wordsOf({
	footer,
	usage,
	step,
	stepDetail,
}: Pick<SaidPresence, "footer" | "usage" | "step" | "stepDetail">): string {
	return JSON.stringify({ footer, usage, step, stepDetail });
}

/**
 * A pace for one session's tellings, on the clock `now` reads.
 * `byHand` answers the ranks of its footer's parts that its person
 * sets by hand, as whoever says the footer marked them.
 */
export function wordsPace(
	now: () => number,
	byHand: () => ReadonlySet<number>,
): WordsPace {
	let acted: string | undefined;
	// A session that has said no words holds none, so its first go at once.
	let words = wordsOf({});
	let wordsAt = Number.NEGATIVE_INFINITY;
	return {
		waits(said) {
			if (actedOn(said, byHand()) !== acted) return 0;
			const since = now() - wordsAt;
			// A clock set back reads as a time before any telling.
			return since < 0 ? 0 : Math.max(0, WORDS_EVERY_MS - since);
		},
		told(said) {
			acted = actedOn(said, byHand());
			const next = wordsOf(said);
			if (next === words) return;
			words = next;
			wordsAt = now();
		},
	};
}

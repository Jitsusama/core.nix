/**
 * Wants: what a peer is waiting on its person for, said in its presence
 * so others, and the desktop, can see it.
 *
 * A peer that has asked Joel something, is held at an approval, or has
 * ended an unattended run blocked is stopped until he answers, and
 * nothing else on the machine could tell: its presence said only that
 * it was idle. A want says what it waits on, since when, and in one
 * line what it said, so a peer does not wait on one that is itself
 * waiting, and the launcher can mark it for him. Skynet's register asks
 * the harness to say when a session is "waiting on a human" (R-5.6-1).
 *
 * A peer can want more than one thing at once (a question asked while
 * an approval is held), so each kind stands until it is settled, and
 * presence shows the one standing longest, which is the one he has
 * kept waiting most.
 *
 * The session says each want as it starts and ends, over the bus (see
 * lib/internal/session/wants.ts); this is the same want as presence
 * keeps it, in the same kinds and on the same one line.
 */

import { firstSinceOf } from "../internal/session/first-since.ts";
import { panelFrom, type SaidPanel } from "../internal/session/said-panel.ts";
import { partsOf, type WantParts } from "../internal/session/want-parts.ts";
import {
	ASKED_CHARS,
	askFrom,
	oneLine,
	onlyShows,
	type WantAsk,
	type WantKind,
	wantId,
	wholeAsk,
} from "../internal/session/wants.ts";

export type { WantAsk, WantKind, WantParts };
export { wantId };

/** What a peer can be waiting on its person for. */
export const WANT_KINDS: readonly WantKind[] = [
	"question",
	"approval",
	"blocked",
	"secret-ask",
];

/** One thing a peer is waiting on its person for. */
export interface Want {
	/**
	 * Which want this is, the same however its words change: a count of
	 * calls held or the latest of them changes what it says, and the
	 * launcher keyed its notice by the words, so each change posted the
	 * notice and its sound again. Its kind and when it began, which a
	 * want keeps until it ends.
	 */
	readonly id: string;
	readonly kind: WantKind;
	/** When it began waiting, as an ISO time. */
	readonly since: string;
	/** What it asked or said, in one short line. */
	readonly said: string;
	/**
	 * The whole of what it asked, its paragraphs kept and bounded, where
	 * that says more than `said`: a run ending on several questions said
	 * only the last in its line. Absent from older harnesses.
	 */
	readonly asked?: string;
	/**
	 * The choices an ask offers, so the launcher can answer it in place
	 * by writing the answer to the session's steer folder (see steer.ts).
	 */
	readonly ask?: WantAsk;
	/**
	 * The panel it waits on, whole, where its session's pi draws
	 * nothing: its title and every line of its content, for a window
	 * that reads the session from its node to draw over the choices
	 * (lib/internal/session/said-panel.ts). Absent from a session with
	 * a screen of pi's, and from older harnesses.
	 */
	readonly panel?: SaidPanel;
	/**
	 * Set where it is a call held while the person is away, which waits
	 * for them to be back, rather than an approval open at a screen.
	 * Absent from older harnesses, whose held calls read as any approval.
	 */
	readonly held?: true;
	/**
	 * Set where it is a reply that answered a line of the person's which
	 * no window showed them, which asks only to be read, rather than a
	 * question waiting on their answer. Absent from older harnesses,
	 * whose answers read as any question, their line opening "Answered
	 * you:".
	 */
	readonly answer?: true;
	/**
	 * Set where the panel this want stood for went unanswered and was
	 * taken back: it marks the session and asks nothing new, so a
	 * reader lists its session as wanting the person and rings nothing
	 * for it. It bears the start the panel's ask was said under and no
	 * count, and is read only of an approval that offers no ask: one
	 * that offers a choice is the ask it is, whatever it says of
	 * itself. Absent from older harnesses, whose mark reads as any
	 * approval.
	 */
	readonly unanswered?: true;
	/**
	 * When its ask first stood, as an ISO time earlier than `since`,
	 * where the person's words ended it and it was asked again: `since`
	 * is then that asking's start, by which the want is known, and this
	 * is how long the ask has waited in all. A reader says of such a
	 * want that it asks again. Absent where it never stood before, and
	 * from older harnesses.
	 */
	readonly firstSince?: string;
	/**
	 * What makes the ask whole, each part one line: what led to it, the
	 * options, the one its session would choose and what it holds up,
	 * each there only where the reply said it under its mark. Absent
	 * where it said none, and from older harnesses; a reader shows what
	 * is there and guesses nothing from `asked`.
	 */
	readonly parts?: WantParts;
	/**
	 * When a line of the person's came for its ask, as an ISO time,
	 * where no reply has settled the ask since: a reader shows it as
	 * answered then, never as waiting on them, and rings nothing for
	 * the mark. It leaves only as the want ends; a reply that asks
	 * the same again raises a want anew, which says `firstSince`.
	 * Absent on a want nobody wrote to, and from older harnesses.
	 */
	readonly writtenTo?: string;
	/**
	 * When what of the person's reached its session came, where this
	 * ask took the place of one that stood through it: a reader says
	 * on its row that it changed. Absent on any other ask.
	 */
	readonly changedAfterPersonsWord?: string;
	/**
	 * Set where its session was started as a rehearsal, as that
	 * session's node said (lib/internal/session/rehearsal.ts): a
	 * rehearsal's want, which the person's machine keeps off every
	 * list, bell and count of theirs. Read only of a question and a
	 * blocked run, and only as `true`: an approval or a secret's ask
	 * that says it is the want it is, shown as any other. Absent from
	 * every other session's wants, and from older harnesses. It is its
	 * session's own word, written by that session: a reader keeps a
	 * want off the person's lists only where its own node says that
	 * session's start was a rehearsal too, and shows it as any want
	 * where the two disagree.
	 */
	readonly rehearsal?: true;
}

/** `value` as an ISO time, or nothing where it reads as none. */
function timeOf(value: unknown): string | undefined {
	const at = typeof value === "string" ? Date.parse(value) : Number.NaN;
	return Number.isFinite(at) ? new Date(at).toISOString() : undefined;
}

/**
 * Whether a want is said in presence for the person to see: every
 * want but a secret ask, whoever stewards its quest. Until
 * 10 December a session with a steward or an orchestrator above it kept
 * the question its run ends on for that cell, which passed on what it
 * chose to, so the person heard a session only through another; they
 * asked that each speak for itself. A secret ask sent home is never
 * theirs to see as a want: their own machine answers it, and what
 * they see is the ask it files there, so showing the want too would
 * ask them twice.
 */
export function wantsThePerson(kind: WantKind): boolean {
	return kind !== "secret-ask";
}

/** A want read from outside, or nothing when it is not one. */
export function wantFrom(value: unknown): Want | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const one = value as Record<string, unknown>;
	if (!isWantKind(one.kind) || typeof one.said !== "string") return undefined;
	const since =
		typeof one.since === "string" ? Date.parse(one.since) : Number.NaN;
	if (!Number.isFinite(since)) return undefined;
	const began = new Date(since).toISOString();
	const ask = askFrom(one.ask);
	const said = oneLine(one.said);
	// A writer holds its ask to ASKED_CHARS, so one past it is no harness's
	// and is not read, rather than folded whole on every census.
	const asked =
		typeof one.asked === "string" && one.asked.length <= ASKED_CHARS
			? wholeAsk(one.asked, said)
			: undefined;
	const firstSince = firstSinceOf(one.firstSince, began);
	const panel = panelFrom(one.panel);
	// A panel said and not read leaves its choices nothing to answer: no
	// screen shows it, so they would be offered beside what nobody drew.
	// A record that names none says null, as it says every word it lacks.
	const unread = (one.panel ?? undefined) !== undefined && panel === undefined;
	const parts = partsOf(one.parts);
	// A question and a block each stand through a line written to it.
	const stands = one.kind === "question" || one.kind === "blocked";
	const writtenTo = stands ? timeOf(one.writtenTo) : undefined;
	const changed =
		one.kind === "question" ? timeOf(one.changedAfterPersonsWord) : undefined;
	// A panel's mark offers nothing: beside an ask the word is not read.
	const unanswered =
		one.kind === "approval" && ask === undefined && one.unanswered === true;
	// Words only bear the mark: what releases something never does.
	const rehearsal = stands && one.rehearsal === true;
	return {
		id: wantId(one.kind, began),
		kind: one.kind,
		since: began,
		said,
		...(asked === undefined ? {} : { asked }),
		...(ask && !unread ? { ask } : {}),
		...(panel ? { panel } : {}),
		...(one.held === true ? { held: true as const } : {}),
		...(one.answer === true ? { answer: true as const } : {}),
		...(unanswered ? { unanswered: true as const } : {}),
		...(firstSince === undefined ? {} : { firstSince }),
		...(parts === undefined ? {} : { parts }),
		...(writtenTo === undefined ? {} : { writtenTo }),
		...(changed === undefined ? {} : { changedAfterPersonsWord: changed }),
		...(rehearsal ? { rehearsal: true as const } : {}),
	};
}

export function isWantKind(value: unknown): value is WantKind {
	return WANT_KINDS.some((kind) => kind === value);
}

/**
 * The want a presence says first: the one standing longest that asks
 * the person something they can answer now; else the one standing
 * longest that is an answer for them to read, which a launcher sounds
 * softer, so said first it would have the session's one want sound so
 * while an ask raised after it waited; else the one standing
 * longest that is a call held until they are back; else, where every
 * one only shows them something, the one of those standing longest. A
 * presence says one want, and a launcher takes a session whose want
 * only shows something as wanting nothing, so a look raised before a
 * question hid the question; one that leaves a held call be would have
 * a held call hide a question the same way.
 */
export function shownFirst(wants: Iterable<Want>): Want | undefined {
	const asking = [...wants].filter((one) => !onlyShows(one.kind, one.ask));
	const open = asking.filter((one) => one.held !== true);
	return (
		longestStanding(open.filter((one) => one.answer !== true)) ??
		longestStanding(open) ??
		longestStanding(asking) ??
		longestStanding(wants)
	);
}

/** The want standing longest, or nothing when none stands. */
export function longestStanding(wants: Iterable<Want>): Want | undefined {
	let longest: Want | undefined;
	for (const one of wants) {
		if (!longest || Date.parse(one.since) < Date.parse(longest.since)) {
			longest = one;
		}
	}
	return longest;
}

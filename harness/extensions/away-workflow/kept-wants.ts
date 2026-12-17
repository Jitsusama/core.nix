/**
 * A session's question and its `Blocked:` kept on disk, so they stand
 * through a park, a wake and a restart of its host.
 *
 * A want lived in the session's memory alone. A reload keeps that
 * (lib/internal/session/wants.ts), but a background conversation
 * parks five minutes idle, and the process that wakes it starts with
 * none: on 4 December one asked Joel "or should I save each as a
 * draft for you to send?" at 00:07, and at 00:36 nothing listed it as
 * needing him. So the two are written to a file of the session's own
 * as each is said, changes or ends, and a session starting says again
 * what stands there, dated from when it first did.
 *
 * A file beside the absence's, not entries in the session's log: a
 * host must show its extensions the log plain pi would, and only a
 * session someone can read says a want at all. The file is read the
 * first time the session is known, before anything is said or ended,
 * so an end that comes before the start has said them still reaches
 * it. Once written it stays, empty when nothing stands, until nothing
 * has written to it in thirty days: a session that rolls onto a fresh
 * log carries what it holds in the roll's record (`WANTS_CARRY`), and
 * its file, there or not, is what says whether that was taken up.
 *
 * What is kept is scrubbed as what goes to the session's presence is,
 * and only its owner may read it: a reply can quote a credential.
 *
 * A question kept before 15 December 2026 may be one only a reply's
 * closing question raised, which lists nothing since (asking.ts). A
 * start drops it, raised again by nothing, where its file tells it
 * from one a `Needs you:` line asked ({@link onlyClosingAsked}); one
 * it can't tell stands, and ends as any question does. A file nothing
 * wrote to is swept in thirty days and a roll carries none older, so
 * once every machine has run this for thirty days none from before is
 * left, and the drop and what reads a closing question can go.
 *
 * Only these two are kept. A call held for the person is restored
 * with the absence that held it (lifecycle.ts), and an open panel is
 * gone with the process that drew it.
 *
 * The file's shape and its reading and writing are the library's
 * (lib/internal/session/kept-wants.ts), since a carry reads it where
 * the session leaves and writes it where the session lands.
 */

import { sweepUnwritten } from "../../lib/internal/files/swept-daily.ts";
import { scrubSecrets } from "../../lib/internal/secrets/secrets.ts";
import {
	isKept,
	KEPT_FOR_MS,
	type KeptKind,
	type KeptLook,
	type KeptWant,
	keptIn,
	keptWantsDir,
	readKept,
	type TakenAsk,
	writeKept,
} from "../../lib/internal/session/kept-wants.ts";
import { LINE_ASK } from "../../lib/internal/session/line-ask.ts";
import { sessionLogHeader } from "../../lib/internal/session/log-header.ts";
import { rolledFrom } from "../../lib/internal/session/rollover.ts";
import { sameAsk } from "../../lib/internal/session/same-ask.ts";
import {
	partsOf,
	sameParts,
	type WantParts,
} from "../../lib/internal/session/want-parts.ts";
import {
	cutShows,
	type OwnWants,
	oneLine,
	type WantKind,
	type WantMore,
	wholeAsk,
} from "../../lib/internal/session/wants.ts";
import { askedOnlyByClosing } from "./asking.ts";
import type { Folded } from "./folded.ts";
import {
	type KeptCause,
	type OverCause,
	outcomeOf,
	type WrittenOutcome,
} from "./written-to.ts";

/** How long a write may take before what it staged is taken for left behind. */
const STAGED_FOR_MS = 60 * 1000;

/** How often the folder is swept, whichever session starts. */
const SWEEP_EVERY_MS = 24 * 60 * 60 * 1000;

/** The name a roll's record carries a session's kept wants under. */
export const WANTS_CARRY = "away-wants";

/**
 * Remove the files nothing wrote to in {@link KEPT_FOR_MS}, and what a
 * writer that died left staged: once a day for the machine, since a
 * host starts every conversation on one thread and each start would
 * list the folder again.
 */
export function sweepKept(now: number, dir = keptWantsDir()): void {
	sweepUnwritten(dir, now, {
		every: SWEEP_EVERY_MS,
		staged: STAGED_FOR_MS,
		unwritten: KEPT_FOR_MS,
	});
}

/**
 * What the roll that began the log on `branch` carried of its
 * session's kept wants, for the fresh log's session to take up where
 * it has no file of its own yet. The file of the log it rolled from is
 * emptied: that log is over, and opened again it would say them too.
 * A want that first stood {@link KEPT_FOR_MS} ago is left behind, as
 * its file would be: the fresh session's file, which says the carry
 * was taken up, is swept at that age, and the roll's record stays.
 */
export function carriedKept(
	branch: readonly unknown[],
	dir = keptWantsDir(),
	now = Date.now(),
): KeptWant[] {
	const rolled = rolledFrom(branch);
	if (!rolled) return [];
	const before = sessionLogHeader(rolled.parentSession)?.id;
	if (before !== undefined && readKept(before, dir) !== undefined) {
		writeKept(before, [], dir);
	}
	return keptIn(rolled.carried[WANTS_CARRY]).filter(
		(kept) => now - Date.parse(kept.since) < KEPT_FOR_MS,
	);
}

/**
 * Whether a kept question is one only a reply's closing question
 * raised, as its file tells it: the reply it was kept with, or its
 * line where the reply said no more, is marked nowhere and ends on a
 * question. A reply's whole is kept with its mark in it, so one a
 * `Needs you:` line asked is never this. Nor is an answer kept to be
 * read, a `Blocked:`, or a reply whose middle was cut, where a mark
 * may have gone with it: what can't be told stands.
 */
export function onlyClosingAsked(kept: KeptWant): boolean {
	if (kept.kind !== "question" || kept.answered === true) return false;
	const reply = kept.asked ?? kept.said;
	return !cutShows(reply) && askedOnlyByClosing(reply);
}

/** A want's line as it is kept: with no credential in it. */
const keptLine = (said: string): string => scrubSecrets(said).text;

/** What a want says beside its line, or nothing where it says none of it. */
function moreOf(
	firstSince: string | undefined,
	parts: WantParts | undefined,
	writtenTo: string | undefined = undefined,
): WantMore | undefined {
	const said = [firstSince, parts, writtenTo];
	if (said.every((one) => one === undefined)) return undefined;
	return {
		...(firstSince === undefined ? {} : { firstSince }),
		...(parts === undefined ? {} : { parts }),
		...(writtenTo === undefined ? {} : { writtenTo }),
	};
}

/**
 * `more` as an ask says it: with the ask of no choices that takes the
 * person's own words, so they can answer it where they are. A reply
 * marked `Needs you:` and a run ended blocked are asks; an answer kept
 * to be read asks nothing, and held calls wait for them to be back.
 */
const asking = (more: WantMore | undefined): WantMore => ({
	...more,
	ask: LINE_ASK,
});

/** Where a session's kept wants are read and written. */
export interface KeptStore {
	/** The session whose wants these are, once someone can read one. */
	session(): string | undefined;
	/** What stood when `session` last wrote, a roll's carry included. */
	load(session: string): readonly KeptWant[];
	/** The question `session` took back, as its file remembers it. */
	taken(session: string): TakenAsk | undefined;
	/** Write what stands, and the question taken back where one is remembered. */
	save(
		session: string,
		wants: readonly KeptWant[],
		taken: TakenAsk | undefined,
	): void;
	/** An ask was taken for the one its session took back: for its log. */
	askedAgain?(again: AskedAgain): void;
	/** A line of its person's came while `ask` stood: for the session to be told. */
	written?(ask: string): void;
	/** A question was folded under a look, or said beside some: for its log. */
	folded?(fold: Folded): void;
}

/** An owner's wants, the question and `Blocked:` among them kept on disk. */
export interface KeptWants extends OwnWants {
	/**
	 * Say the question as a reply that answered the person unseen,
	 * which their looking at its window settles.
	 */
	sayAnswered(said: string, asked: string): void;
	/**
	 * Keep the question as one `look` asks: it stands in the session's
	 * file and is said by nothing, since the look's own want is the
	 * ask. A say of it is what says it once that look asks no more.
	 * Answers whether it is kept so: where no session is known to keep
	 * it for, or its file can't be written, nothing is, and the
	 * question is the caller's to say. A line a look asks already keeps
	 * the words that first said it. A question newly kept so is said in
	 * the log, with whether `only` it named the choice its session
	 * would take.
	 */
	sayByLook(
		said: string,
		asked: string,
		look: KeptLook,
		now?: Date,
		only?: boolean,
	): boolean;
	/**
	 * Say in the log that the question `said` was said by itself while
	 * looks that ask stood beside it, folded with none: `own` of the
	 * session's, `others` of another session of its hypha.
	 */
	unfolded(said: string, own: number, others: number): void;
	/** Say in the log that `said` was left to the go asked since `go`. */
	leftToGo(said: string, go: Date): void;
	/** What stands of this kind, as far as its file and this copy know. */
	standing(kind: KeptKind): KeptWant | undefined;
	/**
	 * Whether this kind stands, unanswered, saying `said` as it is
	 * kept, and the parts `more` says as they are: the line compared
	 * is the one a say of it would write, and so is each part.
	 */
	says(kind: KeptKind, said: string, more?: WantMore): boolean;
	/**
	 * End this kind on the session's own word that nothing is left for
	 * its person. Unlike a settle, which their word or their look
	 * brings, it is remembered, in the session's file: the same ask
	 * said again within {@link SAME_ASK_WITHIN_MS}, with no word of
	 * theirs between, is the one that stood, from when it first did.
	 * One a line of theirs was written to is over by that line and
	 * not by the session's word, as the reply to it asks it no more:
	 * asked again it is new, and its log says it ended, by `cause`.
	 */
	takeBack(kind: "question", now?: Date, cause?: OverCause): void;
	/**
	 * End this kind on a line of its person's, written at `now`. A
	 * question so ended is remembered as one taken back is, and within
	 * the same bounds, but the same ask said again is raised anew: by
	 * then it has been off their list, so it must reach them as any
	 * ask does, and it keeps only when it first stood, for whoever
	 * orders what waits by how long it has.
	 */
	endedByWord(kind: KeptKind, now?: Date): void;
	/**
	 * Mark the question, or the block where `kind` says so, as written
	 * to by its person at `at`. It stays the want it was, said in place
	 * with the mark, so whoever reads it sees only the mark come: their
	 * line is not what closes their own ask, the reply to it is. A mark
	 * already there keeps the time of the first line. Answers whether
	 * one of the session's own stood to be marked: never an answer kept
	 * to be read, which their line ends, nor a question a look asks,
	 * whose row is the look's. Only a question's session is told.
	 */
	written(at: Date, kind?: KeptKind): boolean;
	/**
	 * Take the mark off the question and the block their line was
	 * written to, since the run that line started ended with no reply
	 * to settle it: each stands as it did, said in place, and the
	 * session's log says a question was kept and by which `cause`.
	 * Answers whether a mark was there to take off.
	 */
	unwritten(cause: KeptCause, now?: Date, parts?: WantParts): boolean;
	/**
	 * Log that the reply to their line asked the question it was
	 * written to on the line `said`, the same ask in other words: kept
	 * by the reply, with both lines. The caller then says it on that
	 * line, which puts the words in its place and takes the mark off.
	 * Answers whether a mark was there.
	 */
	reworded(said: string, now?: Date): boolean;
	/**
	 * Whether the question that stands, unanswered, is asked on the
	 * line `said`, whatever its parts: the line is the ask's name.
	 */
	asksOn(said: string): boolean;
	/**
	 * Whether a question said on the line `said` would be another ask
	 * than the one standing by itself, and so a new asking of the want
	 * (same-ask.ts): never where none stands, where a look asks it, or
	 * for the very line that stands.
	 */
	another(said: string): boolean;
	/**
	 * When what stands of this kind was last raised, in milliseconds:
	 * when it first stood; for an ask taken back and asked again, when
	 * it was asked again; for another question said over one, when
	 * that was. Words of its person's written before then were written
	 * to no ask that stands, and answer nothing.
	 */
	raised(kind: KeptKind): number | undefined;
	/** All that stands, for a roll's record to carry. */
	all(): readonly KeptWant[];
	/**
	 * Say again what the session's file says stands, dated from when it
	 * first did, unless `stands` says the session holds it already, as
	 * it does through a reload, or a look asks it, which a start raises
	 * again by itself. What it holds is written under the
	 * session's name, which is new after a roll.
	 */
	restore(stands: (kind: WantKind) => boolean): void;
}

/**
 * How long after a question ended, taken back by its session or
 * answered by its person, the same ask said again is still that one.
 * A session asks again at its next run, which
 * a peer's message starts within minutes; an ask in near words hours
 * on is about something that happened since, and must reach its
 * person as new.
 */
export const SAME_ASK_WITHIN_MS = 60 * 60 * 1000;

/**
 * How long an ask keeps its first start through being taken back and
 * asked again, however often: past it the ask is raised as new, so
 * one a session keeps unsaying and saying is heard of again each day.
 */
export const SAME_ASK_FOR_MS = 24 * 60 * 60 * 1000;

/** The log entry that says an ask was taken for the one its session took back. */
export const ASKED_AGAIN_ENTRY = "away-ask-asked-again";

/**
 * What {@link ASKED_AGAIN_ENTRY} says: the ask, and the one it was
 * taken for, which its session took back unless its `by` says a word
 * of its person's ended it. Where it says `kept` or `over`, it says
 * what became of an ask a line of its person's was written to
 * (written-to.ts).
 */
export interface AskedAgain extends WrittenOutcome {
	/** The line asked now. */
	readonly asked: string;
	/** The line that ended, when it began, when it ended and by whose word. */
	readonly taken: TakenAsk;
	/**
	 * Set where the line that ended gave way to another question its
	 * session asked in its place, with no line of its person's between:
	 * the one asked now is a new asking of the same want, known by a
	 * count of its own, so it reaches them as a new ask does. It says
	 * what the session asked, not how it was said: a session reloaded
	 * in place holds wants from before a count could be made anew,
	 * and says it under the old one until it starts again. Counted to
	 * learn how often a session changes what it asks (VV0WMB, 16
	 * December 2026).
	 */
	readonly changed?: true;
}

/**
 * Whether the line `said` asks another ask than `stood`, a question
 * standing by itself: never one a look asks, which nothing says, nor
 * an answer kept to be read, nor the very line that stands, which a
 * line of no letters would otherwise never be the same as.
 */
function otherThan(stood: KeptWant, said: string): boolean {
	const line = keptLine(said);
	const asks = stood.look === undefined && stood.answered !== true;
	return asks && stood.said !== line && !sameAsk(stood.said, line);
}

/** When the ask `one` first stood, through every asking again. */
const firstOf = (one: { since: string; firstSince?: string }): string =>
	one.firstSince ?? one.since;

/**
 * `wants` with its question and `Blocked:` written through `store` as
 * each is said, changes or ends. Nothing is written for a say that
 * repeats what is kept, nor for a settle of one that isn't. A write
 * that fails leaves the want standing in memory, as it was before any
 * was kept.
 */
export function keptWants(wants: OwnWants, store: KeptStore): KeptWants {
	const held = new Map<KeptKind, KeptWant>();
	// When each was asked again after being taken back, where it was:
	// not kept, since a start says again from its first start.
	const again = new Map<KeptKind, number>();
	let taken: TakenAsk | undefined;
	let heldFor: string | undefined;
	/** Write what is held as `whose`. Whether it was written. */
	const write = (whose: string): boolean => {
		try {
			store.save(whose, [...held.values()], taken);
			return true;
		} catch {
			// Unwritten, it stands until this process ends, as it always did.
			return false;
		}
	};
	/** The session, its file taken up the first time it is known. */
	const session = (): string | undefined => {
		const now = store.session();
		if (now === undefined || now === heldFor) return now;
		// Another session in this process: what the last one held is
		// its own, and no longer said here.
		if (heldFor !== undefined) {
			for (const kind of held.keys()) wants.settle(kind);
		}
		held.clear();
		again.clear();
		taken = undefined;
		let dropped = false;
		try {
			for (const kept of store.load(now)) {
				// One only a closing question raised is taken up by nothing.
				if (onlyClosingAsked(kept)) dropped = true;
				else held.set(kept.kind, kept);
			}
			taken = store.taken(now);
		} catch {
			// Unread, nothing is known to stand: what is said from here is.
		}
		heldFor = now;
		if (dropped) {
			// A reload holds what the copy before it said: that ends too,
			// and the file says so, or a later start would read it again.
			wants.settle("question");
			write(now);
		}
		return now;
	};
	/** Write what is held. Whether it was written. */
	const save = (): boolean => {
		const now = session();
		return now !== undefined && write(now);
	};
	const keep = (
		kind: WantKind,
		said: string,
		now: Date,
		asked: string | undefined,
		answered: boolean,
		look?: KeptLook,
		writes = true,
		more?: WantMore,
	) => {
		if (!isKept(kind) || session() === undefined) return;
		const before = held.get(kind);
		const firstSince =
			before === undefined ? more?.firstSince : before.firstSince;
		const parts = partsOf(more?.parts, keptLine);
		const line = keptLine(said);
		// Against the line as it is shown, cut: a long one-line ask is
		// kept whole, as the session's own memory keeps it.
		const whole =
			asked === undefined
				? undefined
				: wholeAsk(scrubSecrets(asked).text, oneLine(line));
		const next: KeptWant = {
			kind,
			said: line,
			...(whole === undefined ? {} : { asked: whole }),
			since: before?.since ?? now.toISOString(),
			...(firstSince === undefined ? {} : { firstSince }),
			...(parts === undefined ? {} : { parts }),
			...(answered ? { answered } : {}),
			...(look === undefined ? {} : { look }),
		};
		if (
			before?.said === next.said &&
			before.asked === next.asked &&
			sameParts(before.parts, next.parts) &&
			before.answered === next.answered &&
			before.writtenTo === undefined &&
			before.look?.kind === look?.kind &&
			before.look?.target === look?.target
		) {
			return;
		}
		held.set(kind, next);
		if (writes) save();
	};
	const end = (kind: WantKind) => {
		wants.settle(kind);
		if (!isKept(kind)) return false;
		again.delete(kind);
		return held.delete(kind);
	};
	/** Forget the question taken back. Whether one was remembered. */
	const forget = (): boolean => {
		if (taken === undefined) return false;
		taken = undefined;
		return true;
	};
	/** Say `kept` as its file holds it, in place where it stands. */
	const sayKept = (kept: KeptWant) => {
		const more = moreOf(kept.firstSince, kept.parts, kept.writtenTo);
		const answer = kept.answered === true;
		const said = answer ? more : asking(more);
		const since = new Date(kept.since);
		wants.say(kept.kind, kept.said, since, kept.asked, false, answer, said);
	};
	/** The question last logged as said beside looks, and how many. */
	let beside: string | undefined;
	/** Log `fold`: a count, never worth the judging of a run's end. */
	const logFold = (fold: Folded) => {
		try {
			store.folded?.(fold);
		} catch {
			// Unwritten: one fewer is counted.
		}
	};
	/** Log that `stood` gave way to the line `asked` at `now`: a count, as a fold is. */
	const logChanged = (stood: KeptWant, asked: string, now: Date) => {
		const { said, since, firstSince } = stood;
		const gave = { said, since, at: now.toISOString() };
		try {
			store.askedAgain?.({
				asked,
				taken: firstSince ? { ...gave, firstSince } : gave,
				changed: true,
			});
		} catch {
			// Unwritten: one fewer is counted.
		}
	};
	/** Log what became of `wrote` at `now`, where their line was written to it. */
	const logOutcome = (
		wrote: KeptWant,
		cause: KeptCause | OverCause,
		now: Date,
		askedAs?: string,
	) => {
		const outcome = outcomeOf(wrote, cause, now, askedAs);
		if (outcome !== undefined) store.askedAgain?.(outcome);
	};
	/**
	 * Take the mark off `kept`, saying it in place as it stood before:
	 * with the words that first laid it out, and its parts too unless
	 * `parts` says the ones a reply gave since.
	 */
	const unmark = (
		kept: KeptWant,
		cause: KeptCause,
		now: Date,
		parts?: WantParts,
	) => {
		const { writtenTo: _was, ...bare } = kept;
		const said = partsOf(parts, keptLine);
		const next = said === undefined ? bare : { ...bare, parts: said };
		held.set(kept.kind, next);
		sayKept(next);
		if (kept.kind === "question") logOutcome(kept, cause, now);
	};
	/** The question that ended, if `said` asks it again at `now`. */
	const takenAgain = (said: string, now: Date): TakenAsk | undefined => {
		if (taken === undefined) return undefined;
		const since = now.getTime() - Date.parse(taken.at);
		const stood = now.getTime() - Date.parse(firstOf(taken));
		if (since < 0 || since > SAME_ASK_WITHIN_MS) return undefined;
		if (stood < 0 || stood > SAME_ASK_FOR_MS) return undefined;
		return sameAsk(taken.said, keptLine(said)) ? taken : undefined;
	};
	return {
		say(
			kind,
			said,
			now = new Date(),
			asked = undefined,
			heldCall = false,
			_answer = false,
			more = undefined,
		) {
			// An ask in the place of an answer nobody read is a want begun
			// anew: a launcher knows a want by its kind and when it began,
			// so one that kept the answer's start would be the answer still.
			session();
			if (isKept(kind) && held.get(kind)?.answered === true) {
				wants.settle(kind);
				held.delete(kind);
			}
			if (kind !== "question") {
				const takes = kind === "blocked" ? asking(undefined) : undefined;
				wants.say(kind, said, now, asked, heldCall, false, takes);
				keep(kind, said, now, asked, false);
				return;
			}
			// The ask this session took back, asked again: the one that
			// stood, so it is raised from when it began and whoever knows
			// a want by its start hears nothing new. One their words ended
			// has been off their list since: it is raised anew, and says
			// when it first stood. Any question said ends the memory,
			// since the next to end is that one.
			const before = held.has(kind) ? undefined : takenAgain(said, now);
			const quiet = before !== undefined && before.by !== "word";
			const began = before && quiet ? new Date(before.since) : now;
			const first =
				before === undefined || (quiet && before.firstSince === undefined)
					? undefined
					: firstOf(before);
			const forgot = forget();
			// Another ask than the one standing by itself is a new asking of
			// the same want: a launcher knows an asking by its count and
			// gives an answer to the one it showed, so said under the old
			// count this one took the answer written to the one before. The
			// same ask reworded is the asking it was, and rings nothing.
			const stood = held.get(kind);
			const other = stood !== undefined && otherThan(stood, said);
			// Its parts are this saying's; when it first stood is the ask's.
			const saying = asking(moreOf(first, more?.parts));
			const takes = other ? { ...saying, anew: true as const } : saying;
			wants.say(kind, said, began, asked, heldCall, false, takes);
			const wrote = held.get(kind);
			keep(kind, said, began, asked, false, undefined, true, saying);
			if (other) {
				// Words written before now were written to the one before.
				again.set(kind, now.getTime());
				logChanged(stood, keptLine(said), now);
			}
			if (before) {
				if (quiet) again.set(kind, now.getTime());
				store.askedAgain?.({ asked: keptLine(said), taken: before });
			}
			// Kept as it was, the say wrote nothing, and the file would
			// still remember what this process no longer does.
			if (forgot && held.get(kind) === wrote) save();
		},
		sayAnswered(said, asked) {
			const now = new Date();
			wants.say("question", said, now, asked, false, true);
			keep("question", said, now, asked, true);
		},
		unfolded(said, own, others) {
			const asked = keptLine(said);
			// Once for a line and its looks, however often it is said again.
			const pair = `${own} ${others} ${asked}`;
			if (own + others === 0 || pair === beside) return;
			beside = pair;
			logFold({ asked, beside: { own, others } });
		},
		leftToGo(said, go) {
			logFold({ asked: keptLine(said), go: go.toISOString() });
		},
		sayByLook(said, asked, look, now = new Date(), only = false) {
			session();
			const before = held.get("question");
			// A line a look asks already keeps the words that first said it.
			const again =
				before?.look !== undefined && before.said === keptLine(said);
			const same =
				again &&
				before.look.kind === look.kind &&
				before.look.target === look.target;
			if (same) return true;
			if (again) held.set("question", { ...before, look });
			else keep("question", said, now, asked, false, look, false);
			// Unwritten, a reload would lose it: the caller's to say, and
			// its say keeps the question as one said.
			const folded = held.get("question")?.look !== undefined && save();
			const named = only ? { choiceNamedOnlyInQuestion: true as const } : {};
			if (folded) logFold({ asked: keptLine(said), look, ...named });
			return folded;
		},
		settle(kind) {
			session();
			// Their look ended it, or a run that left nothing for them: asked
			// again, it is new. Their word ends it by `endedByWord`.
			const forgot = kind === "question" && forget();
			if (end(kind) || forgot) save();
		},
		takeBack(kind, now = new Date(), cause = "nothing left") {
			const whose = session();
			const stood = held.get(kind);
			const ended = end(kind);
			// With nothing standing, what an earlier line took back stays
			// remembered; an answer nobody read was no ask of the session's.
			if (whose !== undefined && stood !== undefined && !stood.answered) {
				// One their line was written to is over by that line, as it
				// was before a question stood through one: asked again it has
				// been off their list, and reaches them as any ask does.
				const by = stood.writtenTo;
				logOutcome(stood, cause, now);
				taken = {
					said: stood.said,
					since: stood.since,
					at: by ?? now.toISOString(),
					...(stood.firstSince ? { firstSince: stood.firstSince } : {}),
					...(by === undefined ? {} : { by: "word" as const }),
				};
			}
			if (ended) save();
		},
		endedByWord(kind, now = new Date()) {
			const whose = session();
			const stood = held.get(kind);
			// Their words end the memory of one taken back, as any settle does.
			const forgot = kind === "question" && forget();
			const ended = end(kind);
			// An answer nobody read was no ask of the session's.
			const asked = kind === "question" && stood && !stood.answered;
			if (whose !== undefined && asked) {
				taken = {
					said: stood.said,
					since: stood.since,
					at: now.toISOString(),
					...(stood.firstSince ? { firstSince: stood.firstSince } : {}),
					by: "word",
				};
			}
			if (ended || forgot) save();
		},
		written(at, kind = "question") {
			session();
			const kept = held.get(kind);
			const theirs = kept?.answered !== true && kept?.look === undefined;
			if (kept === undefined || !theirs) return false;
			if (kind === "question") store.written?.(kept.said);
			if (kept.writtenTo !== undefined) return true;
			const next = { ...kept, writtenTo: at.toISOString() };
			held.set(kind, next);
			sayKept(next);
			save();
			return true;
		},
		unwritten(cause, now = new Date(), parts = undefined) {
			session();
			const kept = held.get("question");
			const block = held.get("blocked");
			const asked = kept?.writtenTo !== undefined;
			const blocked = block?.writtenTo !== undefined;
			if (asked) unmark(kept, cause, now, parts);
			if (blocked) unmark(block, cause, now);
			if (asked || blocked) save();
			return asked || blocked;
		},
		reworded(said, now = new Date()) {
			session();
			const kept = held.get("question");
			if (kept?.writtenTo === undefined) return false;
			try {
				logOutcome(kept, "reply", now, keptLine(said));
			} catch {
				// Unwritten: one fewer is counted, and the ask is said all the same.
			}
			return true;
		},
		asksOn(said) {
			session();
			const kept = held.get("question");
			return kept?.answered !== true && kept?.said === keptLine(said);
		},
		another(said) {
			session();
			const stood = held.get("question");
			return stood !== undefined && otherThan(stood, said);
		},
		raised(kind) {
			session();
			const kept = held.get(kind);
			if (kept === undefined) return undefined;
			return again.get(kind) ?? Date.parse(kept.since);
		},
		standing(kind) {
			session();
			return held.get(kind);
		},
		says(kind, said, more = undefined) {
			session();
			const kept = held.get(kind);
			return (
				kept !== undefined &&
				kept.answered !== true &&
				kept.said === keptLine(said) &&
				sameParts(kept.parts, partsOf(more?.parts, keptLine))
			);
		},
		all() {
			session();
			return [...held.values()];
		},
		restore(stands) {
			if (session() === undefined) return;
			for (const kept of [...held.values()]) {
				if (stands(kept.kind) || kept.look !== undefined) continue;
				// The run a line of theirs started ended with the process
				// that ran it, so no reply settles the mark: it comes off,
				// and the ask stands as it did before they wrote.
				if (kept.writtenTo === undefined) sayKept(kept);
				else unmark(kept, "start", new Date());
			}
			if (held.size > 0) save();
		},
	};
}

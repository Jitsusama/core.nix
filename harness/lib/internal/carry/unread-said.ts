/**
 * What is said, once a day, of a carry's records that couldn't be
 * read.
 *
 * An asker that is sure (closed-here.ts) holds what it would act on
 * until the records read, and nothing showed that: a question stayed
 * on the person's list and nothing said why. This gives such an
 * asker the words to say, naming where the record lies and the
 * kernel's code, once a day for each place and code: it asks again
 * every turn, and a line a turn would bury what else its journal
 * holds, while a line said once would be gone from a journal by the
 * day somebody looks for why a question still waits.
 *
 * The machine's own record of its name, which the asking reads
 * first, is said by its own name and place (machine-here.ts): it
 * is no carry's, and nobody would look for it under a scratch. It
 * is said outside the count of carries' places, since it holds
 * every ended session's question at once and no count spent on
 * carries may leave it unnamed: {@link MOST_MACHINE} ways it fails
 * are named in a day, and past them it is said once that day that
 * it fails in more. So a record that keeps failing another way
 * writes no line a turn, and the first way it fails past the named
 * ones isn't met with a silence that reads as a mend having taken;
 * a way after that one is, that day.
 *
 * A day has passed once it has by either of two clocks: the wall
 * clock, or the time the process has run. By the wall clock alone,
 * a saying made while the clock stood ahead would stay silent, once
 * the clock was set right, for as long as it was out and a day
 * more; by the run alone, a machine asleep would hear nothing for
 * days. Each saying keeps both times as they were, so a clock set
 * back and put right within a day of running says nothing twice.
 * A machine that sleeps runs a day in more than a day, so a clock
 * set back on one silences a saying for longer than a day. And
 * each count forgets what is a day old as it is asked of: a count
 * not asked of while the wall clock stood a day ahead keeps what
 * it said.
 *
 * The path is written with its breaks as codes (one-line.ts): what
 * lies under a quest's scratch is named by whatever writes there,
 * and a name holding a line break would forge a line of another's.
 * For the same reason only its end is shown, {@link MOST_SHOWN}
 * characters of it, said as a path's ending: the end names the
 * record and the quest, and a path's full length of a fenced
 * command's words is kept off a screen and out of a journal.
 *
 * What it costs. One sayer names at most {@link MOST_SAID} places
 * in a day, then says once that day that more go unnamed, so a
 * command that keeps making unreadable names fills no journal: at
 * most nine lines a day of carries' records and five of the
 * machine's, where no clock steps. A wall clock set ahead by a day
 * says each again at the step, and one set back says each again
 * once the process has run a day, within the wall clock's day.
 *
 * Where a turn fails at more places than are free, they take turns.
 * The sayer is given a turn's failures whole (the looks clock
 * gathers them, looks.ts), puts those it hasn't said that day in
 * the order of their keys, and gives the free places to those past
 * the key it last named in such a turn, round to the start. A turn
 * its places hold whole names all it holds and moves nobody's
 * turn. So, while the same places fail, one left unnamed is named
 * when its turn comes: within as many days as the failing places
 * fill the count, where a place given to whichever was asked of
 * first named the same ones each day and one past them never. No
 * place is kept back for a turn: one stands empty only where
 * nothing a turn failed with is unsaid. A sayer that starts anew,
 * as a host's does each time its code is laid, knows no last key
 * and starts from where the wall clock's day puts it, so one
 * started anew each day still names each place in its turn.
 *
 * What taking turns costs. A turn's lines come in the order of
 * their keys, the machine's record first, and not in the order
 * asked. Past the count a place is said once a round and not once
 * a day, so a line missed comes again a round later. The turn is
 * kept by one key and the order of keys: while new failing names
 * keep arriving past the key last named, as a command that keeps
 * making unreadable names can arrange, a place before it waits
 * for as long as they arrive, that more fail being said each day
 * meanwhile. A sayer started anew only on days that share a
 * factor with the round, every second day with sixteen failing
 * and eight places, starts at the same place each time. The clock
 * gives one failure for each session it asks of, the first its
 * asking met, so a place that asking would meet after it is in no
 * turn. And how many places fail may change between turns, so a
 * turn is no promise of a day.
 *
 * A place that reads again and fails again within the day isn't
 * said twice, and one that fails for a month is said thirty times
 * where no more fail than the count.
 * A failure that is neither a record's nor the machine's name is
 * said by its code alone. And a path cut so no longer says where
 * its root lies: two that end alike are still said apart, each
 * once a day, and read alike.
 */

import { codesShown } from "../../mesh/one-line.ts";
import { codeOf } from "./beside-record.ts";
import { MachineUnread } from "./machine-here.ts";
import { ERRNO, NO_CODE, RecordUnread } from "./unread.ts";

/** How many places one sayer names in a day, then only that more fail. */
const MOST_SAID = 8;

/** How long after a failure was said it is said again: a day. */
const AGAIN_AFTER_MS = 24 * 60 * 60 * 1000;

/** How many ways the machine's record fails that are named in a day. */
const MOST_MACHINE = 4;

/** How many characters of a path's end are shown. */
const MOST_SHOWN = 200;

/** What is said once a day, past the count, of every place left unnamed. */
const MORE = "More of a carry's records can't be read than are named here";

/** When something was said: by the wall clock, and by how long the process had run. */
type Said = { wall: number; ran: number };

/** One count of sayings: how many are named in a day, and what was said when. */
type Count = {
	/** How many failures are named in a day. */
	most: number;
	/** When each failure was last said, by its key. */
	said: Map<string, Said>;
	/** When it was last said that more fail. */
	moreSaid: Said | undefined;
	/** The key it last named, past which the next turn's places go. */
	last: string | undefined;
};

/** A count that names `most` failures in a day, having said nothing. */
const countOf = (most: number): Count => ({
	most,
	said: new Map(),
	moreSaid: undefined,
	last: undefined,
});

/**
 * The lines for what one turn's askings failed with: the machine's
 * record first, then the carries', each in the order of their keys
 * from whose turn it is; none for a failure said within the day.
 */
export type UnreadSayer = (errors: readonly unknown[]) => string[];

/**
 * A sayer that gives each failure's words once a day: of a record,
 * by where it lies and its code; of the machine's name, by its
 * record, in a count of its own; of anything else, by its code.
 * Past `most` places said within the day it says, once that day,
 * that more go unnamed, and then nothing until one of them is a
 * day old. It is given a turn's failures whole, reads the clocks
 * once for them all, and has those past its places take turns.
 */
export function unreadSayer(most = MOST_SAID): UnreadSayer {
	const machine = countOf(MOST_MACHINE);
	const carries = countOf(most);
	return (errors) => {
		const now = { wall: Date.now(), ran: performance.now() };
		const failures = errors.map(failureOf);
		return [
			...saidIn(
				machine,
				failures.filter((failure) => failure.machine),
				now,
			),
			...saidIn(
				carries,
				failures.filter((failure) => !failure.machine),
				now,
			),
		];
	};
}

/**
 * The lines `count` gives at `now` for a turn's `failures`: the
 * words of each it has a place for, those past its places taking
 * turns ({@link inTurn}) and moving whose turn it is, then that
 * more fail where one is left unnamed and that wasn't said within
 * the day. A count asked of nothing forgets nothing.
 */
function saidIn(
	count: Count,
	failures: readonly Failure[],
	now: Said,
): string[] {
	if (failures.length === 0) return [];
	for (const [key, at] of count.said) {
		if (old(at, now)) count.said.delete(key);
	}
	const unsaid = unsaidOf(count, failures);
	const free = Math.max(0, count.most - count.said.size);
	const whole = unsaid.length <= free;
	const named = whole ? unsaid : inTurn(count, unsaid, now).slice(0, free);
	for (const failure of named) count.said.set(failure.key, now);
	// Only a turn that left one unnamed moves whose turn it is, and
	// one with no place free names none and so moves it nowhere.
	if (!whole) count.last = named.at(-1)?.key ?? count.last;
	const lines = named.map((failure) => failure.words);
	const unnamed = unsaid.find((failure) => !count.said.has(failure.key));
	if (
		unnamed !== undefined &&
		(count.moreSaid === undefined || old(count.moreSaid, now))
	) {
		count.moreSaid = now;
		lines.push(unnamed.more);
	}
	return lines;
}

/**
 * The failures of a turn that `count` hasn't said within the day,
 * each key once, in the order of their keys.
 */
function unsaidOf(count: Count, failures: readonly Failure[]): Failure[] {
	const unsaid = new Map<string, Failure>();
	for (const failure of failures) {
		if (!count.said.has(failure.key)) unsaid.set(failure.key, failure);
	}
	return [...unsaid.values()].sort((one, other) =>
		one.key < other.key ? -1 : 1,
	);
}

/**
 * `unsaid`, which are more than `count` has places for, from the one
 * whose turn it is: the first whose key is past the one it last
 * named in such a turn, round to the start. Where it has named
 * none so, as a process started anew hasn't, from where the wall
 * clock's day puts it: the count of places times the days since
 * the epoch, so that a sayer started anew each day names each
 * place in its turn.
 */
function inTurn(
	count: Count,
	unsaid: readonly Failure[],
	now: Said,
): Failure[] {
	const last = count.last;
	const from =
		last === undefined
			? (Math.floor(now.wall / AGAIN_AFTER_MS) * count.most) % unsaid.length
			: Math.max(
					0,
					unsaid.findIndex((failure) => failure.key > last),
				);
	return [...unsaid.slice(from), ...unsaid.slice(0, from)];
}

/** Whether what was said at `at` is said again at `now`: a day on by either clock. */
function old(at: Said, now: Said): boolean {
	return (
		now.wall - at.wall >= AGAIN_AFTER_MS || now.ran - at.ran >= AGAIN_AFTER_MS
	);
}

/**
 * The path as it is shown: its breaks as codes, and where that is
 * longer than {@link MOST_SHOWN} characters, its end alone, said as
 * one. Cut by whole characters, after the codes are written, so what
 * is shown is never longer than the count whatever the path held.
 */
function endOf(path: string): string {
	const shown = [...codesShown(path)];
	if (shown.length <= MOST_SHOWN) return shown.join("");
	return `the path ending ${shown.slice(-MOST_SHOWN).join("")}`;
}

/** One failure, as it is told from the rest and said. */
type Failure = {
	/** What tells it from the rest. */
	key: string;
	/** The words for it. */
	words: string;
	/** Whether it is the machine's record's, which has a count of its own. */
	machine: boolean;
	/** What is said, once a day, where its count is spent. */
	more: string;
};

/** The failure an asking's error is, as it is said. */
function failureOf(error: unknown): Failure {
	if (error instanceof RecordUnread) {
		return {
			machine: false,
			more: MORE,
			key: `${error.path}\0${error.code}`,
			words: `A carry's record at ${endOf(error.path)} can't be read (${error.code})`,
		};
	}
	if (error instanceof MachineUnread) {
		const record = `This machine's record of its name at ${endOf(error.path)}`;
		return {
			machine: true,
			more: `${record} fails in more ways than are named here`,
			key: `${error.path}\0${error.code}\0${error.unnamed}`,
			words: error.unnamed
				? `${record} names no machine`
				: `${record} can't be read (${error.code})`,
		};
	}
	const found = codeOf(error);
	const code = ERRNO.test(found) ? found : NO_CODE;
	return {
		machine: false,
		more: MORE,
		key: `\0${code}`,
		words: `What a carry's records say can't be asked (${code})`,
	};
}

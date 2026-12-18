/**
 * What a guard refused for want of the person's word, kept until
 * their next line, and their yes to it where that line is one.
 *
 * A guard that refuses an act because no line of the person's asks
 * for it keeps the act here and tells them so in their window: that
 * telling is a question, and the next line they type there answers
 * it. A yes is their word for each act then held, and they are told
 * what it took; any other line ends the wait, since they were asked
 * and said something else. Whoever hears what is typed reads it as a
 * yes or not (`review-integration` reads it; this file reads no
 * wording) and says which here. A guard only asks whether a yes
 * stands for the act it is about to refuse.
 *
 * Our council and our security desk read the first cut on
 * 11 December: a yes was their word for all that had been held in
 * twelve hours, whatever they had typed since, so "ok thanks" in the
 * evening merged what a session had tried at noon, and a line that
 * said not to in its own words took nothing back. So a yes answers
 * only what waits as it is typed, and stands for half an hour or
 * until a line of theirs ends it.
 *
 * The telling reaches them only where they sit at that window, and a
 * session with none was promised nothing: Joel, 11 December, "we
 * can't have things waiting on me that i can't interact with". So an
 * act held is a row of the session's own as well ({@link HeldRow}),
 * raised as an approval their launcher lists wherever the session
 * runs. Its yes is named for the act and the change, is their word
 * for that one act alone, as a typed yes is for the first held, and
 * the session is told at once, which starts it on the act. Leaving it
 * leaves it undone, and it is not asked again while it waits. A line
 * they type lowers the rows of what it answers. An act held where no
 * window stands goes by its row, or by a line of theirs in its log
 * that the session says answers it ({@link answeredInLine}). A row is
 * answered by a steer,
 * and one is read as an answer only where it claims to be the
 * person's (lib/mesh/steer.ts): a cell's yes is no act at all. None is
 * said in a session started with no person, where the wants say
 * nothing (lib/internal/session/wants.ts).
 *
 * A row lived with its process, and a session started again held
 * nothing: on 16 December the close of a hypha, held for their yes,
 * left their list as its session started again on a new harness, and
 * came back only if the session tried the close again, which a start
 * begins no turn to do. So each row is kept in a file of its session
 * (kept-rows.ts) as it is raised, answered or lowered, and a start
 * raises again what the file holds ({@link raiseKeptRows}), however
 * long it has waited: dated from when the act was first held, said
 * letter for letter as it was and under the count its raising had,
 * so their list shows the row they knew, nothing rings for it a
 * second time and a pick made while the session was away answers it.
 * A row they left is kept as left, so a start asks nothing anew.
 * Their yes is never kept: it is given to a session that runs, and
 * stands with that process alone.
 *
 * Our council read the rows on 12 December. A session with no window
 * parks minutes after its run ends, and its row stood on in what it
 * left behind: their yes woke a session that held nothing, and
 * nothing took it. So a park waits while a row stands
 * ({@link rowsHoldPark}), for half a day at most, and the act is
 * asked anew when it is next tried after that. A session that does
 * park, its rows older than that or its wake following at once, says
 * no row while its process is gone, and the person's daemon lets an
 * ask go as soon as a presence is heard without it: until
 * 16 December such a park took the row off their list with no key
 * of theirs. So the park names each row first, by the id its want
 * went by and the count of its raising, and only then lowers it
 * ({@link restRows}): its session's presence names what it holds and
 * no longer says (lib/internal/session/held-asks.ts), their daemon
 * keeps the row on their list, and their pick wakes the session,
 * which raises its rows as the asks they were before the answer is
 * taken. Each row
 * answers to values of its own, so a yes read on one lands on no
 * other; a pick reads nothing of the call that held the act, whose
 * context pi takes away at a reload; and a row says what its yes
 * covers where that is more than its act. A row's yes is taken
 * however long it stood, since it names the act it is for.
 *
 * On 17 December a retire held for their word raised three rows in
 * four minutes, and two rang: a line they typed lowered the row and
 * left nothing, and the session tried again with other words for
 * its reason. So a row may say what it asks apart from why
 * ({@link HeldRow.asks}), and is then one ask: tried again asking
 * the same it stands as it is, and a line that takes it by no yes
 * is kept as their answer for the half day, as leaving it is. By a
 * ruling of that night their word still reaches it: their next
 * line after its session told them, where a yes
 * ({@link awaitTheirYes}), and their press of its row, put back as
 * it was for a try inside a run of theirs
 * ({@link backForTheirPress}). One they left on its row comes
 * back so too, said a start's count past the one they answered:
 * under the count it had their daemon holds the press they gave as
 * its answer and shows it no more, and under the next their shell
 * rings, where one that says the same a start past a count that
 * rang is read as the ask said again. Their leaving is kept through
 * it: the session taking such a row back leaves it as they
 * answered it. Such a row says what its act asks at that moment:
 * where that changed since they left it, it is said with its new
 * words, and first that it changed, under the count it had, which
 * their daemon reads as another ask and the bell as one it knows.
 * In a run no line of theirs began it is lowered instead, as they
 * left it, and their yes on it is for what it showed alone. All of
 * this holds for a row a line of theirs left as for one they
 * pressed, which opens with words of its own, and a yes they type
 * is held to what they were shown or told as one they press is.
 * Once a row is lowered so, or a yes let go, what the act asks now
 * they were not shown: no typed yes is awaited for it
 * ({@link leftNotShown}).
 *
 * Where a session holds several acts, the first held is the row
 * the person sees and each later one waits behind it, in the order
 * held, which is the order the holds are kept in (rows-in-order.ts).
 *
 * Long because it is one record kept private to this file: what
 * raises a row, what answers it, what stands it again and what
 * takes it back each read and write the same holds, which a split
 * would have to export.
 */

import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	type SessionRef,
	sessionCell,
	sessionKeyOf,
	sessionSlot,
	withSession,
} from "../core/session/index.ts";
import { type HeldAsk, heldWant } from "../internal/session/held-asks.ts";
import { isParkAsk } from "../internal/session/park.ts";
import { GONE, TAKEN, UNREAD, UNTOLD } from "../internal/session/took.ts";
import {
	oneLine,
	sessionWants,
	type WantName,
	type Wants,
} from "../internal/session/wants.ts";
import {
	type KeptRow,
	keptElsewhere,
	readKeptRows,
	sweepKeptRows,
	takeKeptRows,
	touchKeptRows,
	writeKeptRows,
} from "./kept-rows.ts";
import { moreOf, rowsInOrder, rowsToCome } from "./rows-in-order.ts";

/** How long an act waits for their word before it is asked anew, in ms. */
const HELD_FOR_MS = 12 * 60 * 60 * 1000;

/**
 * How long a session's file of rows lies unwritten before another
 * session's start takes it for one that is gone, in ms: thirty days.
 */
const GONE_FOR_MS = 30 * 24 * 60 * 60 * 1000;

/** How long their yes stands for what it took, in ms. */
const YES_FOR_MS = 30 * 60 * 1000;

/** How a row that holds an act opens. */
const HELD_SAID = "Held for your word: ";

/** How a row's two answers open, by value, before the row's own mark. */
const YES = "yes:";
const LEAVE = "leave:";

/** What a park is refused for while a row stands. */
const ROW_HOLDS = "an act waits on a row for the person's word";

/** How a yes given on a row opens, kept as the line that said it. */
const ROW_LINE = "their yes on its row, ";

/** How a row opens where it asks another thing than when they left it. */
const changedSince = (leave: string) =>
	`Changed since you answered "${leave}". `;

/** How such a row opens where a line they typed left it, and no press. */
const CHANGED_TYPED = "Changed since you answered by typing. ";

/** What the answer that leaves an act undone is called. */
const LEAVE_IT = "Leave It";

/** The session cell keeping how the live load tells a session of a pick. */
const TELLER = "agentic-harness.held-row-teller";

/** An act held for the person's word: said to them as `what`, at `at`. */
interface Held {
	readonly what: string;
	readonly at: number;
	/**
	 * Whether a yes typed in the session's own window takes it: one
	 * does unless this says not, since a build from before rows kept no
	 * word of it and a reload carries what that build held.
	 */
	readonly typed?: boolean;
	/** Set once they left it on its row: no yes typed after takes it. */
	readonly left?: true;
	/**
	 * Set with `left` where a line they typed left it, and no answer
	 * on its row: the line was no yes that takes it. Set with `back`
	 * where the row such a line left stands again.
	 */
	readonly line?: true;
	/**
	 * Set where its row stands again after they left it
	 * ({@link backForTheirPress}): lowered by its session, it is as
	 * they left it, and it is never asked anew for another thing.
	 */
	readonly back?: true;
	/**
	 * Set with `left` once its returned row was lowered for asking
	 * another thing, or their yes to it was let go: what it asks now
	 * they were not shown, so no line of theirs is awaited for it.
	 */
	readonly unshown?: true;
	/** What it asked as its session was refused and told them so. */
	readonly told?: string;
	/** The line that left it, as they typed it, while this process lives. */
	readonly said?: string;
	/**
	 * Whether their next line, where a yes, takes it though they left
	 * it: `soon` as the act is refused as left, true once that run
	 * ended on a reply, and false where it did not or the line came.
	 */
	readonly awaits?: boolean | "soon";
	/** Lowers its row, while one stands. */
	readonly lower?: () => void;
	/** Its row's words, where it was raised as one: what a start says again. */
	readonly row?: RowWords;
	/** What its row is known by as it stands, where its wants say. */
	readonly named?: () => WantName | undefined;
	/** What its row was known by, once a park lowered it. */
	readonly name?: WantName;
	/**
	 * When this process raised its row, where that was after the act
	 * was first held: a park waits half a day from then.
	 */
	readonly stood?: number;
}

/** What a row says beside its act, as its file keeps it. */
type RowWords = Pick<
	HeldRow,
	"yes" | "more" | "leave" | "since" | "asks" | "changed"
>;

/**
 * `held` as they left it undone: by a `line` they typed, `said` so,
 * or on its row. Its row's words stay, and what the row was known
 * by, so ask before it is lowered.
 */
function leftAs(held: Held, line: boolean, said?: string): Held {
	const name = held.named?.() ?? held.name;
	return {
		what: held.what,
		at: held.at,
		typed: held.typed !== false,
		left: true,
		...(line ? { line: true as const } : {}),
		...(said === undefined ? {} : { said }),
		...(name === undefined ? {} : { name }),
		...(held.row === undefined ? {} : { row: held.row }),
	};
}

/** `held`, whose row stands again, as they had left it: by a line or on its row. */
const leftAgain = (held: Held): Held =>
	leftAs(held, held.line === true, held.said);

/**
 * What a yes to `held` is a yes to, where its row stands again
 * after they left it: what the row shows it asks, and the act as
 * they had left it. Ask before the row is lowered.
 */
function shownBy(held: Held): Pick<Yes, "asks" | "left"> {
	return held.back && held.row?.asks !== undefined
		? { asks: held.row.asks, left: leftAgain(held) }
		: {};
}

/**
 * Whether `held` asks what an act said as `what`, asking `asks`,
 * does: by what its row said it asks, or by its words where it has
 * no row, or one a build raised before a row said what it asks.
 */
function asksTheSame(
	held: Held | undefined,
	what: string,
	asks: string,
): boolean {
	const asked = held?.row?.asks;
	return asked === undefined ? held?.what === what : asked === asks;
}

/**
 * The words of `row` alone, with nothing a test or a call gave
 * beside them, saying that it `changed` since they left it where
 * it does.
 */
function wordsOf(row: RowWords, changed = row.changed === true): RowWords {
	return {
		...(changed ? { changed: true as const } : {}),
		yes: row.yes,
		...(row.more === undefined ? {} : { more: row.more }),
		...(row.leave === undefined ? {} : { leave: row.leave }),
		...(row.since === undefined ? {} : { since: row.since }),
		...(row.asks === undefined ? {} : { asks: row.asks }),
	};
}

/**
 * The id `session`'s rows are kept under, or nothing where it can't
 * say one, as a context a reload replaced can't: its rows then live
 * with the process, as they did.
 */
function idOf(session: SessionRef): string | undefined {
	if (typeof session === "string") return session;
	try {
		return sessionKeyOf(session);
	} catch {
		// No id to keep a file under.
		return undefined;
	}
}

/**
 * Write the rows `state` holds to the file of the session `id`
 * names, so a start of it raises them again: each act held on a row,
 * and each left on one.
 */
function keepRows(id: string | undefined, state: Wanted): void {
	if (id !== undefined) writeKeptRows(id, rowsOf(state));
}

/** The rows `state` holds, as their file keeps them. */
function rowsOf(state: Wanted): KeptRow[] {
	const rows: KeptRow[] = [];
	for (const [key, held] of state.held) {
		if (held.row === undefined) continue;
		const name = held.named?.() ?? held.name;
		rows.push({
			key,
			what: held.what,
			at: held.at,
			typed: held.typed !== false,
			...(held.left ? { left: true as const } : {}),
			...(held.line ? { line: true as const } : {}),
			...(held.back ? { back: true as const } : {}),
			...(name === undefined ? {} : { raised: name.raised, began: name.since }),
			...held.row,
		});
	}
	return rows;
}

/** Their yes: the line that said it, and when. */
interface Yes {
	readonly line: string;
	readonly at: number;
	/**
	 * What they were shown or told the act asks: by its row, where
	 * it stood again after they left it, or by its session, where
	 * the yes is their next line after it told them.
	 */
	readonly asks?: string;
	/** That row as they had left it, which it is again where the yes is let go. */
	readonly left?: Held;
}

interface Wanted {
	readonly held: Map<string, Held>;
	readonly yeses: Map<string, Yes>;
	/** The last line they typed into the run under way, until it ends. */
	theirLine?: string;
}

function wanted(session: SessionRef): Wanted {
	return sessionSlot<Wanted>("pi:held-for-the-persons-word", session, () => ({
		held: new Map(),
		yeses: new Map(),
	}));
}

/** How an act held is put to the person as a row they answer anywhere. */
export interface HeldRow {
	/** What its yes is called: the act and the change, as "Merge a#1". */
	readonly yes: string;
	/** Whether a yes typed in the session's own window takes it too. */
	readonly typed: boolean;
	/** The wants it is raised on: the session's own, unless given. */
	readonly wants?: Wants;
	/** The time a pick is taken at: the clock's, unless given. */
	readonly now?: () => number;
	/** What else its yes covers, as a sentence, where it covers more. */
	readonly more?: string;
	/** What the answer that leaves it undone is called, where it has a name of its own. */
	readonly leave?: string;
	/**
	 * Why it is held, as the words that follow "since", where that is
	 * not that no line they typed asks for the act.
	 */
	readonly since?: string;
	/**
	 * What it asks, apart from why, where it is one ask however often
	 * tried: asking the same, its row stands as it is; asking another,
	 * it is raised in place, unless they left it. A line they type
	 * that takes it by no yes is kept as their answer.
	 */
	readonly asks?: string;
	/**
	 * Set where it asks another thing than when they left it on its
	 * row: its words open by saying that it changed since their answer.
	 */
	readonly changed?: true;
	/** Set where a line they typed left it, which those words then say. */
	readonly line?: true;
}

/**
 * Tell `session` of a pick on a row of its own through `tell`, from
 * now on, as each load does when its session starts: a row outlives a
 * reload, and the load that raised it no longer reaches the session.
 * The session is named by its context, or by its id where what asks
 * has no context of it yet.
 */
export function tellHeldThrough(
	session: SessionRef,
	tell: (text: string) => void,
): void {
	sessionCell<(text: string) => void>(TELLER, session).set(tell);
}

/**
 * Raise the row of the act `key`, said as `what` and held since `at`,
 * and answer what lowers it. Its yes is their word for that act from
 * the pick on; leaving it keeps the act held and unasked. The session
 * is told before anything is kept, so a pick it can't be told of
 * changes nothing and the row stands to be answered again. What the
 * pick needs of the session is read here, as the row is raised, since
 * the context of the call that raised it is gone after a reload. Its
 * answers are marked by its act and `at`. Its want dates from `at`,
 * or from when the want it stood under began where `kept` says, and
 * it is said under the count `kept` says, so a row raised again
 * after a start is the ask it was: a row raised beside an older one
 * stood under that one's start, and keeps it once that one is gone.
 * Where `kept` says the count they answered it under (`past`), it
 * is said a start's count past that one.
 * One raised again `through` a start has its want begin when `kept`
 * says though another approval of this process began it first, as a
 * look laid on disk does where its extension starts before this
 * one: the park named the row by that start, and so does the answer
 * that woke the session. Raised while another row of its session
 * stands, it waits behind that one (rows-in-order.ts).
 * Answers what reads its name beside what lowers it.
 */
function raiseRow(
	session: SessionRef,
	key: string,
	what: string,
	at: number,
	row: HeldRow,
	kept: Pick<KeptRow, "raised" | "began"> & { readonly past?: number } = {},
	through = false,
): Pick<Held, "lower" | "named"> {
	const now = row.now ?? Date.now;
	const wants = rowsInOrder(row.wants ?? sessionWants(), session);
	const state = wanted(session);
	const id = idOf(session);
	const teller = sessionCell<(text: string) => void>(TELLER, session);
	const leave = oneLine(row.leave ?? LEAVE_IT);
	const changed = !row.changed
		? ""
		: row.line
			? CHANGED_TYPED
			: changedSince(leave);
	const said = `${changed}${HELD_SAID}${what}`;
	const named = oneLine(row.yes);
	const mark = createHash("sha256")
		.update(`${key}\n${at}`)
		.digest("hex")
		.slice(0, 12);
	const lower: () => void = wants.raise(
		"approval",
		said,
		new Date(kept.began ?? at),
		{
			choices: [
				{
					value: `${YES}${mark}`,
					label: named,
					description:
						row.more === undefined
							? "It is done at once, on your word for this one act."
							: "It is done at once, on your word for this and what the row says with it.",
				},
				{
					value: `${LEAVE}${mark}`,
					label: leave,
					description: "It stays undone, and the session is told so.",
				},
			],
			take(given) {
				const held = state.held.get(key);
				// A row whose act was since taken, ended or asked anew answers none.
				if (held?.lower !== lower) {
					lower();
					return GONE;
				}
				const picked = "value" in given ? given.value : undefined;
				const yes = picked === `${YES}${mark}`;
				// Only its own two answers are read, never words or another row's.
				if (!yes && picked !== `${LEAVE}${mark}`) return UNREAD;
				const tell = teller.get();
				// No load is there to tell the session: nothing is kept, it stands.
				if (tell === undefined) return UNTOLD;
				tell(
					yes
						? `The person answered the row "${said}" with "${named}": that is their word for ${what}${row.more === undefined ? " and for nothing else" : ""}, so do it now, by the same call as before.${row.more === undefined ? "" : ` ${row.more}`}`
						: `The person answered the row "${said}" with "${leave}": ${what} stays undone. Don't try it again or ask them another way, and carry on with what doesn't wait on it.`,
				);
				if (yes) {
					// A row that stood again is answered for what it showed:
					// said before it is lowered, while its name is known.
					state.yeses.set(key, {
						line: `${ROW_LINE}"${named}"`,
						at: now(),
						...shownBy(held),
					});
					state.held.delete(key);
				} else {
					state.held.set(key, leftAs(held, false));
				}
				lower();
				// Answered once: no start after this raises it to be answered again.
				keepRows(id, state);
				return TAKEN;
			},
		},
		`${changed}A session holds this for your word, since ${row.since ?? "no line you typed asks for it"}: ${what}. "${named}" is your word for it, good for half an hour, and the session does it at once.${row.more === undefined ? "" : ` ${row.more}`} "${leave}" leaves it undone and tells the session so.`,
		false,
		false,
		moreOf(kept, through),
	);
	return { lower, named: () => wants.namedAs?.(lower) };
}

/**
 * Keep the act `key`, said to the person as `what`, as held for
 * their word since `at`. Answers whether it is newly held, so the
 * caller tells them once: an act asked again while it waits is the
 * same wait, and one that waited half a day is asked anew, as is one
 * whose `row` asks another thing than it is held as, unless they
 * left it. With a `row` it is raised as one too, in place of any
 * row it had. One whose row stands again after they left it on its
 * row, asked anew for asking another thing, is theirs still
 * ({@link askedAnewBack}).
 */
export function noteWanted(
	session: ExtensionContext,
	key: string,
	what: string,
	at: number,
	row?: HeldRow,
): boolean {
	const state = wanted(session);
	const held = state.held.get(key);
	const anew =
		row?.asks !== undefined &&
		held?.left !== true &&
		!asksTheSame(held, what, row.asks);
	if (held !== undefined && held.at > at - HELD_FOR_MS && !anew) return false;
	if (held?.back && anew && row !== undefined) {
		return askedAnewBack(session, key, held, what, at, row);
	}
	held?.lower?.();
	// Last of those held, as its row is last of those that stand.
	state.held.delete(key);
	state.held.set(key, {
		what,
		at,
		typed: row?.typed ?? true,
		...(row === undefined
			? {}
			: { ...raiseRow(session, key, what, at, row), row: wordsOf(row) }),
	});
	keepRows(idOf(session), state);
	return true;
}

/**
 * Ask anew the act `key`, whose row stands again after they left
 * it on its row (`held`), where it asks another thing now: said as
 * `what` by `row`. Inside a run a line of theirs began its row says
 * the new words in place, and first that it changed, and answers
 * true. In any other run nothing is said to them: the row is
 * lowered and the act is as they left it, since a row may not
 * stand saying what its act asks no more, and answers false.
 */
function askedAnewBack(
	session: ExtensionContext,
	key: string,
	held: Held,
	what: string,
	at: number,
	row: HeldRow,
): boolean {
	const state = wanted(session);
	const left = leftAgain(held);
	held.lower?.();
	if (state.theirLine === undefined || left.name === undefined) {
		state.held.set(key, { ...left, unshown: true });
		keepRows(idOf(session), state);
		return false;
	}
	standChanged(session, key, left.name, what, at, row, left);
	return true;
}

/**
 * Stand the row of the act `key`, which they left on its row while
 * it was known as `name`, saying what it asks now, `what` by `row`,
 * and first that it changed since their answer. It is said under
 * the count and the start it had: other words under a count are
 * another ask to their daemon, so the answer they gave is none to
 * it, and no new raising to their shell's bell, so nothing rings.
 * Its answers are marked by `at`, so none made to the row as it
 * was is read.
 */
/** That a line of theirs left `held`, and the line, for its row standing again. */
function lineOf(held: Held): Pick<Held, "line" | "said"> {
	if (held.line !== true) return {};
	return {
		line: true,
		...(held.said === undefined ? {} : { said: held.said }),
	};
}

function standChanged(
	session: ExtensionContext,
	key: string,
	name: WantName,
	what: string,
	at: number,
	row: HeldRow,
	was: Held,
): void {
	const state = wanted(session);
	const words = wordsOf(row, true);
	const byLine = lineOf(was);
	const raised = raiseRow(
		session,
		key,
		what,
		at,
		{ ...row, changed: true, ...(was.line ? { line: true as const } : {}) },
		{ raised: name.raised, began: name.since },
	);
	state.held.delete(key);
	state.held.set(key, {
		what,
		at,
		typed: row.typed,
		...raised,
		row: words,
		back: true,
		...byLine,
	});
	keepRows(idOf(session), state);
}

/**
 * Raise again each row `session`'s file holds that this process
 * doesn't, as a start of the session does: a process started again
 * on the same session holds none, and the person's list would lose a
 * row no key of theirs answered. Each is dated from when its act was
 * first held, says what it said and is counted as it was, so it is
 * the ask it was. None is let go for its age: a row stands until
 * they answer it or its session lowers it, and one held in the
 * evening is theirs to answer after a start the next day. One they
 * left is held as left and raises nothing. A row this process holds,
 * as after a reload, is left as it stands, but one a park lowered,
 * which stands again. A row of a process before this one waits
 * through any line typed in this one but a yes: on 18 December
 * four typed to such a row took nothing (typed-yes.ts).
 * A session that carries on from another, as after its log rolled
 * onto a fresh one, takes that one's rows first, named by `before`.
 * The file is written only where what stands differs from what it
 * said, so one that couldn't be read is left as it lies, and so is
 * one a row of which couldn't be said: the next start says it. One
 * left unwritten is dated from this start all the same, since a
 * file goes by how long nothing wrote to it and a session that
 * still starts is not gone. A
 * row this process held before keeps the time it has stood from, so
 * a park taken back holds the next park no longer. `row` gives
 * the wants and the clock, where they are not the session's own. The
 * session is named by its context, or by its id alone where an
 * answer that woke it asks before its start has said a context:
 * its rows are raised as that session whoever calls, since what
 * reads an inbox in a host stands in no session.
 */
export function raiseKeptRows(
	session: SessionRef,
	row: Pick<HeldRow, "wants" | "now"> = {},
	before?: string,
): void {
	const id = idOf(session);
	if (id === undefined) return;
	withSession(id, () => raiseKept(session, id, row, before));
}

/** Raise what the file of the session `id` names holds, as that session. */
function raiseKept(
	session: SessionRef,
	id: string,
	row: Pick<HeldRow, "wants" | "now">,
	before: string | undefined,
): void {
	const now = (row.now ?? Date.now)();
	const state = wanted(session);
	if (before !== undefined) takeKeptRows(before, id);
	const read = readKeptRows(id);
	const has = (key: string) => state.held.get(key);
	const raised = rowsToCome(row.wants ?? sessionWants(), session, read, has);
	let unsaid = false;
	for (const kept of read) {
		const has = state.held.get(kept.key);
		if (has !== undefined && (has.lower !== undefined || has.left)) continue;
		const { key, what, at } = kept;
		const typed = has?.typed ?? false;
		const words = wordsOf(kept);
		if (kept.left) {
			const { began: since, raised } = kept;
			const name =
				since === undefined || raised === undefined
					? {}
					: { name: { since, raised } };
			const left = { what, at, typed, row: words, ...name };
			state.held.set(key, leftAs(left, kept.line === true));
			continue;
		}
		const byLine = kept.back && kept.line ? { line: true as const } : {};
		try {
			const raised = raiseRow(
				session,
				key,
				what,
				at,
				{ ...words, typed, ...row, ...byLine },
				kept,
				true,
			);
			state.held.set(key, {
				what,
				at,
				typed,
				...raised,
				row: words,
				...(has === undefined
					? { stood: now }
					: has.stood === undefined
						? {}
						: { stood: has.stood }),
				...(kept.back ? { back: true as const } : {}),
				...byLine,
			});
		} catch {
			// A row that can't be said is left to be asked anew when its
			// act is next tried: the rest of the start goes on.
			unsaid = true;
		}
	}
	raised();
	const stands = rowsOf(state);
	if (!unsaid && !isDeepStrictEqual(stands, read)) writeKeptRows(id, stands);
	// Nothing written: the file is still of a session that started now.
	else touchKeptRows(id, now);
	sweepKeptRows(now, GONE_FOR_MS, id);
}

/**
 * The person typed `line`, a yes or not. A yes is their word for one
 * act alone, the first held that takes one ({@link yesTakes}),
 * however its row came to stand, or for none where they were asked
 * another thing since (`over`). Any other line ends the wait, but
 * of a row no window of this process told them of; an act that is
 * one ask ({@link HeldRow.asks}) is kept as left, and one left
 * awaits no yes after it. Answers what a yes took. Their line ends
 * each yes before it where it `ends` them: one that begins other
 * work or takes a yes back, not one that speaks to the run a yes
 * began. It is kept as theirs for its run ({@link theirRunEnded}).
 */
export function answerWanted(
	session: ExtensionContext,
	yes: boolean,
	line: { text: string; at: number },
	ends: boolean,
	over = false,
): string[] {
	const state = wanted(session);
	state.theirLine = line.text;
	if (ends) state.yeses.clear();
	const took: string[] = [];
	let answered = false;
	const first = yesTakes(session, line.at);
	// The last held first, so none behind is said as the one before it goes.
	for (const [key, held] of [...state.held].reverse()) {
		// A yes takes one act alone; another line ends no wait a start raised.
		if (yes ? over || key !== first : held.typed === false) continue;
		const oneAsk = held.row?.asks !== undefined;
		if (oneAsk && held.left) {
			// Left already, and one ask: their answer stands, but for the
			// one line after its session told them a yes takes it.
			if (held.awaits !== true) continue;
			state.held.set(key, { ...held, awaits: false });
			if (!yes) continue;
			state.yeses.set(key, {
				line: line.text,
				at: line.at,
				...(held.told === undefined ? {} : { asks: held.told }),
			});
			took.unshift(held.what);
			continue;
		}
		const left = oneAsk ? leftAs(held, true, line.text) : undefined;
		const shown = shownBy(held);
		held.lower?.();
		answered = true;
		if (yes || left === undefined) state.held.delete(key);
		else state.held.set(key, left);
		if (!yes) continue;
		state.yeses.set(key, { line: line.text, at: line.at, ...shown });
		took.unshift(held.what);
	}
	if (answered) keepRows(idOf(session), state);
	return took;
}

/**
 * The line that said the person's yes to the act `key`, while it
 * stands at `now`.
 */
export function yesTo(
	session: ExtensionContext,
	key: string,
	now: number,
): string | undefined {
	const yes = wanted(session).yeses.get(key);
	return yes !== undefined && now - yes.at <= YES_FOR_MS ? yes.line : undefined;
}

/**
 * The line that said their yes to the act `key`, where they were
 * shown or told another thing than `asks`, what the act asks now:
 * by a row that stood again after they left it, or by its session
 * before their next line. Such a yes is let go, since a yes of
 * theirs is never spent on more than they read, and the act is as
 * they left it, with no typed yes awaited. Nothing where their yes
 * stands, or none was given.
 */
export function yesToOtherWords(
	session: ExtensionContext,
	key: string,
	asks: string,
): string | undefined {
	const state = wanted(session);
	const yes = state.yeses.get(key);
	if (yes?.asks === undefined || yes.asks === asks) return undefined;
	state.yeses.delete(key);
	const left = state.held.get(key) ?? yes.left;
	if (left?.left === true) {
		state.held.set(key, { ...left, unshown: true });
		keepRows(idOf(session), state);
	}
	return yes.line;
}

/**
 * The line they typed that said the yes `line` names, or nothing
 * where it was given on a row.
 */
export function typedYes(line: string): string | undefined {
	return line.startsWith(ROW_LINE) ? undefined : line;
}

/**
 * The run under way in `session` has ended, so what it does from
 * here is on no line of theirs. An act refused as left in it awaits
 * their line where the run `told` them a yes takes it, by ending on
 * a reply, and none where it was stopped or failed.
 */
export function theirRunEnded(session: ExtensionContext, told: boolean): void {
	const state = wanted(session);
	delete state.theirLine;
	for (const [key, held] of state.held) {
		if (held.awaits === "soon") state.held.set(key, { ...held, awaits: told });
	}
}

/**
 * Have their next line, where a yes, take the act `key` though they
 * left it: once for each leaving, from the end of the run that
 * refuses it and tells them ({@link theirRunEnded}), and never
 * where no window stands, nor where what it asks now they were not
 * shown. `asks` is what it asks at this call, which is what its
 * session tells them and so what that yes is a yes to. Answers the
 * line that left it as `said`, where heard, or nothing where it
 * awaits no line from now.
 */
export function awaitTheirYes(
	session: ExtensionContext,
	key: string,
	asks?: string,
): { readonly said?: string } | undefined {
	const state = wanted(session);
	const held = state.held.get(key);
	if (held?.left !== true || held.typed === false) return undefined;
	if (held.awaits !== undefined || held.unshown) return undefined;
	state.held.set(key, {
		...held,
		awaits: "soon",
		...(asks === undefined ? {} : { told: asks }),
	});
	return held.said === undefined ? {} : { said: held.said };
}

/**
 * Stand the row of the act `key` again as it was, where they left
 * it and the session tries the act inside a run a line of theirs
 * began or came into, for their press. One a line they typed left
 * stands under the start and the count it had, so it is the ask it
 * was and nothing rings. One they left on its row stands under
 * that start a start's count past the one they answered, so the
 * press they gave is no answer to it and the bell reads it as the
 * ask said again; where nothing kept what it was known by, as a
 * row left before that was kept, it stays answered. Where either
 * asks another thing now, as `asked` says it, it stands with those
 * words and says first that it changed ({@link standChanged}), or
 * stays left where nothing kept its name, since other words under
 * a new count would ring; and one that said so when they left it,
 * asking the same since, says it no more, under the count it had.
 * Answers that line of theirs, or nothing where no row was stood.
 */
export function backForTheirPress(
	session: ExtensionContext,
	key: string,
	asked?: { readonly what: string; readonly row: HeldRow },
): string | undefined {
	const state = wanted(session);
	const held = state.held.get(key);
	const line = state.theirLine;
	const now = Date.now();
	if (line === undefined || held?.left !== true) return undefined;
	if (held.row === undefined || held.at <= now - HELD_FOR_MS) return undefined;
	const { what, at, name } = held;
	const pressed = held.line !== true;
	if (pressed && name === undefined) return undefined;
	const typed = held.typed !== false;
	if (
		asked?.row.asks !== undefined &&
		!asksTheSame(held, asked.what, asked.row.asks)
	) {
		if (name === undefined) return undefined;
		standChanged(session, key, name, asked.what, now, asked.row, held);
		return line;
	}
	// Words that say no more that it changed are other words: said
	// under the count it had, as one that changed is, and marked anew.
	const reworded = held.row.changed === true;
	const words = wordsOf(held.row, false);
	const known =
		name === undefined
			? {}
			: pressed && !reworded
				? { past: name.raised, began: name.since }
				: { raised: name.raised, began: name.since };
	const stands = reworded ? now : at;
	const raised = raiseRow(
		session,
		key,
		what,
		stands,
		{ ...words, typed },
		known,
	);
	state.held.delete(key);
	state.held.set(key, {
		what,
		at: stands,
		typed,
		...raised,
		row: words,
		stood: now,
		back: true,
		...lineOf(held),
	});
	keepRows(idOf(session), state);
	return line;
}

/**
 * How an act that goes ahead on their yes says what it went on, to
 * them: the `line` they typed, at `most` of it, or the row they
 * answered, since a row's yes was never typed.
 */
export function wentOn(line: string, most: number): string {
	return line.startsWith(ROW_LINE)
		? `on your yes to its row, ${line.slice(ROW_LINE.length)}`
		: `because you typed: "${line.slice(0, most)}"`;
}

/**
 * Lower the row of the act `key` and forget it was held, as what it
 * held is replaced by another: an answer to it is then taken by none.
 * With `what`, only where it is held as that and still waits on
 * their answer: a key several acts share is held for the one first
 * refused, and an act they left stays left. One whose row stands
 * again after they left it on its row is as they left it once
 * lowered: a session's call takes no answer of theirs away.
 */
export function dropWanted(
	session: ExtensionContext,
	key: string,
	what?: string,
): void {
	const state = wanted(session);
	const held = state.held.get(key);
	if (what !== undefined && (held?.what !== what || held.left)) return;
	if (held?.back) {
		state.held.set(key, leftAgain(held));
		held.lower?.();
		keepRows(idOf(session), state);
		return;
	}
	held?.lower?.();
	if (state.held.delete(key)) keepRows(idOf(session), state);
}

/**
 * Whether the act `key` waits in `session` on the person's word: held
 * for their yes, or left undone by them on its row.
 */
export function waitsOnWord(session: ExtensionContext, key: string): boolean {
	return wanted(session).held.has(key);
}

/**
 * Whether the person left the act `key` undone: on its row, or by a
 * line they typed that was no yes ({@link leftByTheirLine}).
 */
export function leftOnItsRow(session: ExtensionContext, key: string): boolean {
	return wanted(session).held.get(key)?.left === true;
}

/**
 * Whether the act `key` waits in `session` on a row raised for it
 * that the person has not answered: one a park lowered among them,
 * which stands again when the session wakes.
 */
export function heldOnRow(session: ExtensionContext, key: string): boolean {
	return rowRoseAt(session, key) !== undefined;
}

/**
 * When the act `key` was first held in `session` on the row it still
 * waits on, in ms: nothing where no row holds it, or they left it.
 */
export function rowRoseAt(
	session: ExtensionContext,
	key: string,
): number | undefined {
	const held = wanted(session).held.get(key);
	return held?.row !== undefined && held.left !== true ? held.at : undefined;
}

/**
 * Take `line`, a line of the person's own in `session`'s log that
 * whoever calls has read, as their answer at `now` to the act `key`
 * where a row they have not answered holds it: their `yes`, or their
 * leaving it undone. Its row is lowered. Answers whether one was.
 */
export function answeredInLine(
	session: ExtensionContext,
	key: string,
	line: string,
	now: number,
	yes: boolean,
): boolean {
	const state = wanted(session);
	const held = state.held.get(key);
	if (held === undefined || rowRoseAt(session, key) === undefined) return false;
	state.held.delete(key);
	if (yes) state.yeses.set(key, { line, at: now });
	else state.held.set(key, leftAs(held, true, line));
	held.lower?.();
	keepRows(idOf(session), state);
	return true;
}

/**
 * How one of the acts `keys` stands on a row of a session other than
 * `session`, by what that session's file keeps: "left" where the
 * person left it undone there, "waits" where it waits on them there,
 * and nothing where no other session keeps one.
 */
export function heldElsewhere(
	session: ExtensionContext,
	keys: readonly string[],
): "left" | "waits" | undefined {
	const row = keptElsewhere(keys, idOf(session));
	if (row === undefined) return undefined;
	return row.left ? "left" : "waits";
}

/**
 * Whether the row of the act `key` stands saying that what it asks
 * changed since they left it ({@link standChanged}): `typed` where
 * a line they typed left it, `pressed` where they left it on its
 * row, and nothing where it says no such thing.
 */
export function saysItChanged(
	session: ExtensionContext,
	key: string,
): "typed" | "pressed" | undefined {
	const held = wanted(session).held.get(key);
	if (held?.left === true || held?.row?.changed !== true) return undefined;
	return held.line ? "typed" : "pressed";
}

/** Whether the row of the act `key` stands again after they left it. */
export function standsAgain(session: ExtensionContext, key: string): boolean {
	const held = wanted(session).held.get(key);
	return held?.back === true && held.left !== true;
}

/**
 * Whether they left the act `key` and what it asks now they were
 * not shown: its returned row was lowered for asking another thing
 * in a run no line of theirs began, or their yes to it was let go.
 */
export function leftNotShown(session: ExtensionContext, key: string): boolean {
	const held = wanted(session).held.get(key);
	return held?.left === true && held.unshown === true;
}

/**
 * Whether the act `key` was left undone by a line the person typed
 * in the session's window that was no yes, and by no answer on its
 * row.
 */
export function leftByTheirLine(
	session: ExtensionContext,
	key: string,
): boolean {
	return wanted(session).held.get(key)?.line === true;
}

/**
 * Whether a row of `state` holds its session awake at `now`: one
 * that stands, and has stood less than half a day in this process,
 * since a session is kept awake for a row no longer than that.
 */
function rowHolds(state: Wanted, now: number): boolean {
	for (const held of state.held.values()) {
		if (held.lower === undefined) continue;
		if ((held.stood ?? held.at) > now - HELD_FOR_MS) return true;
	}
	return false;
}

/** How a reader of presences knows the row `name` names, where it says a time. */
function askOf(name: WantName | undefined): HeldAsk | undefined {
	const want = name === undefined ? undefined : heldWant(name.since);
	return name === undefined || want === undefined
		? undefined
		: { want, raised: name.raised };
}

/**
 * The rows of `state` an answer can still take, each as a reader of
 * presences knows it: those that stand, and with `resting` only
 * those lowered for a park. One they left, and one its wants gave no
 * name, is none.
 */
function asksOf(state: Wanted, resting: boolean): HeldAsk[] {
	const asks: HeldAsk[] = [];
	for (const held of state.held.values()) {
		if (held.row === undefined || held.left) continue;
		if (resting && held.lower !== undefined) continue;
		const ask = askOf(held.named?.() ?? held.name);
		if (ask !== undefined) asks.push(ask);
	}
	return asks;
}

/**
 * Lower each row `session` holds, as its park begins: a parked
 * session's process is gone, and a row it went on saying would be
 * answered by nothing. Each is named to `say` first, while it still
 * stands, so what says them outside names a row in the record before
 * the one that lacks it; then it is lowered, its act still held with
 * its row's words and its name. Its file keeps it, so the session's
 * wake, or the park taken back, raises it again as the ask it was
 * ({@link raiseKeptRows}).
 */
export function restRows(
	session: SessionRef,
	say: (held: HeldAsk[]) => void,
): void {
	const state = wanted(session);
	say(asksOf(state, false));
	let lowered = false;
	for (const [key, held] of [...state.held].reverse()) {
		if (held.lower === undefined) continue;
		const { lower, named, ...unraised } = held;
		const name = named?.();
		lower();
		state.held.set(key, { ...unraised, ...(name ? { name } : {}) });
		lowered = true;
	}
	if (lowered) keepRows(idOf(session), state);
}

/**
 * The rows `session` holds that a park lowered and nothing has
 * raised since, each as a reader of presences knows it: none once
 * its start, or the park taken back, has raised them.
 */
export function restingAsks(session: SessionRef): HeldAsk[] {
	return asksOf(wanted(session), true);
}

/**
 * What refuses a park of `session` while a row of its stands, given
 * each ask to park (lib/internal/session/park.ts): a parked session
 * says no row until it wakes, and until every reader of presences
 * keeps a row a parked session names ({@link restRows}) its row
 * would leave the person's list. A restart, and a park its wake
 * follows at once, go ahead: the session comes back raising its rows
 * again ({@link raiseKeptRows}). So does one whose rows have each
 * stood half a day. An ask lowers nothing: the park it allows may
 * not come. Read once, as the session starts, for the reason
 * {@link raiseRow} reads at the raise.
 */
export function rowsHoldPark(
	session: ExtensionContext,
	now: () => number = Date.now,
): (ask: unknown) => void {
	const state = wanted(session);
	const id = sessionKeyOf(session);
	return (ask) => {
		if (!isParkAsk(ask) || ask.session !== id) return;
		if (ask.restart === true || ask.goesOn === true) return;
		if (rowHolds(state, now())) ask.refusals.push(ROW_HOLDS);
	};
}

/**
 * Forget what `session` holds and was told yes to, as it becomes
 * another session. The file of the session it was is left as it
 * lies: that session's rows are its own, and stand again when it is
 * next started, or are taken by the session that carries on from it
 * ({@link raiseKeptRows}).
 */
export function forgetWanted(session: ExtensionContext): void {
	const state = wanted(session);
	for (const held of [...state.held.values()].reverse()) held.lower?.();
	state.held.clear();
	state.yeses.clear();
	delete state.theirLine;
}

/** An act a session holds for the person's word, as its session names it. */
export interface HeldAct {
	/** The name it is held under, which takes it back, and what it says is held. */
	readonly key: string;
	readonly what: string;
	/** Whether the person left it undone on its row. */
	readonly left: boolean;
}

/** An act taken back, and whether its session's file let it go. */
export interface TakenBack extends HeldAct {
	/** Set where the file still holds it, so a start may raise it again. */
	readonly kept?: true;
}

/**
 * What a refusal that holds the act `key` for the person's word adds,
 * so its session knows the door that takes it back: each session of
 * 16 December said it had no tool for it, and a door nobody is
 * pointed at changes nothing. The away tool is the door, as it is
 * for a call held while they are away (apply.ts).
 */
export function takeBackDoor(key: string): string {
	return `If it stops being wanted, or needs no word of theirs after all, take it back with the away tool (withdraw: "${key}", sent alone): that only stops asking them, and nothing is done or closed.`;
}

/** Each act `session` holds for the person's word, in the order it was held. */
export function heldActs(session: ExtensionContext): HeldAct[] {
	return [...wanted(session).held].map(([key, held]) => ({
		key,
		what: held.what,
		left: held.left === true,
	}));
}

/** The key of the first act held that a yes typed at `now` takes. */
export const yesTakes = (session: ExtensionContext, now: number) =>
	[...wanted(session).held].find(
		([, held]) =>
			held.at > now - HELD_FOR_MS &&
			(!held.left || (held.row?.asks !== undefined && held.awaits === true)),
	)?.[0];

/**
 * Take back the act `session` holds under `name`, as its session
 * does once it no longer wants it: its row is lowered and leaves the
 * session's file, so nothing asks the person for it and no start
 * raises it again. Nothing else happens: the act is not done, no
 * yes is given or ended, and an answer to the row is then taken by
 * none. On 16 December six sessions left rows asking for a yes to
 * acts they no longer wanted, having no call that said so. Only
 * what `session` holds itself is in reach, by its whole name, the
 * case of its letters aside. An act they left on its row stays as
 * left, since forgetting it would let the session ask anew what they
 * answered; so does one whose row stood again after they left it
 * ({@link backForTheirPress}), which is lowered and answered as
 * left. Answers the act as it was held, saying where the file
 * holds it still, or nothing where none is held under `name`.
 */
export function takeBackWanted(
	session: ExtensionContext,
	name: string,
): TakenBack | undefined {
	const held = heldActs(session);
	const asked = name.trim();
	const act =
		held.find((one) => one.key === asked) ??
		held.find((one) => one.key.toLowerCase() === asked.toLowerCase());
	if (act === undefined || act.left) return act;
	const back = wanted(session).held.get(act.key)?.back === true;
	dropWanted(session, act.key);
	if (back) return { ...act, left: true };
	const id = idOf(session);
	const kept =
		id === undefined || readKeptRows(id).some((row) => row.key === act.key);
	return kept ? { ...act, kept } : act;
}

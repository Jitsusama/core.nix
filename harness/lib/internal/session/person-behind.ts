/**
 * Whether a person is behind a session: whether what it does, it does
 * for somebody who asked it to.
 *
 * Asked where a session would act in the person's name, as a review
 * posted on a colleague's change is. The answer is of the session and
 * never of a line: what the person said, how they said it and by which
 * road it came are the session's to read, as they are for all its
 * other work. A gate that read their words for a phrase held reviews
 * they had asked for in other words, on other machines and a day
 * later, and asked them to type again each time.
 *
 * A person is behind a session where either holds:
 *
 * - its log holds a line of theirs, or the log it rolled from did
 *   (driven.ts, lib/mesh/own-window.ts): typed in its window or said
 *   to it from their launcher. Every turn the harness starts opens
 *   with its header, a spawn's and a sprout's first words too, so
 *   none of those is a line of theirs. Nor is the opening a cell's
 *   sprout left bare as a log's first line, before those words took
 *   the header ({@link ownLines}). What pi's command line handed
 *   it is whoever started pi's: a start writes what it was handed to
 *   the log ({@link START_HANDED}), so a pi started again by that log
 *   alone leaves the same words out. A roll says whether the person
 *   spoke in the log it left ({@link SPOKE_CARRY}). A line a page
 *   said is none either (lib/mesh/steer-whose.ts): a page proves no
 *   key of theirs, only the program that takes a page's words, so it
 *   starts the session's turn as their words and nothing is done in
 *   their name on it alone. What their writing holds back for their
 *   word still reads it ({@link personWroteIn}). The first words a
 *   pi host's open handed a conversation are its start's too, kept
 *   the same way, since the open is any process of the account's to
 *   make. Either start's words are theirs only where the machine's
 *   node vouches that their own login asked the start and typed
 *   them, which the log keeps ({@link START_ASKED});
 * - its node says the person asked its start (lib/mesh/started-own.ts):
 *   at their own machine, or of a session that said they were
 *   behind it as it asked. That last is a session's word about
 *   itself and goes one start and no further ({@link handsOn}): a
 *   session started for their work is one they are behind, and one
 *   that session starts is not. Asked of a pi of its own alone: a
 *   host's node speaks of the host's start and of no
 *   conversation's.
 *
 * A node speaks of the hold a process runs in, which a session
 * carried to another machine leaves. So a start keeps its node's
 * yes in its log, and a log that keeps one is read before a node is
 * asked, but in the strict sandbox (start-behind.ts).
 *
 * Never where the session runs for another's, as a subagent does, or
 * where its node says its start has no person (no-person.ts).
 *
 * Where nobody is, the reading says which way ({@link NoneBehind}):
 * its node said so, its node was not asked, or its node was asked and
 * has not said. Only the first is a word about the start. Until 16
 * December 2026 all three came back as one nothing, and a refusal
 * that rested on it said «nobody is behind this session» of a node
 * that had not answered.
 *
 * One reading asks the node once. A node that says the start is
 * still going is read as not having said: every run has waited such
 * a start out already, as the session began (no-person.ts), and a
 * hold its node keeps no line of says the same for good. Waited out
 * here as well, one post or one sprout in such a hold asked fifteen
 * times across three seconds, as a stand-in node counted it. A no is
 * kept by nobody, so the same call made again asks again. A start
 * first found still going is said as that, and whoever asked calls
 * again; found so for three seconds more it is read as a node that
 * will not say, or a session in a hold with no line would be told to
 * call again for good.
 *
 * A log from before starts were kept says nothing of its first words,
 * and a roll from before said only the mesh's mark, which counts a
 * start's words as a person's. Where a node can be asked who asked
 * the start, neither is read: such a log's first line is left out.
 *
 * What it is worth: a log is a file the session's own shell can write,
 * and a node's word is its reading of who asked at its socket. So this
 * is no proof of who asked, and what is done on it is written down
 * where the person can read it after
 * (lib/core/review/posting/posted.ts).
 */

import {
	hosted,
	type SessionRef,
	sessionSlot,
} from "../../core/session/index.ts";
import { lineSha } from "../../mesh/line-need.ts";
import { drivenBeforeRoll } from "../../mesh/own-window.ts";
import {
	type BehindSaid,
	behindStart,
	type PersonAsked,
	type SaidBehind,
	STARTED_GOING_MS,
} from "../../mesh/started-own.ts";
import { RESUMED_TEXT } from "../../mesh/steer.ts";
import { isPageLine } from "../../mesh/steer-whose.ts";
import {
	type StartMark,
	startTheirs,
	type WasStartedAnswer,
} from "../../mesh/typed-mark.ts";
import { workerSocket } from "../../mesh/worker-socket.ts";
import { namedToStarter } from "../quest/sessions/kept-seed.ts";
import { isRecord } from "../record.ts";
import type { NamedModel, TypedLine } from "./asked-models.ts";
import { isPersonsOwnText, userTextOf } from "./driven.ts";
import { type StartWords, startWords, takeStartWords } from "./first-prompt.ts";
import { openedTheirs, openedWith } from "./first-prompt-slot.ts";
import { noPersonHere } from "./no-person.ts";
import { cellSproutOpens } from "./own-lines.ts";
import { rolledFrom } from "./rollover.ts";
import { personLastWroteAt } from "./said-line.ts";
import { behindBy, keepsNoStart, startBehindIn } from "./start-behind.ts";

/** The log entry that keeps what a command line handed a session. */
export const START_HANDED = "session-start-handed";

/**
 * The log entry that keeps what a session's node said of its start's
 * first text, asked once (lib/mesh/typed-mark.ts): the text's sum,
 * which answer came, and the mark where one did.
 */
export const START_ASKED = "session-start-asked";

/** What a roll carries of whether the person spoke in the log it left. */
export const SPOKE_CARRY = "person-spoke";

/**
 * What a roll carries where the log it left held a line of the
 * person's that only {@link personWroteIn} counts: one a page said.
 */
export const WROTE_CARRY = "person-wrote";

/** Who is behind a session, by what says so. */
export type Behind =
	| {
			/** Its log holds a line of theirs, or the log it rolled from did. */
			readonly by: "line";
	  }
	| {
			/** Its node says they asked its start. */
			readonly by: "start";
			/** The machine whose node said so. */
			readonly from: string;
			/** The cell that said they were behind it as it asked the start. */
			readonly cell?: string;
			/** Which of their own programs asked, where a node proved one. */
			readonly surface?: string;
			/** Read from the session's log, which kept a node's word of its start. */
			readonly kept?: true;
	  };

/** Why a reading names nobody behind a session. */
export type NoneBehind =
	| {
			/** Its node answered, and its answer names nobody. */
			readonly node: "said-none";
			/** It says the start has no person, whoever asked it. */
			readonly unattended?: true;
	  }
	| {
			/** Its node was not asked. */
			readonly node: "not-asked";
			/**
			 * Why not: the session runs for `another's`, it is `hosted`,
			 * or its machine names `no-socket` to ask a node at.
			 */
			readonly why: "another's" | "hosted" | "no-socket";
	  }
	| {
			/** Its node was asked and has not said who asked the start. */
			readonly node: "no-answer";
			/** Why it has not, in words that stand after a colon. */
			readonly why: string;
			/**
			 * It says the start is still going, so the same ask a moment
			 * later may be answered.
			 */
			readonly going?: true;
	  };

/** What {@link personBehind} answers: who is behind, or why nobody is. */
export type BehindRead =
	| { readonly behind: Behind }
	| { readonly behind?: undefined; readonly none: NoneBehind };

/** The most of a node's reason kept, as one line. */
const MOST_WHY = 200;

/** `why` as one line of no more than {@link MOST_WHY}. */
const oneLine = (why: string): string =>
	why.replace(/\s+/g, " ").trim().slice(0, MOST_WHY);

/** What is said of a start still going, after a colon. */
const STILL_GOING =
	"its node says its start is still going, so it has not said who asked it";

/**
 * What is said of a start its node has called still going for longer
 * than a start is given, after a colon.
 */
const GOING_FOR_GOOD = `its node has said for more than ${STARTED_GOING_MS / 1000} s that its start is still going, which a hold it keeps no line of says for good`;

/** Why nobody is behind, by which way a node named nobody. */
function noneOf(said: Exclude<BehindSaid, { who: unknown }>): NoneBehind {
	if (said.none === "nobody") return { node: "said-none" };
	if (said.none === "unattended") {
		return { node: "said-none", unattended: true };
	}
	if (said.none === "going") {
		return { node: "no-answer", why: STILL_GOING, going: true };
	}
	return { node: "no-answer", why: oneLine(said.why) };
}

/** What is said of a node not asked, by why it was not. */
const NOT_ASKED: Record<
	Extract<NoneBehind, { node: "not-asked" }>["why"],
	string
> = {
	"another's":
		"Nobody is behind this session: it runs for another session, as a subagent does, so its node was not asked who asked its start, and its log is not read for a line of the person's.",
	hosted:
		"Nothing says a person is behind this session: its log holds no line of theirs, and its node was not asked who asked its start, since it runs under a pi host, whose node speaks of the host's start and of no conversation's.",
	"no-socket":
		"Nothing says a person is behind this session: its log holds no line of theirs, and no node was asked who asked its start, since this machine names no worker socket to ask one at.",
};

/**
 * Why nobody is read as behind a session, in plain words: which of
 * the three it is, so that what rests on the reading never says a
 * node said no where it was not asked or has not answered.
 */
export function noneBehindSaid(none: NoneBehind): string {
	if (none.node === "not-asked") return NOT_ASKED[none.why];
	if (none.node === "said-none") {
		return none.unattended
			? "Nobody is behind this session: its node says its start has no person."
			: "Nobody is behind this session: its log holds no line of the person's, and its node says neither that they asked its start nor that the session that asked it said they were behind it.";
	}
	return none.going
		? `Whether a person is behind this session is not read yet: its log holds no line of theirs, and ${none.why}.`
		: `Whether a person is behind this session could not be read: its log holds no line of theirs, and its node did not say who asked its start: ${none.why}.`;
}

/**
 * Whether who is behind a session is its own to say with a start it
 * asks: its log holds a line of theirs, or they asked its start
 * themselves. Where a cell stands between them and its start, by
 * saying they were behind it, the word ends here. Nothing counts the starts between a session and a line of
 * theirs, so a word that passed from each to the next would let
 * every session grown from one line act in their name.
 */
export function handsOn(behind: Behind | undefined): boolean {
	return (
		behind !== undefined && (behind.by === "line" || behind.cell === undefined)
	);
}

/** How long a session's node gets to say who asked its start. */
const NODE_WITHIN_MS = 3_000;

/**
 * Ask the node at `socket` once who is behind this process's start,
 * giving a start it says is still going no time.
 */
export const askedOnce = (socket: string): Promise<BehindSaid> =>
	behindStart(socket, NODE_WITHIN_MS, 1, 0);

/** What a session keeps of its node's word, for its life in this process. */
export interface Kept {
	/** The node's word of who is behind the start, once it said one. */
	start?: PersonAsked | SaidBehind;
	/** When a reading first found the node saying the start still goes. */
	goingSince?: number;
}

/** What `session` keeps of its node's word, made empty where it keeps none. */
export function kept(session: SessionRef): Kept {
	return sessionSlot<Kept>("pi:person-behind", session, () => ({}));
}

/** The socket of the node that can say who asked this pi's start. */
export function nodeToAsk(env: NodeJS.ProcessEnv): string | undefined {
	return hosted() ? undefined : workerSocket(env);
}

/**
 * What pi's command line handed this process's start. A pi host's
 * command line is the host's own launch line and no conversation's
 * words, so a hosted process was handed none.
 */
export function commandLine(): readonly string[] {
	return hosted() ? [] : process.argv.slice(2);
}

/** What a start kept of the words it was handed, and by which road. */
export interface Handed extends StartWords {
	/**
	 * They are the first words a pi host's open handed a conversation,
	 * and not a command line's: words nobody vouched, which may be the
	 * person's all the same.
	 */
	readonly open?: true;
}

/** What each {@link START_HANDED} entry of `branch` keeps, oldest first. */
export function handedIn(branch: readonly unknown[]): Handed[] {
	return branch.flatMap((entry) => {
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== START_HANDED ||
			!isRecord(entry.data)
		) {
			return [];
		}
		const { first, files, later, open } = entry.data;
		return [
			{
				...(typeof first === "string" ? { first } : {}),
				files: files === true,
				later: Array.isArray(later)
					? later.filter((words) => typeof words === "string")
					: [],
				...(open === true ? { open } : {}),
			},
		];
	});
}

/**
 * What a session's node said of its start's first text, as the log
 * keeps it under {@link START_ASKED}.
 */
export function startAskedSaid(
	sha: string,
	answer: WasStartedAnswer,
): Record<string, unknown> {
	return {
		sha,
		answer: answer.kind,
		...(answer.kind === "marked" ? answer.mark : {}),
		...(answer.kind === "refused" ? { why: oneLine(answer.why) } : {}),
	};
}

/** What each {@link START_ASKED} entry of `branch` keeps, oldest first. */
function askedIn(branch: readonly unknown[]): Record<string, unknown>[] {
	return branch.flatMap((entry) =>
		isRecord(entry) &&
		entry.type === "custom" &&
		entry.customType === START_ASKED &&
		isRecord(entry.data)
			? [entry.data]
			: [],
	);
}

/**
 * Whether the log `branch` keeps its node's word of the first text
 * with the sum `sha`, whatever the word was: a node answers for a
 * start once, so a start made again on the log asks no more.
 */
export function startAskedOf(branch: readonly unknown[], sha: string): boolean {
	return askedIn(branch).some((said) => said.sha === sha);
}

/** A start's first text its node vouched as the person's: its sum and the mark. */
interface Vouched extends StartMark {
	readonly sha: string;
}

/**
 * Each start of `branch` whose first text its node vouched as the
 * person's, oldest first: a {@link START_ASKED} entry that keeps a
 * mark whole, saying they typed the words.
 */
function vouchedIn(branch: readonly unknown[]): Vouched[] {
	return askedIn(branch).flatMap((said) => {
		const { sha, answer, surface, at, typed } = said;
		if (typeof sha !== "string" || answer !== "marked") return [];
		if (typeof surface !== "string" && surface !== null) return [];
		if (typeof at !== "number" || !Number.isSafeInteger(at)) return [];
		if (typeof typed !== "boolean") return [];
		const mark = startTheirs({ kind: "marked", mark: { surface, at, typed } });
		return mark === undefined ? [] : [{ sha, ...mark }];
	});
}

/**
 * What a start writes under {@link START_HANDED} to the log `branch`,
 * or nothing where the log keeps the same already: the words the
 * command line `args` handed it, or in a pi host, told no `args`, the
 * first words its open handed `session`, said as an open's. A log
 * that holds no message yet is written a start that handed nothing
 * too, which says its first line was no start's; one begun before
 * starts were kept is written none.
 */
export function startHandedFor(
	branch: readonly unknown[],
	args?: readonly string[],
	session?: SessionRef,
): Handed | undefined {
	const opened = args === undefined ? openedWith(session) : undefined;
	const handed: Handed =
		opened === undefined
			? startWords(args ?? commandLine())
			: { first: opened, files: false, later: [], open: true };
	const kept = handedIn(branch);
	const fresh = !branch.some(
		(entry) => isRecord(entry) && entry.type === "message",
	);
	const words = handed.first !== undefined || handed.later.length > 0;
	if (!(words || (fresh && kept.length === 0))) return undefined;
	const same = JSON.stringify(handed);
	return kept.some((start) => JSON.stringify(start) === same)
		? undefined
		: handed;
}

/** A log entry that is a line of the person's own, with its words. */
export interface OwnLine {
	readonly entry: unknown;
	readonly text: string;
}

/**
 * The person's own lines in the log `branch`, oldest first. A line
 * `args`, pi's command line, handed it is whoever started pi's and is
 * none of theirs, nor is one an earlier start wrote down as handed,
 * nor one a page said. With `unsure`, the lines that may be theirs
 * are read as theirs too: a page's, and the first words a pi host's
 * open handed the session, which nobody vouched. A start's
 * words are theirs all the same where the log keeps its node's vouch
 * of their sum ({@link vouchedIn}). With `doubted`, said where a node
 * can be asked of the start, a log that keeps no start has its first
 * line left out.
 *
 * The sentence the harness writes for a resume with no words is none
 * of theirs either, as the lines they said leave it out
 * (said-line.ts): it stands under no header, and any process of the
 * account can lay a pause and a resume in a session's inbox, so a
 * session they never typed in would read as theirs by it.
 *
 * Nor is the opening a cell's sprout left bare as the log's first
 * line under no header (own-lines.ts), whatever start the log keeps:
 * it is the node's prose of a cell's ask, which nobody typed. On 18
 * December a cell sprouted three days before, carried since into a pi
 * host where no node is asked, was twice refused its own end as a
 * session the person wrote in, by that line alone. Only the first
 * such line is the sprout's: the same words after it are somebody's.
 * One that says the person sprouted the session is read as before,
 * and one its node vouched is theirs, as any start's is.
 */
export function ownLines(
	branch: readonly unknown[],
	args: readonly string[],
	doubted: boolean,
	unsure = false,
): OwnLine[] {
	const kept = handedIn(branch);
	const starts = [
		startWords(args),
		...kept.filter((start) => !(unsure && start.open)),
	];
	const vouched = new Set(vouchedIn(branch).map((start) => start.sha));
	const handed = (text: string, opens: boolean): boolean =>
		((opens && cellSproutOpens(text)) ||
			starts.some((start) =>
				takeStartWords({ ...start, later: [...start.later] }, text),
			)) &&
		!vouched.has(lineSha(text));
	const unread = doubted && kept.length === 0;
	let opens = true;
	return branch.flatMap((entry) => {
		const text = userTextOf(entry);
		if (text === undefined || !isPersonsOwnText(text)) return [];
		if (text === RESUMED_TEXT) return [];
		const first = opens;
		opens = false;
		return (first && unread) ||
			(!unsure && isPageLine(text)) ||
			handed(text, first)
			? []
			: [{ entry, text }];
	});
}

/** The words of {@link ownLines}, oldest first. */
function personsLines(
	branch: readonly unknown[],
	args: readonly string[],
	doubted: boolean,
	unsure = false,
): string[] {
	return ownLines(branch, args, doubted, unsure).map((line) => line.text);
}

/**
 * Whether a node can be asked who asked the start of a pi whose
 * environment is `env`, so that a log of its that keeps no start is
 * doubted: what {@link personSpokeIn} and its kin read by when told
 * nothing else.
 */
export function startDoubted(env: NodeJS.ProcessEnv = process.env): boolean {
	return nodeToAsk(env) !== undefined;
}

/**
 * When the person last wrote a line of their own in the log `branch`,
 * read as {@link personSpokeIn} reads its lines, so whatever marks
 * when they spoke and whatever asks whether they are behind the
 * session never say otherwise: `at` as that entry is dated, left out
 * where its date can't be read, and nothing where the log holds no
 * line of theirs. What a roll says of the log it left is not read.
 *
 * A start's first text its node vouched dates it too, by the node's
 * clock, where it is the later: a session reads the words of a start
 * its node made under the start's header, so the log holds them as no
 * line of theirs, and the vouch alone says when they wrote them.
 */
export function personLastSpoke(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = startDoubted(),
): { readonly at?: number } | undefined {
	const lines = ownLines(branch, args, doubted);
	const started = vouchedIn(branch).map((start) => start.at);
	if (lines.length === 0 && started.length === 0) return undefined;
	const wrote = personLastWroteAt(lines.map((line) => line.entry));
	const dated = wrote === undefined ? started : [wrote, ...started];
	return dated.length === 0 ? {} : { at: Math.max(...dated) };
}

/**
 * Whether `text`, a line pi reads now, is one {@link personSpokeIn}
 * will read as the person's own once the log holds it: theirs by how
 * it opens, and none `args`, pi's command line, handed this start,
 * nor, in a pi host, the first words its open handed `session`, until
 * its node vouches those. A line typed later in a start's very words
 * is left out too, as it is when the log is read. A cell's sprout's
 * opening is left out there by its place as well, which a line read
 * now has none of: here it is a start's only by what handed it.
 */
export function personSpeaksNow(
	text: string,
	args: readonly string[] = commandLine(),
	session?: SessionRef,
): boolean {
	if (!isPersonsOwnText(text)) return false;
	if (text === openedWith(session)) return openedTheirs(session);
	return !takeStartWords(startWords(args), text);
}

/**
 * The newest line of the person's own that the log `branch` holds
 * after its first `place` entries, with the entry that holds it, read
 * as {@link personSpokeIn} reads the whole of it: nothing where they
 * wrote none there.
 */
export function personsNewestAfter(
	branch: readonly unknown[],
	place: number,
	args: readonly string[] = commandLine(),
	doubted: boolean = startDoubted(),
): OwnLine | undefined {
	const before = new Set(branch.slice(0, place));
	return ownLines(branch, args, doubted)
		.filter(({ entry }) => !before.has(entry))
		.at(-1);
}

/**
 * The person's own lines in the log `branch` with when each was
 * typed, oldest first, read as {@link personSpokeIn} reads them and
 * dated as {@link personLastSpoke} dates one, in whole milliseconds.
 * A line whose entry's date can't be read is left out, since nothing
 * says when it was typed.
 */
export function personsTypedLines(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = startDoubted(),
): TypedLine[] {
	return ownLines(branch, args, doubted).flatMap(({ entry, text }) => {
		const at = personLastWroteAt([entry]);
		return at === undefined || at < 0 ? [] : [{ text, at: Math.trunc(at) }];
	});
}

/**
 * The newest line of the person's own in the log `branch`, read as
 * {@link personSpokeIn} reads one; none where it holds none, as in a
 * session only its node vouches for.
 */
export function personsNewestLine(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = startDoubted(),
): string | undefined {
	return personsLines(branch, args, doubted).at(-1);
}

/**
 * Whether the person wrote a line of their own in the log `branch`
 * after its first `place` entries, read as {@link personSpokeIn} reads
 * the whole of it.
 */
export function personSpokeAfter(
	branch: readonly unknown[],
	place: number,
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): boolean {
	return (
		personsLines(branch, args, doubted).length >
		personsLines(branch.slice(0, place), args, doubted).length
	);
}

/**
 * Whether the log `branch` holds a line of the person's own, or rolled
 * from one that did. With `doubted`, a roll that said no word of its
 * own says nothing.
 */
export function personSpokeIn(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): boolean {
	if (personsLines(branch, args, doubted).length > 0) return true;
	const rolled = rolledFrom(branch)?.carried[SPOKE_CARRY];
	if (typeof rolled === "boolean") return rolled;
	return !doubted && drivenBeforeRoll(branch);
}

/**
 * Whether the person wrote in the log `branch`, a line a page said
 * and the first words a pi host's open handed it, unvouched, among
 * theirs: {@link personSpokeIn}, or such a line there or in the
 * log it rolled from. Read only where their writing holds something
 * back for their word, as a hypha's seal is held, and never where it
 * lets something go in their name: a page's line and an open's
 * words may be theirs, and unsure is theirs to decide.
 */
export function personWroteIn(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): boolean {
	return (
		personSpokeIn(branch, args, doubted) ||
		personsLines(branch, args, doubted, true).length > 0 ||
		rolledFrom(branch)?.carried[WROTE_CARRY] === true
	);
}

/**
 * What a roll or a held log carries of `branch` under
 * {@link SPOKE_CARRY} and, only where a page's line or an open's
 * unvouched words are all it holds of the person's, under
 * {@link WROTE_CARRY}.
 */
export function spokeCarry(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): Record<string, boolean> {
	const spoke = personSpokeIn(branch, args, doubted);
	const wrote = !spoke && personWroteIn(branch, args, doubted);
	return { [SPOKE_CARRY]: spoke, ...(wrote ? { [WROTE_CARRY]: true } : {}) };
}

/** What {@link personBehind} reads a session by. */
export interface BehindReads {
	/** The session's log, as pi holds it. */
	readonly branch: readonly unknown[];
	/** The session's environment, which names its node's socket. */
	readonly env?: NodeJS.ProcessEnv;
	/** Pi's command line. */
	readonly args?: readonly string[];
	/** Ask a node, once, who is behind this process's start. */
	readonly ask?: (socket: string) => Promise<BehindSaid>;
}

/**
 * Who is behind `session`, or why nobody is read as behind it: no
 * line of the person's in its log and no word of its node that they
 * asked its start. The node is asked once. Its yes is kept for the
 * session's life in this process; anything else is kept by nobody
 * and asked again by the next reading, since a node may answer late.
 */
export async function personBehind(
	session: SessionRef,
	reads: BehindReads,
): Promise<BehindRead> {
	const env = reads.env ?? process.env;
	if (env.SUBAGENT_RUN_ID) {
		return { none: { node: "not-asked", why: "another's" } };
	}
	if (noPersonHere()) return { none: { node: "said-none", unattended: true } };
	const socket = nodeToAsk(env);
	if (personSpokeIn(reads.branch, reads.args, socket !== undefined)) {
		return { behind: { by: "line" } };
	}
	const state = kept(session);
	if (state.start === undefined) {
		// What an earlier start kept of its node's word, before the node
		// here is asked: carried, the session runs in a hold nobody asked.
		// A strict session's log may hold a stranger's doing, so it reads none.
		const logged = keepsNoStart(env) ? undefined : startBehindIn(reads.branch);
		if (logged !== undefined) return { behind: logged };
		if (socket === undefined) {
			const why = hosted() ? "hosted" : "no-socket";
			return { none: { node: "not-asked", why } };
		}
		const ask = reads.ask ?? askedOnce;
		const said = await Promise.resolve()
			.then(() => ask(socket))
			.catch(
				// A node that can't be asked says nothing of who asked.
				(error: unknown): BehindSaid => ({
					none: "silent",
					why: `its node couldn't be asked, ${error instanceof Error ? error.message : String(error)}`,
				}),
			);
		if (!("who" in said)) {
			if (said.none !== "going") return { none: noneOf(said) };
			state.goingSince ??= Date.now();
			return Date.now() - state.goingSince < STARTED_GOING_MS
				? { none: noneOf(said) }
				: { none: { node: "no-answer", why: GOING_FOR_GOOD } };
		}
		state.start = said.who;
	}
	return { behind: behindBy(state.start) };
}

/** A session's log as a kept seed is read from it: its entries, and whose it is. */
export interface SeedsLog {
	readonly entries: readonly unknown[];
	readonly id: string;
}

/**
 * The log of `session` a kept seed is read from, or nothing where it
 * has none to read: a context handed to a tool outside a session, as
 * a fleet's own callers hand one, holds no session manager.
 */
export function seedsLogOf(session: {
	readonly sessionManager?: {
		readonly getEntries?: () => readonly unknown[];
		readonly getSessionId?: () => string;
	};
}): SeedsLog | undefined {
	const manager = session.sessionManager;
	if (!(manager?.getEntries && manager.getSessionId)) return undefined;
	return { entries: manager.getEntries(), id: manager.getSessionId() };
}

/** A log that holds no line, so only a node's word of the start is read. */
const NO_LINES: readonly unknown[] = [];

/**
 * The models the person named to the session that asked `session`'s
 * start, as the seed its `log` keeps says them, where its node says
 * a person is behind that start: they asked it, or the cell that
 * asked said they were behind it. A seed is whoever started pi's to
 * write and a log its session's shell's, and a model gate is a gate
 * on the person's money, so a seed alone names nothing: not in a
 * session only a line in its log speaks for, since that line is no
 * word of the start the seed came with, nor where its node was not
 * asked or has not said, nor in one that runs for another's.
 *
 * The node's word is read as {@link personBehind} reads it, with
 * every refusal of its own, over a log of no lines. The node is
 * asked only where the seed names a model, and a session with no
 * `log` to read keeps no seed.
 */
export async function namesStartCarried(
	session: SessionRef,
	log: SeedsLog | undefined,
	reads: Pick<BehindReads, "env" | "ask"> = {},
): Promise<readonly NamedModel[]> {
	if (log === undefined) return [];
	const named = namedToStarter(log.entries, log.id);
	if (named.length === 0) return [];
	const read = await personBehind(session, { ...reads, branch: NO_LINES });
	return read.behind?.by === "start" ? named : [];
}

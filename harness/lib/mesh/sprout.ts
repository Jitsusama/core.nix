/**
 * Sprouting a cell from inside pi: new work fed in as words or a link,
 * started by the node as a session of its own, tied to the cell that
 * asked.
 *
 * It asks through `mycelium sprout` rather than the node's socket, as
 * the rest of node.ts does, because the program judges the folder on
 * this machine's disk before it asks, falls back to a plain start on an
 * older node, and is what the launcher and a terminal ask through, so
 * pi starts work exactly as they do. Its JSON answer is the node's own
 * reply, read as a start's is (node.ts).
 *
 * A session a worker's account runs reaches its node through the worker
 * socket, and the program asks less of it there: its words, a folder, a
 * machine beside its own and a name for the start, never the cell it
 * comes from, which its node knows. What begins is a lane, answered by
 * its hold and its machine alone.
 *
 * Every start is asked under a name, at either socket, so the same
 * ask made twice joins the start it began. A mycelium whose node's
 * own socket takes none refuses the name before it asks any node, and
 * the answer says so (`unnamed`), for its asker to ask under none.
 */

import { createHash, randomBytes } from "node:crypto";
import { homedir } from "node:os";
import { isRecord } from "../internal/record.ts";
import {
	START_PATIENCE_MS,
	type StartAnswer,
	startedFrom,
	unreadAnswer,
} from "./node.ts";
import { nodesMycelium } from "./nodes-program.ts";
import { type Ran, type RunProgram, runProgram } from "./run-program.ts";
import { NOTHING_SHOWN, replyIn, shownLines } from "./shown-line.ts";
import {
	ASKED_WITHOUT,
	type LeftOut,
	leftByNode,
	MADE_AS_FLAG,
} from "./sprout-left-out.ts";
import {
	hyphaArguments,
	TAKES_NO_HYPHA,
	takesNoHypha,
} from "./sprout-ramus.ts";
import {
	keysRefused,
	nodeIsOlder,
	TAKES_NO_TOLERATE,
	TOLERATE_FLAG,
	tolerateArguments,
} from "./sprout-tolerates.ts";

export { type Ran, type RunProgram, runProgram };

/** New work to sprout, as the person or the session says it. */
export interface Sprouting {
	/** The work: a link alone, or words. */
	readonly words: string;
	/** The repository's folder it works in; mycelium finds one otherwise. */
	readonly folder?: string;
	/**
	 * The machine it starts on, by its node's name; otherwise this one,
	 * or wherever the node places what it `needs`.
	 */
	readonly on?: string;
	/** The cell it comes from, by address, which its quest is tied to. */
	readonly from?: string;
	/**
	 * What the machine it starts on must be, in the node's words, such as
	 * `cloud`: said only where it names no machine, since a start on a
	 * named one is placed nowhere.
	 */
	readonly needs?: readonly string[];
	/**
	 * The keys of the taints its work tolerates, which its node judges:
	 * each goes as said, and the start is never asked without them
	 * (sprout-tolerates.ts).
	 */
	readonly tolerates?: readonly string[];
	/**
	 * A name for this one start, given again when asking again after no
	 * answer came, so a start already beginning is joined, not begun
	 * twice. It is passed on wherever it is given: a worker's socket
	 * takes one with or without a machine, and a mycelium whose node's
	 * own socket takes none says so before anything is asked.
	 */
	readonly once?: string;
	/**
	 * A worker's session asks: one that reaches its node through the
	 * worker socket. Mycelium refuses its whole ask where it names the
	 * cell it comes from, since its node ties the lane to the session's
	 * own cell itself.
	 */
	readonly worker?: boolean;
	/**
	 * The session's word that the person is behind it
	 * (lib/internal/session/person-behind.ts), said with each start it
	 * makes while that holds by a line of theirs or a start they asked
	 * themselves. A node keeps it beside its own reading of the hold
	 * that asked, and the session started reads the person as behind
	 * it too, a word it hands on to no start of its own.
	 */
	readonly behind?: true;
	/**
	 * The models the person named in lines they typed to the session,
	 * each with when (lib/internal/session/asked-models.ts): its word
	 * alone, which the session started takes as their naming only
	 * where its node says a person is behind its start. None is said
	 * as no list at all.
	 */
	readonly personsModel?: readonly { model: string; at: number }[];
	/**
	 * The fence its session's commands must run in, where its asker
	 * says one: only the strict one, for work that reads or runs what a
	 * stranger wrote. It can only tighten what the node would declare,
	 * and it is never left out to get a start: a mycelium that takes
	 * no such word begins nothing.
	 */
	readonly fence?: "strict";
	/**
	 * The cell that asks, by address, where a cell and not the person
	 * does, as a need's own words do: the session started is told that
	 * cell sprouted it, its words a peer's. Said only at a node's own
	 * socket, which otherwise tells every session the person sprouted
	 * it; a worker's node knows who asks. A mycelium or a node from
	 * before the word starts nothing, since the same start without it
	 * would be told as the person's ({@link BEFORE_ASKER}).
	 */
	readonly asker?: string;
	/**
	 * The id its session makes its hypha under, minted by its asker so
	 * the cell's address, the id's tag, can be said before the session
	 * stands. Only for a start that makes a hypha of its own; where it
	 * never left, the answer says so (sprout-left-out.ts).
	 */
	readonly madeAs?: string;
	/** The kind of work handed over, which its machine reads a model from (sprout-kind.ts). */
	readonly kind?: string;
	/**
	 * The hypha its session extends, making none, by that hypha's id: a
	 * ramus its asker germinated for the piece (sprout-ramus.ts). It
	 * goes in place of the id a hypha would be made under, since
	 * mycelium takes one or the other.
	 */
	readonly quest?: string;
	/**
	 * Asks that the machine its lane lands on be given that hypha to
	 * write before anything starts there, or nothing starts: said at a
	 * worker's socket alone, since a node's own refuses the word.
	 */
	readonly give?: true;
}

/**
 * Why nothing began where this machine's mycelium, or its node, is
 * from before a sprout said a cell asks it.
 */
export const BEFORE_ASKER =
	"this machine's mycelium is from before a sprout could say that a cell asks it and not the person (--asker), so nothing was started: the same start without the word would tell its session the person asked";

/** The fences a node declares for a start, as its answer says them. */
const DECLARED = ["none", "fence", "strict"] as const;

/** A fence a node declared for a lane's start. */
export type DeclaredFence = (typeof DECLARED)[number];

/** A lane a worker's sprout began: its machine, and its hold there. */
export interface Lane {
	readonly machine: string;
	/** The id its holder keeps it by there. */
	readonly held: string;
	/**
	 * The fence its node declared for its start, which the machine that
	 * begins the lane runs it in or refuses: the asking node's word of
	 * what it asked, and none of that machine's. Left out where the
	 * answer says none, as a node's from before it said one.
	 */
	readonly fence?: DeclaredFence;
}

/** A start that didn't begin, or may have, and why. */
type Unstarted = Extract<StartAnswer, { readonly ok: false }>;

/** What a sprout comes to: a start's answer, or the lane a worker's began. */
export type SproutAnswer =
	| (Extract<StartAnswer, { readonly ok: true }> & LeftOut)
	| ({ readonly ok: true; readonly sprouted: Lane } & LeftOut)
	| (Unstarted &
			LeftOut & {
				/**
				 * The name it was asked under, where mycelium took one and ran:
				 * whatever it came to, its ask may have reached the node, and
				 * only an ask under this name is sure to begin no second lane.
				 */
				readonly under?: string;
				/**
				 * This machine's mycelium refused the name itself, before it
				 * asked any node, as one whose node's own socket takes none
				 * does: nothing began, and the same start asked under no name
				 * begins no second.
				 */
				readonly unnamed?: true;
				/**
				 * No node was asked anything: mycelium never ran, or refused
				 * the ask itself before it asked one, so nothing began.
				 */
				readonly nothingAsked?: true;
				/**
				 * Its node is from before a sprout said what it tolerates and
				 * refused the whole ask, so nothing began: the reason is the
				 * command's words whole, and the start is asked no other way,
				 * since without its keys it is another start.
				 */
				readonly toleratesUnread?: true;
			});

/**
 * Whether `text` has the shape of a name: a start's, a hold's or a
 * machine's. A far machine's words and a model's are said on to
 * mycelium and into a conversation only in this shape.
 */
export function shapedAsName(text: string): boolean {
	return /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u.test(text);
}

/** How many random bytes tell one start's name from another's. */
const NAME_BYTES = 4;

/**
 * The shape of a name {@link freshName} gives, as a pattern's source:
 * what a room's tree cut under such a name is told by
 * (lib/internal/reload/sprout-tree.ts).
 */
export const FRESH_NAME = `sprout-\\d{1,16}-[0-9a-f]{${NAME_BYTES * 2}}`;

/** A name no other start has, shaped as mycelium shapes its own. */
export function freshName(): string {
	return `sprout-${Date.now()}-${randomBytes(NAME_BYTES).toString("hex")}`;
}

/** How many hex digits of a call's hash stand where a fresh name's time does. */
const CALL_DIGITS = 12;

/**
 * The name of the start that `session`'s tool call `call` asks: the
 * same for the same call, so a call made twice joins the start it
 * began, and another's for any other. It is drawn from a hash of the
 * two in the shape of {@link FRESH_NAME}, a number and then letters,
 * since a far machine tells a start's tree by that shape and a
 * call's own id may hold what no name does.
 */
export function callsName(session: string, call: string): string {
	const drawn = createHash("sha256")
		.update(`${session}\n${call}`)
		.digest("hex");
	const number = Number.parseInt(drawn.slice(0, CALL_DIGITS), 16);
	const letters = drawn.slice(CALL_DIGITS, CALL_DIGITS + NAME_BYTES * 2);
	return `sprout-${number}-${letters}`;
}

/**
 * How long `mycelium sprout` has: the node's own start patience, and a
 * little beside it for the program to judge the folder and say so.
 */
export const SPROUT_PATIENCE_MS = START_PATIENCE_MS + 10_000;

/**
 * How long a worker's sprout has, since it may land on a machine
 * beside its own, named or placed there by its node. That
 * machine cuts a tree of its own before the lane starts: on 7 December
 * such starts answered in 44 to 50 s where the tree's repository was
 * warm and in about three minutes where it was cold, past what a start
 * here has, so a cold one was told as answering nothing.
 */
export const BESIDE_PATIENCE_MS = 5 * 60_000;

/**
 * The most characters of mycelium's own words a refusal says: the lines
 * it wrote on stderr as they show (shownLines), the cause first and any
 * hint last, since what it relays may come from a node or a peer.
 */
const MOST_SAID = 500;

/**
 * What a run asked under `name` wrote on stderr, without the line
 * mycelium says before it asks the node: what the ask waits on and how
 * to ask again under that name, which every answer here says itself,
 * and whose length would cost a failed run's quote its cause. Only a
 * line mycelium wrote itself, opening with those words and this name,
 * is left out; one that relays them, or names another start, stays.
 */
function pastAsking(stderr: string, name: string): string {
	const asking = `mycelium sprout: asking the node under the name ${name}. `;
	const lines = stderr.split("\n");
	const at = lines.findIndex((line) => line.startsWith(asking));
	return at < 0 ? stderr : lines.filter((_, index) => index !== at).join("\n");
}

/**
 * What a sprout that may have started says to do where it was asked
 * under no name to join it by, so another ask starts a second cell.
 */
const LOOK_FIRST =
	"look for it in the launcher's Agents before asking again, since another ask starts a second cell";

/**
 * The same from a worker's session asked under no name: its machine has
 * no launcher, and what it can look at is the mesh, which a lane joins
 * as it starts.
 */
const LOOK_ON_THE_MESH =
	"look for it on the mesh before asking again, since another ask begins a second lane";

/** The name `sprouting` is asked under, where it is given one. */
function nameOf(sprouting: Sprouting): string | undefined {
	return sprouting.once?.trim() || undefined;
}

/** How a mycelium says its node's own socket takes no name for a start. */
const TAKES_NO_NAME = "--once names a sprout a worker's session asks";

/**
 * Whether `ran` is this machine's mycelium refusing the name
 * `sprouting` was asked under at its node's own socket: its own
 * refusal, made before any node is asked, so it wrote no answer and
 * nothing can have begun. The same words in a node's answer, or in a
 * run that was cut short, are no such refusal.
 */
function tookNoName(ran: Ran, sprouting: Sprouting): boolean {
	return (
		nameOf(sprouting) !== undefined &&
		sprouting.worker !== true &&
		ran.code !== null &&
		ran.code !== 0 &&
		ran.timedOut !== true &&
		ran.stopped !== true &&
		replyIn(ran.stdout) === undefined &&
		ran.stderr
			.split("\n")
			.some((line) => shownLines(line, MOST_SAID).includes(TAKES_NO_NAME))
	);
}

/**
 * What a named start whose answer can't be read says to do: asked again
 * under its name it would join the same lane and be answered the same,
 * so it is sent to look, not round again.
 */
const LOOK_NOT_AGAIN =
	"look for it on the mesh before asking again, since an ask under the same name would be answered the same";

/**
 * What a sprout of `sprouting` that may have started says to do, or one
 * whose answer came and is `unread`.
 */
function lookFirst(sprouting: Sprouting, unread = false): string {
	const name = nameOf(sprouting);
	if (name && unread) return LOOK_NOT_AGAIN;
	if (name) {
		return `ask again under its name, ${name}, which joins the ${sprouting.worker ? "lane" : "start"} if it began and begins no second`;
	}
	return sprouting.worker ? LOOK_ON_THE_MESH : LOOK_FIRST;
}

/** How long `mycelium sprout` has to answer for `sprouting`. */
function patienceFor(sprouting: Sprouting): number {
	return sprouting.worker ? BESIDE_PATIENCE_MS : SPROUT_PATIENCE_MS;
}

/**
 * The arguments `mycelium sprout` is run with: its answer as JSON, each
 * named value joined to its flag by `=`, each need under a flag of its
 * own, each key its work tolerates likewise, and the words after
 * `--`, so no value a model writes that opens with a dash starts an
 * option. A worker's session names no cell it comes from. The session's word
 * that the person is behind it goes as a flag alone, and the models
 * they named to it as one list in JSON, neither beside the cell
 * that asks, which mycelium refuses its word with. The id its
 * hypha is made under goes after the cell that asks, whose refusal
 * by a mycelium from before both starts nothing, and never beside a
 * hypha named for its session to extend, which goes in its place.
 */
export function sproutArguments(sprouting: Sprouting): string[] {
	const named = (flag: string, value: string | undefined): string[] =>
		value?.trim() ? [`${flag}=${value.trim()}`] : [];
	const asker = sprouting.worker ? [] : named("--asker", sprouting.asker);
	// A name and a time and nothing beside, as a node reads each.
	const models = sprouting.personsModel?.map(({ model, at }) => ({
		model,
		at,
	}));
	return [
		"sprout",
		"-o",
		"json",
		// First of its flags: a parser names the first word it doesn't
		// know, so a mycelium from before this one refuses it by name
		// whatever else it doesn't know.
		...named(FENCE_FLAG, sprouting.fence),
		...named(
			"--in",
			sprouting.folder?.trim().replace(/^~(?=\/|$)/u, homedir()),
		),
		...named("--on", sprouting.on),
		...(sprouting.worker ? [] : named("--from", sprouting.from)),
		...asker,
		...named("--once", nameOf(sprouting)),
		...(hyphaArguments(sprouting) ?? named(MADE_AS_FLAG, sprouting.madeAs)),
		...named("--kind", sprouting.kind),
		...(sprouting.needs ?? []).flatMap((need) => named("--need", need)),
		...tolerateArguments(sprouting.tolerates),
		...(sprouting.behind && asker.length === 0 ? ["--behind"] : []),
		...(models?.length && asker.length === 0
			? [`--persons-model=${JSON.stringify(models)}`]
			: []),
		"--",
		sprouting.words.trim(),
	];
}

/**
 * Sprouts `sprouting` as asked from `cwd`, answering where it started and
 * how to join it, or why it didn't, in mycelium's or the node's words.
 */
export async function sprout(
	sprouting: Sprouting,
	cwd: string,
	run: RunProgram = runProgram,
	signal?: AbortSignal,
): Promise<SproutAnswer> {
	const unasked = refusedUnasked(sprouting);
	if (unasked) return { ok: false, reason: unasked, nothingAsked: true };
	const patience = patienceFor(sprouting);
	const asks = (asked: Sprouting) =>
		run(nodesMycelium(), sproutArguments(asked), {
			cwd,
			timeoutMs: patience,
			...(signal ? { signal } : {}),
		});
	const { ran, left } = await askedAsTaken(sprouting, asks);
	const never = neverRan(ran, cwd);
	if (never) return { ok: false, reason: never, nothingAsked: true };
	// Its parser's refusal of the hypha named: nothing began, and the
	// start is never asked naming a hypha its machine isn't given.
	if (takesNoHypha(sprouting, (flag) => knowsNo(flag, ran))) {
		return { ok: false, reason: TAKES_NO_HYPHA, nothingAsked: true };
	}
	// Its parser refused before any node was asked, so nothing began;
	// the start is never asked again without its fence, and no name
	// goes back to ask again under.
	if (sprouting.fence && knowsNo(FENCE_FLAG, ran)) {
		return { ok: false, reason: TAKES_NO_FENCE, nothingAsked: true };
	}
	// Its parser's refusal, or its node's of the key: neither began a
	// lane, and the start is never asked again without the word.
	if (sprouting.asker !== undefined && beforeAsker(ran)) {
		return { ok: false, reason: BEFORE_ASKER, nothingAsked: true };
	}
	// Its parser's refusal, or the command's word that its node is
	// from before the keys: neither began a lane, and a start that
	// says a key is never asked without it.
	if (sprouting.tolerates?.length) {
		if (knowsNo(TOLERATE_FLAG, ran)) {
			return { ok: false, reason: TAKES_NO_TOLERATE, nothingAsked: true };
		}
		const older = nodeIsOlder(replyIn(ran.stdout));
		if (older) return { ok: false, reason: older, toleratesUnread: true };
	}
	const answer = answered(ran, sprouting, patience);
	if (answer.ok) return { ...answer, ...left };
	if (tookNoName(ran, sprouting)) return { ...answer, unnamed: true };
	// It ran, so its ask may be with the node whatever it came to: its name
	// goes back, since a fresh one would begin a lane beside one it began.
	const name = nameOf(sprouting);
	return { ...answer, ...left, ...(name ? { under: name } : {}) };
}

/** The flag mycelium takes a sprout's fence under. */
const FENCE_FLAG = "--fence";

/** Why a start asked strict began nothing on a mycelium from before the word. */
const TAKES_NO_FENCE =
	"this machine's mycelium takes no fence on a sprout, so nothing was asked and nothing began: a start asked strict is never begun looser. Ask again once this machine's mycelium takes --fence, or start it where a strict session can be asked for";

/**
 * Asks `sprouting` through `asks` with as many of the words a sprout
 * is asked once more without ({@link ASKED_WITHOUT}) as this
 * machine's mycelium takes, answering the last run and what was left
 * out. A word its parser turns away is taken out and the same start
 * asked again, as it would have been before a session said that
 * word: the parser refuses before any node is asked, so no lane can
 * have begun. What mycelium's own asking again of a node from before
 * a word left out is said too.
 */
async function askedAsTaken(
	sprouting: Sprouting,
	asks: (asked: Sprouting) => Promise<Ran>,
): Promise<{ ran: Ran; left: LeftOut }> {
	let asked = sprouting;
	let ran = await asks(asked);
	let left: LeftOut = {};
	for (;;) {
		const now = asked;
		const word = ASKED_WITHOUT.find(
			(one) => now[one.key] !== undefined && knowsNo(one.flag, ran),
		);
		if (word === undefined) break;
		const { [word.key]: _left, ...plain } = now;
		asked = plain;
		left = { ...left, [word.left]: true };
		ran = await asks(asked);
	}
	return { ran, left: { ...left, ...leftByNode(asked, ran.stderr) } };
}

/** The codes a parser's refusal ends with: clap's own, and mycelium's. */
const PARSER_REFUSED: readonly number[] = [2, 64];

/**
 * Whether `ran` is this machine's mycelium saying it knows no `flag`:
 * its parser's own refusal, which ends before anything is asked of a
 * node. A mycelium from before a flag would otherwise refuse every
 * start a session made with it, where the same start without began.
 *
 * Mycelium draws that refusal itself: it ends with 64 and opens the
 * line with a mark of its own, where clap's bare one ends with 2 and
 * opens `error:`. Only clap's was read until 14 December, a shape no
 * mycelium wrote, so the word was never taken out and a session
 * whose mycelium was from before `--behind` began nothing. The mark
 * is read as any one word, since a build draws it as it can.
 */
function knowsNo(flag: string, ran: Ran): boolean {
	const refusal = `unexpected argument '${flag}'`;
	return (
		ran.code !== null &&
		PARSER_REFUSED.includes(ran.code) &&
		ran.timedOut !== true &&
		ran.stopped !== true &&
		// The parser's own line, not the same words quoted further in.
		ran.stderr.split("\n").some((line) => {
			const shown = shownLines(line, MOST_SAID);
			return [shown, shown.replace(/^\S+ /u, "")].some((said) =>
				said.startsWith(refusal),
			);
		})
	);
}

/**
 * Whether `ran` is a mycelium, or the node it asked, from before a
 * sprout said a cell asks it: the parser's refusal of the flag, or
 * the node's answer that it knows no such field, which it gives
 * before it starts anything.
 */
function beforeAsker(ran: Ran): boolean {
	if (knowsNo("--asker", ran)) return true;
	return ran.stdout
		.split("\n")
		.some(
			(line) => refusedByNode(line) && line.includes("unknown field `asker`"),
		);
}

/** Why `sprouting` is refused here before mycelium is asked, if it is. */
function refusedUnasked(sprouting: Sprouting): string | undefined {
	if (!sprouting.words.trim()) {
		return "a sprout needs words or a link to start from";
	}
	const misshapen = keysRefused(sprouting.tolerates);
	if (misshapen) return misshapen;
	const on = sprouting.on?.trim();
	if (!(on && /^~(?:\/|$)/u.test(sprouting.folder?.trim() ?? ""))) {
		return undefined;
	}
	// ~ here is this machine's home, which another's may not be; and a
	// machine beside a worker's takes a folder only within its checkout.
	return sprouting.worker
		? `name the folder as a path within the repository on ${on}, since a machine beside this one takes no ~ and no path from its root`
		: `name the folder in full as it is on ${on}, since ~ is read as this machine's home`;
}

/** Why mycelium never ran from `cwd`, where `ran` says it didn't. */
function neverRan(ran: Ran, cwd: string): string | undefined {
	if (ran.noFolder) {
		return `this session's folder, ${cwd}, is gone, so mycelium can't run from it`;
	}
	if (ran.missing) {
		return "mycelium isn't installed here, so nothing can be sprouted";
	}
	if (ran.neverRan) {
		return `mycelium sprout couldn't be started here (${ran.neverRan}), so nothing was sprouted`;
	}
	return undefined;
}

/**
 * A node's own `answer`, with what to do next added where it says the
 * ask was sent on and went unanswered, so the lane may have begun.
 */
function told(answer: SproutAnswer, then: string): SproutAnswer {
	return answer.ok || !answer.mayLand
		? answer
		: { ...answer, reason: `${answer.reason}${then}` };
}

/** What a run of `mycelium sprout` for `sprouting` that `ran` came to. */
function answered(
	ran: Ran,
	sprouting: Sprouting,
	patience: number,
): SproutAnswer {
	const look = lookFirst(sprouting);
	const said = shownLines(ran.stderr, MOST_SAID);
	// What it said before it was cut off is kept: asked under no name,
	// mycelium names the start itself and says so before it waits, the
	// one line that says how to ask again and begin nothing twice.
	const aside = said ? ` (${said})` : "";
	if (ran.timedOut) {
		return {
			ok: false,
			reason: `mycelium sprout answered nothing within ${patience / 1000} s${aside}, so ${look}`,
			mayLand: true,
		};
	}
	if (ran.stopped) {
		return {
			ok: false,
			reason: `the turn was stopped before mycelium sprout answered${aside}, so ${look}`,
			mayLand: true,
		};
	}
	const line = replyIn(ran.stdout);
	// A failed run whose last line isn't the node's JSON says why on
	// stderr, which beats saying its stdout can't be read.
	const then = `${aside}, so ${look}`;
	if (ran.code === 0) {
		return startedOrMayLand(
			line,
			ran.stdout,
			then,
			`${aside}, so ${lookFirst(sprouting, true)}`,
		);
	}
	if (ran.code === null) {
		// What it wrote before the signal counts only when it says started
		// or refused; anything else is a run cut short.
		const answer = line ? answeredBy(line) : undefined;
		if (answer && (answer.ok || (line && refusedByNode(line)))) {
			return told(answer, then);
		}
		// Ended by a signal nobody here sent, as the OOM killer's: its ask
		// may already be with the node.
		return {
			ok: false,
			reason: `mycelium sprout was ended before it answered${aside}, so ${look}`,
			mayLand: true,
		};
	}
	// What it said of why it failed: asked under a name, all but the line
	// it says before it asks, so that line alone counts as saying nothing.
	const name = nameOf(sprouting);
	const wrote = name ? pastAsking(ran.stderr, name) : ran.stderr;
	const why = shownLines(wrote, MOST_SAID);
	// Its JSON counts only where it says started or refused; any other,
	// a bare number say, beats nothing stderr says of why it failed.
	const answer = line ? answeredBy(line) : undefined;
	if (answer && (answer.ok || (line && refusedByNode(line)) || !why)) {
		return told(answer, then);
	}
	// Quoted as written, since unreadAnswer cleans it, and cleaned twice
	// its lines would read as one, cut where its last should show.
	if (!why && shownLines(ran.stdout, 1)) return unreadAnswer(ran.stdout);
	return {
		ok: false,
		reason:
			why ||
			`mycelium sprout ended with ${ran.code ?? "no code"} and said ${wrote.trim() || ran.stdout.trim() ? NOTHING_SHOWN : "nothing"}`,
	};
}

/**
 * What a sprout that ended well answered: started, or the node's own
 * refusal, else a reply this harness can't read, which may still have
 * started a cell, so the model is told `unread`: what mycelium said
 * beside it and what to do before asking again. A refusal saying the
 * ask was sent on and went unanswered is told `then` likewise. With no
 * `line`, every line of its `stdout` that shows is quoted (shownLines),
 * or it says whether it wrote nothing, or nothing shown.
 */
function startedOrMayLand(
	line: string | undefined,
	stdout: string,
	then: string,
	unread: string,
): SproutAnswer {
	const answer = line
		? answeredBy(line)
		: shownLines(stdout, 1)
			? unreadAnswer(stdout)
			: {
					ok: false as const,
					reason: `mycelium sprout ended with 0 and said ${stdout.trim() ? NOTHING_SHOWN : "nothing"}`,
				};
	if (answer.ok || (line && refusedByNode(line))) return told(answer, then);
	return {
		ok: false,
		reason: `${answer.reason}${unread}`,
		mayLand: true,
	};
}

/**
 * A sprout's answer read: the lane a worker's sprout began, which the
 * node answers as `Ok.Sprouted` with its hold and its machine and no
 * more, each taken only in a name's shape, else what a start's answer
 * reads as (node.ts). The fence it says its node declared is kept
 * where it is one a node declares, and any other word is no fence.
 * What the judging or a flow refused, `{"Refused": {"code", "why"}}`,
 * is read as a node's refusal is: its `why` as it shows, and nothing
 * began, since each such refusal is made before a start is asked.
 */
function answeredBy(line: string): SproutAnswer {
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Not JSON, which a start's reader says it can't read.
	}
	const lane =
		isRecord(reply) && isRecord(reply.Ok) ? reply.Ok.Sprouted : undefined;
	if (
		isRecord(lane) &&
		typeof lane.machine === "string" &&
		typeof lane.held === "string" &&
		shapedAsName(lane.machine) &&
		shapedAsName(lane.held)
	) {
		const fence = DECLARED.find((kind) => kind === lane.fence);
		return {
			ok: true,
			sprouted: {
				machine: lane.machine,
				held: lane.held,
				...(fence ? { fence } : {}),
			},
		};
	}
	const why = whyRefused(reply);
	if (why === undefined) return startedFrom(line);
	return {
		ok: false,
		reason:
			shownLines(why, MOST_SAID) ||
			`the node refused and said ${NOTHING_SHOWN}`,
		nothingStarted: true,
	};
}

/** The `why` of what `reply` says was refused as `{"Refused"}`, where it says one in words. */
function whyRefused(reply: unknown): string | undefined {
	const refused = isRecord(reply) ? reply.Refused : undefined;
	return isRecord(refused) && typeof refused.why === "string"
		? refused.why
		: undefined;
}

/**
 * Whether `line` is the node's own refusal, `{ "Err": ... }`, or what
 * the judging or a flow refused, `{ "Refused": ... }` with its why.
 */
function refusedByNode(line: string): boolean {
	try {
		const reply: unknown = JSON.parse(line);
		if (whyRefused(reply) !== undefined) return true;
		return isRecord(reply) && typeof reply.Err === "string";
	} catch {
		// Not JSON, so not the node's refusal.
		return false;
	}
}

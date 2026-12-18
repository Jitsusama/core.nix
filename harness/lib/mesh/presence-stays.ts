/**
 * What a presence says of why its session stays on the machine it was
 * started on: a sentence its starter gave as it started it, the cell
 * that gave it and when the session took it, or nothing.
 *
 * A machine a person sits at sends its idle sessions to cloud
 * machines, and what kept one there was a line in that machine's own
 * list, written after the session stood. Twice on 18 December 2026
 * the line came after the harm: a session started on a laptop for
 * work only the laptop serves was carried off, and its work stood
 * still until the line was live. Whoever starts such a session knows
 * it stays as it starts it, so the start says so, in one sentence of
 * the starter's own, and the session says it in its presence from
 * its first word, where whatever sends sessions away reads it before
 * it asks a first carry.
 *
 * The word is of one session on one machine, given once, at its
 * start, by whoever started it:
 *
 * - **How it comes.** A starter on the session's own machine, or one
 *   that has a node hold a pi for it, leaves the word in that pi's
 *   environment ({@link STAYS_VARIABLE}), as a realm's choice goes
 *   (presence-realm.ts). A node that sprouts a session says it in
 *   the seed, which the session's start reads (`stays`,
 *   lib/internal/quest/sessions/sprout-seed.ts). No tool sets it
 *   after the start.
 * - **How long it stands.** Through a reload, read from the presence
 *   the same process said, and through every other way back into
 *   the same session on its machine, read from the session's own
 *   log, which keeps the word it took with the machine it took it on
 *   (stays-kept.ts). A way back in a new process is counted again
 *   against the bound, and takes the word up untold where the
 *   machine still has room. A carry's arrival reads an entry another
 *   machine kept, and says nothing: the word was for that machine
 *   alone.
 * - **How many.** No more than {@link MOST_STAYING} live sessions on
 *   a machine stay by a start's word, whatever realm each is of. The
 *   session's own start counts them, on the machine itself, so no
 *   starter elsewhere and no fenced command passes the bound: those
 *   the machine says are there, as everything that counts sessions
 *   asks it (liveness.ts), so one whose process died saying nothing
 *   holds no place. It is read once a run, with no lock, so two
 *   starts in the same moment can each count the other out, and a
 *   fifth then stands until one ends.
 * - **Where it means nothing.** On a worker machine, which is made
 *   to be emptied: a session that stayed there by a word would keep
 *   a machine nobody sits at from ever being let go.
 *
 * What stands against it: the word is the session's own to say, as
 * what its carry leaves is, so a session whose commands run in no
 * fence can write one into its own presence. Such a session can
 * refuse every carry already. And a harness from before this word
 * reads past a seed's `stays` in silence, so a session started by
 * one stays by nothing and is carried as any other; a session
 * reloaded into such a harness says no word until one that knows it
 * is laid again, which reads it from the session's log.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import type { Owner } from "../core/process/process.ts";
import { isAddress } from "./address.ts";
import { oneLine } from "./one-line.ts";
import { sameRun } from "./presence-run.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/**
 * The variable a starter says its word in, on the pi it starts alone.
 *
 * A node reads a held spawn that sets it as a new pi only where its
 * value keeps the shape it knows, of which mycelium holds a copy of
 * its own (`says_why_it_stays`, mycelium/src/node/starts/new_pi.rs):
 * one JSON object of `why`, a line of 1 to {@link WHY_MOST}
 * characters that holds a letter, and at most `by` beside it, a
 * cell's address. A change to that shape goes into mycelium first,
 * or the start it rides reads as no new pi and is refused.
 */
export const STAYS_VARIABLE = "PI_SESSION_STAYS";

/**
 * What pi's own events carry a start's word under, from whatever
 * reads a seed to whatever keeps the session's presence.
 */
const STAYS_GIVEN = "mesh-stays-given";

/** The most characters of a why, as a node holds a sprout's to. */
export const WHY_MOST = 240;

/** The most live sessions on one machine that stay by a start's word. */
export const MOST_STAYING = 4;

/**
 * What a tool that starts a session says of the word to whoever
 * starts one, after the tool's own first word. The why is the
 * starter's own sentence: one that quoted a line the person typed
 * would carry it wherever the session's presence is read. Every
 * session sends it on every turn, in two tools' words, so it says
 * only what a starter acts on: the bounds are said by the refusal
 * that holds one and by what the started session is told.
 */
export const STAYS_SAID =
	"why the session it starts stays on the machine it starts on, in a sentence of your own quoting nothing the person typed; only for work that machine alone can do. The session is told whether the word was taken";

/** Why a session stays where it started, as its presence says it. */
export interface Stays {
	/** The starter's own sentence, on one line. */
	readonly why: string;
	/**
	 * The cell that gave the word, by its address. Missing where no
	 * cell is named as its giver, and then the why may be a line the
	 * person typed: whatever hands a presence on says such a why's
	 * length and never its words.
	 */
	readonly by?: string;
	/** When the session took the word, as an ISO time in UTC. */
	readonly at: string;
}

/** What a presence says of why its session stays. */
export interface StaysSaid {
	/**
	 * Why its session stays on the machine it was started on: the same
	 * through a reload and each way back into the session there.
	 * Missing where its start gave no word, where the word wasn't
	 * taken, on any machine it was carried to, and from a peer whose
	 * harness says none.
	 */
	readonly stays?: Stays;
}

/** What a start hands on: the sentence, and the cell that gives it. */
export interface StaysGiven {
	readonly why: string;
	readonly by?: string;
}

/**
 * `value` as a why, on one line, or nothing where it isn't one: no
 * text, none left once it is on one line, no letter in it, or more
 * than {@link WHY_MOST} characters, which is cut nowhere, since half
 * a sentence says another thing.
 */
export function whyOf(value: unknown): string | undefined {
	if (typeof value !== "string") return undefined;
	const line = oneLine(value);
	return line.length <= WHY_MOST && /\p{L}/u.test(line) ? line : undefined;
}

/** `value` as a giver's address, or nothing where it is no cell's. */
function giverOf(value: unknown): string | undefined {
	return typeof value === "string" && isAddress(value) ? value : undefined;
}

/** `value` as what a start hands on, or nothing where its why is none. */
export function staysGivenOf(value: unknown): StaysGiven | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const said = value as Record<string, unknown>;
	const why = whyOf(said.why);
	const by = giverOf(said.by);
	if (why === undefined) return undefined;
	return by === undefined ? { why } : { why, by };
}

/** The word a start gave `session`, as pi's own events carry it. */
export interface StaysGivenSaid {
	readonly session: string;
	readonly given: StaysGiven;
}

/** Say the word `session`'s start gave, read from its seed. */
export function sayStaysGiven(
	bus: Pick<EventBus, "emit"> | undefined,
	session: string,
	given: StaysGiven,
): void {
	const said: StaysGivenSaid = { session, given };
	bus?.emit(STAYS_GIVEN, said);
}

/** Hear each start's word as it is said. Returns a disposer. */
export function onStaysGiven(
	bus: Pick<EventBus, "on">,
	listener: (said: StaysGivenSaid) => void,
): () => void {
	return bus.on(STAYS_GIVEN, (data) => {
		if (typeof data !== "object" || data === null) return;
		const { session, given } = data as Record<string, unknown>;
		const read = staysGivenOf(given);
		if (typeof session === "string" && read !== undefined) {
			listener({ session, given: read });
		}
	});
}

/** What a presence read from disk says of why it stays, held to its shape. */
export function staysSaid(one: Record<string, unknown>): StaysSaid {
	const given = staysGivenOf(one.stays);
	if (given === undefined) return {};
	const at = zonedTimeOf((one.stays as Record<string, unknown>).at);
	return at === undefined ? {} : { stays: { ...given, at } };
}

/** A session's own environment, as a start reads and changes it. */
interface StartEnvironment {
	get(name: string): string | undefined;
	delete(name: string): void;
}

/**
 * The word the starter of this run left in `env`, taken out of it so
 * nothing the session starts inherits it, or nothing where none was
 * left. One out of shape reads as none and is told to `misshapen`,
 * once, since it is gone from `env` after.
 */
export function takeStays(
	env: StartEnvironment,
	misshapen?: (said: string) => void,
): StaysGiven | undefined {
	const said = env.get(STAYS_VARIABLE);
	if (said === undefined) return undefined;
	env.delete(STAYS_VARIABLE);
	let read: unknown;
	try {
		read = JSON.parse(said);
	} catch {
		// No JSON at all, which is out of shape like any other.
		read = undefined;
	}
	const given = staysGivenOf(read);
	if (given === undefined) misshapen?.(said);
	return given;
}

/**
 * What a starter puts in the environment of the pi it starts so its
 * session stays for `why`, given by the cell `by` where one starts it;
 * nothing where `why` is no sentence.
 */
export function staysHandedOn(
	why: unknown,
	by: string | undefined,
): Readonly<Record<string, string>> {
	const given = staysGivenOf({ why, by });
	return given === undefined ? {} : { [STAYS_VARIABLE]: JSON.stringify(given) };
}

/** What of the presence a start finds says why its session stays. */
interface Before extends StaysSaid {
	readonly state?: string;
	readonly ended?: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
}

/** The session a peer is made for, and its process. */
interface Starting {
	readonly session: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
}

/**
 * Why a peer made for `at` stays where no start gives it a word now:
 * what `before`, the presence it starts from, said, where the
 * process that said it is the one making this peer and the session
 * it said it of has not ended. So a reload says the word on, as does
 * a log rolled over in the process that rolled it.
 *
 * Any other way back is a new run, which the bound is counted for
 * again: what makes the peer reads the word from the session's own
 * log and settles it (stays-kept.ts), and a peer made with nothing
 * that does says none. A presence a node wrote of the session on
 * another machine names no process here, so a session carried here
 * stays by nothing.
 */
export function staysKept(
	before: Before | undefined,
	at: Starting,
): Stays | undefined {
	return before?.ended === undefined && sameRun(before, at.owner)
		? before?.stays
		: undefined;
}

/** A live session on this machine that stays by its start's word. */
export interface Staying extends Stays {
	/** The address it signs with. */
	readonly address: string;
}

/** What a start is told came of the word it gave. */
export type StaysSettled =
	| { readonly stays: Stays }
	/** Not taken, and why, for the session to be told. */
	| { readonly untaken: string };

/**
 * One staying session as a refusal names it: its address and who
 * gave its word. Its why is another session's to say and may quote
 * what that session was told, so only its length is said here.
 */
function named(one: Staying): string {
	return `${one.address} (by ${one.by ?? "no cell named"}, a why of ${one.why.length} characters)`;
}

/**
 * What comes of `given` on `machine` at `now`: taken, as the session's
 * presence says it from here on, or not, saying why and what the
 * session does about it. Not taken on a worker machine (`room`), nor
 * where `staying`, the other live sessions here that stay by a
 * start's word, already number {@link MOST_STAYING}.
 */
export function staysSettled(
	given: StaysGiven,
	on: {
		readonly machine: string;
		readonly room: boolean;
		readonly staying: readonly Staying[];
		readonly now: Date;
	},
): StaysSettled {
	const giver = given.by ?? "whoever started it";
	if (on.room) {
		return {
			untaken: `${on.machine} is a cloud machine, where no session stays by a start's word, so this session is carried from it as any other. Its start said it stays, and why: tell ${giver} now that the word was not taken here, and that only a start on a machine the person sits at takes one.`,
		};
	}
	if (on.staying.length >= MOST_STAYING) {
		return {
			untaken: `${on.machine} already has ${on.staying.length} sessions that stay by a start's word, the most it takes: ${on.staying.map(named).join(", ")}. So this session's word was not taken, and it is carried from ${on.machine} as any other. Tell ${giver} now: its work stays here only once one of those has ended and it is started again, or once ${on.machine}'s own list of the hyphae that stay names its hypha.`,
		};
	}
	return { stays: { ...given, at: on.now.toISOString() } };
}

/** What a session is told once, as its start's word is taken. */
export function staysTold(stays: Stays, machine: string): string {
	return `This session stays on ${machine}: its start said so${stays.by === undefined ? "" : `, by ${stays.by}`}, and why (${stays.why}). Its presence says so from now on, for whatever ${machine} runs to send its idle sessions away to read before it asks one to go, and this session refuses a carry a node or another cell orders. It is one of at most ${MOST_STAYING} that stay so, and the word stands only here: ask a carry of yourself once the work no longer needs ${machine}.`;
}

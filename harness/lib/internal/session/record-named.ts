/**
 * A held pi naming, while it runs, the command that carries its record
 * on, so one begun again that nobody asked to end comes back to the
 * same conversation.
 *
 * A hold starts its program again with the command it was first given
 * unless it was named another. Until 16 December a pi named one only
 * as it ended by its own code: at a park, at a start made again for a
 * laid harness, and at a quit nobody asked for. One killed, or whose
 * machine was begun again, before any of those ran came back as its
 * first command says: on a new record, saying its seed a second time.
 * So it names the command as soon as it has a record to carry on, at
 * its first run's end and at each start on a record.
 *
 * Where its holder runs it itself and names a file for its next
 * command, it writes that file (hand-over.ts's `restartNamed`). On a
 * worker machine the folder of holds is the node's alone, so it asks
 * its node on the worker socket to name it, and no sooner than a wake
 * or an end nobody asked for (laid.ts's `nameAgain`).
 *
 * The node takes a naming of a hold's own session again as that
 * session started in place, and marks the hold for any other, for
 * good: a marked hold is told of no asker again. It knows a hold's own
 * session by the command the hold was started with, where that names
 * one, and else by the session it took first in that hold, which it
 * says beside the hold's record (`own_session`). So a pi names only
 * where that record, read from the node itself (`askHeld`), shows the
 * command names its session or the node says the hold's own is it.
 * One whose hold's command names none, as a sprout's first pi, is
 * named nothing while its node says no such session, as a node from
 * before that word never does, or says another; it says so, so each
 * can be counted, and asks again after a while.
 *
 * Nor is one named where a wake would not come back as itself, where
 * its launcher keeps no record across a start, or where it runs
 * strictly fenced, which its node refuses: a command named there
 * would start within what the hold was first started in, which may be
 * looser. Each is said once.
 *
 * A start made again for a laid harness and a park each take a naming
 * back where they then stay, and that takes this one with it: both
 * say so on the bus ({@link NAMING_TAKEN_BACK}), and it is named again.
 *
 * Whether a wake would come back as itself may be put to the launcher's
 * program, a second's run for a record a carry brought. A pi's start
 * waits for none of it: the program runs off the thread
 * (begins-asked.ts's `judgedAskingOff`), its node is asked only once
 * that is answered, and an answer for a session the pi has since left
 * names and refuses nothing.
 */

import { workerSocket } from "../../mesh/worker-socket.ts";
import { isRecord } from "../record.ts";
import { judgedAskingOff } from "../reload/begins-asked.ts";
import type { HeldAnswer } from "../reload/held-answer.ts";
import {
	type AgainAnswer,
	againCommand,
	askHeld,
	BEGINS_CARRIED,
	KEEPS_SESSIONS,
	nameAgain,
	startMisses,
	takeBackAgain,
} from "../reload/laid.ts";
import { launcherFile, launcherSays } from "../reload/launcher-says.ts";
import { roomStartReads } from "../reload/start-reads.ts";
import { SANDBOX_VARIABLE } from "../sandbox/sandbox.ts";
import { restartNamed, restartUnnamed } from "./hand-over.ts";
import { type HolderFiles, holderFiles, restartCommand } from "./park.ts";
import { logWritten } from "./restart-checks.ts";
import { wakeAstray } from "./worker-clock.ts";

/**
 * Said on the bus by whatever had its node take back what this pi's
 * hold was named to start with, and then stays: the command that
 * carries its record on went with it.
 */
export const NAMING_TAKEN_BACK = "session:naming-taken-back:v1";

/** What {@link NAMING_TAKEN_BACK} carries. */
export interface NamingTakenBack {
	readonly session: string;
}

/** Whether a payload is a {@link NamingTakenBack}. */
export function isNamingTakenBack(data: unknown): data is NamingTakenBack {
	return isRecord(data) && typeof data.session === "string";
}

/** The words of a command that name the session it starts, as a node reads them. */
const NAMING = ["--session", "--session-id"];

/** What the name of a session's record ends in, as pi writes one. */
const RECORD = ".jsonl";

/**
 * The session a word after a naming flag names: the id itself, or
 * where it is a record's path the id its file's name ends in after its
 * last `_`, as a node reads one.
 */
function sessionOf(word: string): string {
	if (!word.endsWith(RECORD)) return word;
	const name = word.slice(0, -RECORD.length).split("/").pop() ?? "";
	return name.slice(name.lastIndexOf("_") + 1);
}

/**
 * Whether `command`, as a hold's record keeps it, names `session`: by
 * a word after `--session` or `--session-id`, or joined to one by `=`,
 * that is its id or its record's path. A node takes a naming of that
 * session again as the hold's own by this alone.
 */
export function commandNames(
	command: readonly string[],
	session: string,
): boolean {
	return command.some((word, at) => {
		const cut = word.indexOf("=");
		const named = NAMING.includes(word)
			? command[at + 1]
			: cut >= 0 && NAMING.includes(word.slice(0, cut))
				? word.slice(cut + 1)
				: undefined;
		return named !== undefined && sessionOf(named) === session;
	});
}

/** Why none is named where a launcher keeps no record across a start. */
export const KEEPS_NONE =
	"its machine keeps no record across a start, so a start made again would open an empty one";

/** Why none is named for a pi that runs strictly fenced. */
export const STRICT_NAMED_NONE =
	"it runs strictly fenced, where its node names no command: one named would start within what its hold was first started in, which may be looser";

/**
 * Why none is named for a pi whose hold's command names no session
 * and whose node says no session that hold is its own.
 */
export const FIRST_PI_UNNAMED =
	"its hold's command names no session, as a sprout's first pi's, and its node hasn't said this session is its hold's own, so a naming could mark its hold for good";

/** Why none is named for a pi whose node holds another as its hold's own. */
export const OWN_IS_ANOTHER =
	"its node holds another session as its hold's own, so a naming of this one would mark its hold for good";

/** A held pi, as it knows itself at a start. */
export interface HeldPi {
	/** The variables it runs with. */
	readonly env: NodeJS.ProcessEnv;
	/** Its own process. */
	readonly pid: number;
	/** The arguments pi was started with. */
	readonly args: readonly string[];
	/** Its session's id. */
	readonly session: string;
	/** Its session's record, or nothing where it has none. */
	readonly sessionFile: string | undefined;
	/** The folder it runs in. */
	readonly folder: string | undefined;
}

/** Why a pi was named no command, said once for each reason. */
export interface Unnamed {
	readonly session: string;
	readonly why: string;
	/** It is a pi whose hold's command names no session, to be counted. */
	readonly first: boolean;
}

/**
 * The line the system's log is told of a pi named no command, which
 * says a first pi as one, so those can be counted.
 */
export function unnamedLine({ session, why, first }: Unnamed): string {
	const which = first ? ", a first pi" : "";
	return `pi: session ${session} is named no command to carry its record on${which}: ${why}`;
}

/**
 * Why a start of `its` made again on a worker machine would not come
 * back as the session it is, or nothing where everything read says it
 * would: its record lies where such a start reads it, and a wake of it
 * drops nothing its starter named and begins where it was made
 * (worker-clock.ts), as the idle clock's park of one is held to.
 * What its launcher says is read now, from the file at `saysAt` or,
 * where none is laid, from what it runs with. Where its launcher's
 * program has to say where its start begins, `asks` is asked.
 */
function wouldStray(
	its: HeldPi,
	saysAt: string,
	asks: (session: string) => string | undefined,
): string | undefined {
	const reads = roomStartReads();
	const begins = launcherSays(BEGINS_CARRIED, its.env, saysAt)
		? { session: its.session, asks }
		: undefined;
	return (
		startMisses(its.sessionFile, reads, begins) ??
		wakeAstray(
			{
				args: its.args,
				folder: its.folder,
				record: its.sessionFile,
				reads,
				...(begins === undefined ? {} : { begins }),
			},
			its.env,
			saysAt,
		)
	);
}

/** What a namer asks through; the machine's own unless given. */
export interface NamerOptions {
	/** Says why a pi was named none. */
	readonly say: (unnamed: Unnamed) => void;
	/** Why a start made again would not come back as this pi, or nothing. */
	readonly astray?: (
		pi: HeldPi,
	) => string | undefined | Promise<string | undefined>;
	/** The file its launcher's words are read from; the machine's own unless given. */
	readonly saysAt?: string;
	readonly held?: (socket: string) => Promise<HeldAnswer>;
	readonly name?: (
		socket: string,
		command: readonly string[],
	) => Promise<AgainAnswer>;
	readonly takeBack?: (socket: string) => Promise<AgainAnswer>;
	readonly now?: () => number;
}

/** A held pi's naming of the command that carries its record on. */
export interface RecordNamer {
	/** The session this pi runs from here on, said at each start. */
	runs(pi: HeldPi): void;
	/** A run of it ended. */
	ended(): void;
	/**
	 * Its runtime ended, for a quit or for a runtime with a namer of
	 * its own, as a reload, a resume or a fork makes one: what is still
	 * being asked here names nothing. The ask under way is let go, and
	 * one waiting behind it with it, since both were asked of the
	 * runtime that ended; a pi that stays after all is asked of at its
	 * next run's end.
	 */
	left(): void;
	/** What its hold was named was taken back, and it stays. */
	takenBack(session: string): void;
}

/** How long after its node failed a naming a pi asks it again. */
export const ASKS_AGAIN_AFTER_MS = 10 * 60_000;

/** Why a pi isn't named, and whether asking again could change it. */
interface Refused {
	readonly why: string;
	readonly first?: boolean;
	/** Its node was asked and may answer otherwise later. */
	readonly passing?: boolean;
}

/**
 * What is said of a pi that went on to another session while it was
 * asked of the one it left: nothing of that one is named or refused,
 * and the session it runs now is asked of, by this namer or by the
 * one its next runtime makes.
 */
const MOVED_ON: Refused = { why: "it runs another session by now" };

/** What a pi's naming stands by: its session and that session's record. */
function keyOf(its: HeldPi): string {
	return `${its.session}\n${its.sessionFile ?? ""}`;
}

/**
 * Names the command that carries a held pi's record on, once it has a
 * record and for as long as that stands named: asked at each start, at
 * each run's end until it is named, and again once a naming was taken
 * back. One ask goes at a time, and a call meanwhile is asked after it.
 */
export function recordNamer(options: NamerOptions): RecordNamer {
	const now = options.now ?? Date.now;
	const saysAt = options.saysAt ?? launcherFile();
	let pi: HeldPi | undefined;
	// What stands named, and what was refused for good, by session and record.
	let named: string | undefined;
	let refused: string | undefined;
	let retryAt = 0;
	let asking = false;
	let again = false;
	const said = new Set<string>();

	const say = (session: string, { why, first = false }: Refused): void => {
		const once = `${session}\n${why}`;
		if (said.has(once)) return;
		said.add(once);
		options.say({ session, why, first });
	};

	// The question of whether it would stray takes about a second where
	// a program has to answer it, and a pi can leave its session in one:
	// by a start this namer hears, or by its runtime's end, counted here.
	let ends = 0;
	const movedOn = (its: HeldPi, asked: number): boolean =>
		ends !== asked || pi === undefined || keyOf(pi) !== keyOf(its);

	const bySocket = async (
		socket: string,
		its: HeldPi,
	): Promise<Refused | undefined> => {
		if (!launcherSays(KEEPS_SESSIONS, its.env, saysAt)) {
			return { why: KEEPS_NONE };
		}
		if (its.env[SANDBOX_VARIABLE]?.trim() === "strict") {
			return { why: STRICT_NAMED_NONE };
		}
		const asked = ends;
		const astray = await (options.astray === undefined
			? judgedAskingOff((asks) => wouldStray(its, saysAt, asks))
			: options.astray(its));
		if (movedOn(its, asked)) return MOVED_ON;
		if (astray !== undefined) return { why: astray };
		const held = await (options.held ?? askHeld)(socket);
		if (movedOn(its, asked)) return MOVED_ON;
		if (!held.ok) {
			const why = `its node wouldn't say what its hold starts with: ${held.why}`;
			return { why, passing: true };
		}
		const own = held.ownSession;
		if (own !== its.session && !commandNames(held.command, its.session)) {
			return own === undefined
				? { why: FIRST_PI_UNNAMED, first: true, passing: true }
				: { why: OWN_IS_ANOTHER, passing: true };
		}
		const command = againCommand(
			its.session,
			restartCommand(its.session, its.args, "pi").slice(3),
		);
		const answer = await (options.name ?? nameAgain)(socket, command);
		return answer.ok
			? undefined
			: { why: `its node wouldn't name it: ${answer.why}`, passing: true };
	};

	const unname = async (
		files: HolderFiles | undefined,
		socket: string | undefined,
	): Promise<void> => {
		if (files !== undefined) restartUnnamed(files);
		else if (socket !== undefined) {
			await (options.takeBack ?? takeBackAgain)(socket);
		}
	};

	const once = async (): Promise<void> => {
		const its = pi;
		if (its === undefined) return;
		const key = keyOf(its);
		if (named === key || refused === key) return;
		const files = holderFiles(its.env, its.pid);
		const socket = files === undefined ? workerSocket(its.env) : undefined;
		if (files === undefined && socket === undefined) return;
		if (logWritten(its.sessionFile ?? "") !== undefined) {
			// It went on to a conversation with no record yet: what stands
			// named would bring back the one it left.
			if (named !== undefined) await unname(files, socket);
			named = undefined;
			return;
		}
		if (files === undefined && now() < retryAt) return;
		let why: Refused | undefined;
		if (files !== undefined) {
			const unwritten = restartNamed(files, its);
			why = unwritten === undefined ? undefined : { why: unwritten };
		} else if (socket !== undefined) {
			why = await bySocket(socket, its);
		}
		if (why === MOVED_ON) return;
		if (why === undefined) {
			named = key;
			return;
		}
		if (why.passing) retryAt = now() + ASKS_AGAIN_AFTER_MS;
		else refused = key;
		say(its.session, why);
	};

	const ask = (): void => {
		if (asking) {
			again = true;
			return;
		}
		asking = true;
		void (async () => {
			try {
				do {
					again = false;
					await once();
				} while (again);
			} catch {
				// A hold unnamed is where it stood before, and the next start
				// or run's end asks again.
			} finally {
				asking = false;
			}
		})();
	};

	return {
		runs(its) {
			pi = its;
			ask();
		},
		ended: ask,
		left() {
			ends += 1;
			// One waiting behind the ask under way was asked of the runtime
			// that ended too.
			again = false;
		},
		takenBack(session) {
			if (pi?.session !== session) return;
			named = undefined;
			retryAt = 0;
			ask();
		},
	};
}

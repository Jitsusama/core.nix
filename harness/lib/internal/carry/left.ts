/**
 * Whether each session this machine holds left it by a carry, for
 * whoever would stop the machine: `pi-carry left`.
 *
 * A machine that is paid for by the hour is stopped once nothing runs
 * on it, and a carry is the one time a session's pi is closed while
 * the session isn't over: its trees are being packed, or its handover
 * waits for the machine it goes to. Stopped then, the machine takes
 * the session with it, as one stopped 103 seconds into a carry did on
 * 16 December. What says a carry is under way, or went, lies in the
 * carry's own records beside the quests' scratch folders, which only
 * this harness reads, so the judge of a stop asks here.
 *
 * Of each session it answers one of four words. `carrying`: a carry
 * of it is staged here whose process may still run (stage.ts); one
 * whose process is gone from this machine is no carry under way, and
 * what it placed says the rest. `flight`: its done file from here stands and
 * it hasn't come back (went.ts), and no machine's word here says its
 * arrival came whole. `yes`: as flight, and a machine said home that
 * it arrived whole there (arrival-home.ts). `no`: nothing says it
 * left, and `why` says which: never carried, come back, or carried
 * only by a carry its node said failed before anything started.
 *
 * What it can't say: an arrival's word goes to the session's home and
 * nowhere else, so on a machine left for any other than home the
 * answer stays `flight` however whole the arrival, and whether the
 * machine it went to holds it is the node's to add. Nor does it say
 * whether a session's pi runs, which the node's rows say. `yes` says
 * the session arrived whole there, not that nothing of it is only
 * here: what of its scratch stayed and is needed is counted in the
 * same word home, for whoever lets the machine go. And every record
 * lies where a command run under a fence can write, in its own
 * quest's scratch: one planted there can turn a flight into a no or
 * a yes, so the node weighs the answer beside the carries it asked.
 *
 * Where this machine wrote its record of that carry as it settled
 * (left-record.ts), a session gone says what the record says too:
 * `whole`, whether everything it needs is elsewhere, and `lacks`,
 * each thing that keeps it from that, by name. The record holds what
 * its landing said, handed to this machine by whichever road, so by
 * it a machine left for another than home answers `yes` as well, and
 * where it landed. A session gone with no `whole` has no record of
 * its newest carry: nothing here says what it left behind.
 *
 * Every record is read as an asker that is sure reads it
 * (record-reads.ts): one that is there and can't be read gives its
 * session no line, since read as not there it would have a session in
 * flight read as never carried, and the machine stopped on that word.
 * The other sessions' lines stand, and the asking fails.
 *
 * A quest's scratch that can't be read is passed over, and said: a
 * machine a node shares quests to holds some only its node can open,
 * and failing on those would have no session here ever answered.
 * What such a scratch could hide is a session's arrival back here,
 * which places its log as a new file. So a session read as gone
 * whose log here was made since it left gets no line while one is
 * shut, and every line that says a session gone is true whatever the
 * shut ones hold. A no is not: a shut scratch may hold the session's
 * only done file. So the shut ones are said beside any no, asked of
 * every session or of one, and the asking fails. One that another
 * account owns is the exception: this account could never write in
 * it, so no carry of its sessions lies there. It is passed over,
 * said, and fails nothing, or a machine holding a node's own quests
 * would fail every asking for as long as it stands.
 *
 * So an asking that ends 1 says its nos aren't to be stopped on:
 * something that could hold a carry wasn't read, or a carry is under
 * way that names no session yet. What it says of a session gone, or
 * being carried, stands either way.
 */

import { existsSync, lstatSync } from "node:fs";
import { join } from "node:path";
import { logsBelow, sessionsFolder } from "../logs/recall-lines.ts";
import { thisMachineRead } from "../machine/machine.ts";
import { isId } from "../quest/creation/id.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { ARRIVALS } from "./arrival-record.ts";
import { sameMachine } from "./carried-join.ts";
import { doneFileOf, doneNames, HANDOVER, handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { type LeftSaidWhole, leftRecordSaid } from "./left-record.ts";
import { bornAt } from "./made-at.ts";
import { messageOf } from "./message.ts";
import { namesIn, writtenAt } from "./record-reads.ts";
import { stagedIn } from "./stage.ts";
import { RecordUnread } from "./unread.ts";
import {
	type AwayAsked,
	carriedAway,
	carriesHere,
	handed,
	whereItWent,
} from "./went.ts";

/** A session's id as a done file's name may hold it. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** Why a session that didn't leave is said not to have. */
export const NEVER_CARRIED = "it was never carried from here";
export const CAME_BACK = "it came back, or ran here since";
export const CARRY_FAILED = "its carry failed before anything started";
export const NOTHING_HERE = "nothing of it is here";

/** What is said of one session: whether it left this machine. */
export type Left =
	| {
			readonly session: string;
			readonly left: "carrying";
			/** Each quest a carry of it is staged for. */
			readonly quests: readonly string[];
	  }
	| {
			readonly session: string;
			readonly left: "flight" | "yes";
			/** Each quest a carry of it from here was for. */
			readonly quests: readonly string[];
			/** When its newest done file here was written. */
			readonly at: string;
			/** The machine whose word here names it, where one does. */
			readonly to?: string;
			/**
			 * Whether everything it needs is elsewhere, by this machine's
			 * record of that carry, where it wrote one.
			 */
			readonly whole?: boolean;
			/** Each thing that record says keeps it from being whole. */
			readonly lacks?: readonly string[];
	  }
	| { readonly session: string; readonly left: "no"; readonly why: string };

/** What asking which sessions left this machine needs. */
export interface LeftAsked {
	/** The folder every quest's scratch lies in. */
	readonly workspaces: string;
	/** The folder pi keeps its sessions' logs in, where one is named. */
	readonly sessions: string | undefined;
	/** This machine, as its carries name their handover. */
	readonly here: string;
	/** Now, in epoch milliseconds. */
	readonly now: number;
	/** The one session asked of; every session here where none is. */
	readonly only?: string;
	/** The account that asks, by its number; this process's unless a test names one. */
	readonly account?: number;
}

/** What was answered: a line a session, and what couldn't be read. */
export interface LeftSaid {
	readonly lines: readonly Left[];
	/** Why a session has no line, or a line may be short of the truth. */
	readonly unread: readonly string[];
	/** Each scratch passed over as another account's, where any was. */
	readonly passed?: readonly string[];
}

/** What a failed read says, with where it lies, its breaks as codes. */
function unreadSaid(error: unknown): string {
	return error instanceof RecordUnread
		? `${error.message}, at ${JSON.stringify(error.path)}`
		: messageOf(error);
}

/** What `weighed` answers, or why it couldn't, added to `unread`. */
function read<T>(
	unread: string[],
	of: string,
	weighed: () => T,
): T | undefined {
	try {
		return weighed();
	} catch (error) {
		unread.push(`${of}: ${unreadSaid(error)}`);
		return undefined;
	}
}

/** The carries this machine's records hold, each folder listed once. */
interface Records {
	/** The names in the scratch root whose folders read. */
	readonly listed: readonly string[];
	/** Why each quest's scratch that can't be read can't. */
	readonly shut: readonly string[];
	/** Each scratch that can't be read and is another account's. */
	readonly passed: readonly string[];
	/** The quests whose handover here holds a session's done file, by session. */
	readonly done: ReadonlyMap<string, readonly string[]>;
	/** Every name a quest's handover for this machine holds. */
	readonly handed: readonly string[];
	/** Each session a done file here is named for. */
	readonly carried: readonly string[];
	/** The quests a carry is staged for, by the session it is of. */
	readonly staged: ReadonlyMap<string, readonly string[]>;
}

/** This machine's carries, as `asked` names where; a throw where one can't be listed. */
function recordsOf(asked: LeftAsked, unread: string[]): Records {
	const { workspaces, here } = asked;
	// The staged carries are read first. A carry writes its done file
	// and clears its staging in one step, so one that ends while the
	// handovers are listed was seen here as staged; read after them,
	// it would be seen neither staged nor handed, and its session no.
	const staged = new Map<string, string[]>();
	for (const { quest, owner, runs } of stagedIn(workspaces)) {
		if (!runs) continue;
		if (owner === undefined) {
			unread.push(`${quest}: a carry staged for it names no session`);
		} else if (isId(owner)) {
			// It carries the quest's resting sessions in turn, then the
			// trees no session holds, and is no pi that a row shows.
			unread.push(
				`${owner}: a carry of the hypha's own is under way, and a session it hasn't reached yet reads no`,
			);
		} else {
			staged.set(owner, [...(staged.get(owner) ?? []), quest]);
		}
	}
	const listed: string[] = [];
	const handed: string[] = [];
	const shut: string[] = [];
	const passed: string[] = [];
	const done = new Map<string, string[]>();
	const account = asked.account ?? process.getuid?.();
	for (const quest of namesIn(workspaces, true)) {
		try {
			// Each folder a session's coming and going is read from.
			namesIn(join(workspaces, quest), true);
			namesIn(join(workspaces, quest, ARRIVALS), true);
			const names = namesIn(handoverOf(workspaces, quest, here), true);
			for (const session of doneNames(names)) {
				done.set(session, [...(done.get(session) ?? []), quest]);
			}
			handed.push(...names);
			listed.push(quest);
		} catch (error) {
			if (anothers(error, account)) {
				passed.push(
					`${quest}: another account's folder that this one can't open, at ${JSON.stringify((error as RecordUnread).path)}`,
				);
			} else {
				shut.push(`${quest}: ${unreadSaid(error)}`);
			}
		}
	}
	// A quest's own carry writes a done file too, named for the quest.
	const carried = [...done.keys()].filter((name) => !isId(name));
	return { listed, shut, passed, handed, carried, staged, done };
}

/**
 * Whether what `error` says can't be read is a folder another account
 * than `account` owns and this one is refused: never this account's
 * to write in, so no carry of its sessions put a record there. Where
 * its owner can't be asked, it isn't.
 */
function anothers(error: unknown, account: number | undefined): boolean {
	if (!(error instanceof RecordUnread) || error.code !== "EACCES") {
		return false;
	}
	try {
		return account !== undefined && lstatSync(error.path).uid !== account;
	} catch {
		// Nothing says whose it is, so it may be this account's own.
		return false;
	}
}

/**
 * How long after its done file a carried session's own pi may still
 * write its log as it closes: of three carried from one machine on
 * 10 and 15 December, the latest wrote its last entry a second after.
 */
const CLOSES_WITHIN_MS = 60_000;

/**
 * Whether the log at `log` was placed here since `left`, as an arrival
 * places one: made since, where the filesystem says when a file was
 * made (made-at.ts); else written longer since than a closing pi
 * writes, which reads a log a turned-away start added to as placed.
 */
function placed(log: string, left: number): boolean {
	const born = bornAt(log);
	if (born !== undefined) return born > left;
	const written = writtenAt(log, true);
	return written !== undefined && written > left + CLOSES_WITHIN_MS;
}

/**
 * Whether a done file of `session` from another machine than this,
 * newer than its leaving at `left`, lies in a scratch here: the
 * machine it went to has closed it and is carrying it back, and until
 * that arrival is recorded this machine holds the copy on its way.
 */
function returning(
	session: string,
	left: number,
	records: Records,
	asked: LeftAsked,
): boolean {
	const { workspaces, here, now } = asked;
	return records.listed.some((quest) =>
		namesIn(join(workspaces, quest, HANDOVER), true).some((machine) => {
			if (sameMachine(machine, here)) return false;
			const file = doneFileOf(handoverOf(workspaces, quest, machine), session);
			const came = handed(file, session, now, true)?.at;
			return came !== undefined && came > left;
		}),
	);
}

/**
 * What this machine's record says of the carry of `session` whose
 * done file was written at `left`, under whichever of `quests` holds
 * that done file; nothing where it wrote none of that carry.
 */
function recordedOf(
	session: string,
	left: number,
	quests: readonly string[],
	asked: LeftAsked,
): LeftSaidWhole | undefined {
	const { workspaces, here, now } = asked;
	for (const quest of quests) {
		const from = handoverOf(workspaces, quest, here);
		const done = handed(doneFileOf(from, session), session, now, true);
		if (done?.at === left) return leftRecordSaid(from, session, done.stamp);
	}
	return undefined;
}

/**
 * What is said of `session`, whose log here is `log`, by `records`;
 * `blind` where a folder of pi's sessions couldn't be listed, which
 * may hold a log of it that none was found for.
 */
function leftOf(
	session: string,
	log: string | undefined,
	records: Records,
	asked: LeftAsked,
	blind: boolean,
): Left {
	const { workspaces, here, now } = asked;
	const staging = records.staged.get(session);
	const carrying = (): Left | undefined =>
		staging === undefined
			? undefined
			: { session, left: "carrying", quests: [...new Set(staging)].sort() };
	// Only a session a file here is named for is weighed, which reads
	// every quest's scratch: an id may hold a dot, so more are weighed
	// than were carried, and none that was is passed over.
	const named =
		SESSION_ID.test(session) &&
		records.handed.some((name) => name.startsWith(`${session}.`));
	if (!named) {
		const none = log === undefined ? NOTHING_HERE : NEVER_CARRIED;
		return carrying() ?? { session, left: "no", why: none };
	}
	const weighed: AwayAsked = {
		workspaces,
		session,
		here,
		now,
		listed: records.listed,
		sure: true,
		...(log === undefined ? {} : { log }),
	};
	const carries = carriesHere(weighed);
	const away = carriedAway(weighed, carries);
	if (away === undefined) {
		const under = carrying();
		if (under !== undefined) return under;
		// A done file that stands and isn't believed, as one stamped
		// ahead of a clock set back or shaped by a newer harness, is no
		// word that the session never left.
		const unbelieved = (records.done.get(session) ?? []).some(
			(quest) =>
				handed(
					doneFileOf(handoverOf(workspaces, quest, here), session),
					session,
					now,
					true,
				) === undefined,
		);
		if (unbelieved) {
			throw new Error(
				"a done file here is named for it and doesn't read as a carry of it",
			);
		}
		const why =
			carries.length === 0
				? NEVER_CARRIED
				: carries.every((carry) => carry.failed !== undefined)
					? CARRY_FAILED
					: CAME_BACK;
		return { session, left: "no", why };
	}
	// Only its log here says it ran here since, or that an arrival
	// back placed one; with none found where one may lie unlisted,
	// nothing says it is gone.
	if (blind && log === undefined) {
		throw new Error(
			"its log may lie in a folder of pi's sessions that can't be listed",
		);
	}
	if (records.shut.length > 0 && log !== undefined && placed(log, away.at)) {
		throw new Error(
			"its log here was placed since it left, and a hypha's scratch that can't be read may hold its arrival back",
		);
	}
	const where = whereItWent(away, { ...weighed, rows: undefined });
	const recorded = recordedOf(session, away.at, away.quests, asked);
	const arrived =
		(where.kind === "there" && where.seen === "arrived") ||
		recorded?.arrived !== undefined;
	const back = arrived && returning(session, away.at, records, asked);
	const to = where.kind === "there" ? where.to : recorded?.to;
	return {
		session,
		left: arrived && !back ? "yes" : "flight",
		quests: away.quests,
		at: new Date(away.at).toISOString(),
		...(to !== undefined && !back ? { to } : {}),
		...(recorded === undefined || back
			? {}
			: {
					whole: recorded.whole,
					...(recorded.lacks.length > 0 ? { lacks: recorded.lacks } : {}),
				}),
	};
}

/**
 * Whether each session this machine holds left it: every session a
 * log in pi's store, a done file from here or a staged carry names,
 * in the order of their ids, or the one `asked.only` names.
 */
export function leftHere(asked: LeftAsked): LeftSaid {
	const unread: string[] = [];
	const records = read(unread, "the hyphae's scratch folders", () =>
		recordsOf(asked, unread),
	);
	if (records === undefined) return { lines: [], unread };
	const store =
		asked.sessions === undefined
			? { logs: new Map<string, string>(), unlisted: [] }
			: logsBelow(asked.sessions);
	// No scratch root where pi keeps logs is the wrong place asked,
	// as from an environment the sessions didn't run in: every pi that
	// runs makes the root, and each log would read as never carried.
	if (store.logs.size > 0 && !existsSync(asked.workspaces)) {
		unread.push(
			`the hyphae's scratch folders: none is at ${JSON.stringify(asked.workspaces)}, though pi keeps sessions' logs here`,
		);
		return { lines: [], unread };
	}
	for (const folder of store.unlisted) {
		unread.push(`pi's sessions: ${JSON.stringify(folder)} can't be listed`);
	}
	const blind = store.unlisted.length > 0;
	const sessions =
		asked.only === undefined
			? [
					...new Set([
						...store.logs.keys(),
						...records.carried,
						...records.staged.keys(),
					]),
				].sort()
			: [asked.only];
	const lines = sessions.flatMap((session): Left[] => {
		const line = read(unread, session, () =>
			leftOf(session, store.logs.get(session), records, asked, blind),
		);
		return line === undefined ? [] : [line];
	});
	// A listing may be short of the sessions a shut scratch names, and
	// a no of the done file one holds; a session asked of alone and
	// read as gone, or given no line, is said whole without them.
	if (asked.only === undefined || lines.some((line) => line.left === "no")) {
		unread.push(...records.shut);
	}
	const { passed } = records;
	return { lines, unread, ...(passed.length > 0 ? { passed } : {}) };
}

/** How `pi-carry left` is asked. */
const HOW = "Say it alone, or of one session: pi-carry left [--session <id>].";

/**
 * What `pi-carry left` exits with, asked by `positionals` and the
 * flags `values`, having printed a line a session on stdout and why
 * it couldn't read a record on stderr: 0, 1 where a record couldn't
 * be read, or what an asking that is wrong gets, with its line. It
 * answers once its reader took every line: what is printed and not
 * yet taken is lost at an exit, and a listing passes a pipe's buffer.
 */
async function leftAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<number> {
	const { session, ...others } = values;
	const more = Object.values(others).some((word) => word !== undefined);
	const wrong = session !== undefined && !SESSION_ID.test(session);
	if (positionals.length > 1 || more || wrong) {
		process.stdout.write(`${JSON.stringify({ kind: "failed", why: HOW })}\n`);
		return ASKED_WRONGLY;
	}
	const sessions = sessionsFolder(process.env);
	// Read strictly: under a name this machine doesn't carry by, no
	// handover is found and every session reads never carried.
	const named: string[] = [];
	const here = read(named, "this machine's name", () => thisMachineRead());
	const said: LeftSaid =
		here === undefined
			? { lines: [], unread: named }
			: leftHere({
					workspaces: questWorkspacesRoot(),
					sessions,
					here,
					now: Date.now(),
					...(session === undefined ? {} : { only: session }),
				});
	const unread =
		sessions === undefined
			? [...said.unread, "pi's sessions: nothing here names their folder"]
			: said.unread;
	const lines = said.lines.map((line) => `${JSON.stringify(line)}\n`).join("");
	await new Promise<void>((resolve) => {
		process.stdout.write(lines, () => resolve());
	});
	for (const why of unread) process.stderr.write(`pi-carry: ${why}\n`);
	for (const which of said.passed ?? []) {
		process.stderr.write(`pi-carry: passed over ${which}\n`);
	}
	return unread.length > 0 ? 1 : 0;
}

/** Answers `pi-carry left` as it was asked ({@link leftAnswered}), and exits with what that gives. */
export async function leftAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<never> {
	process.exit(await leftAnswered(positionals, values));
}

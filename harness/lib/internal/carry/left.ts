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
 * of it is staged here and has written no done file, begun or left
 * unfinished (stage.ts). `flight`: its done file from here stands and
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
 * whether a session's pi runs, which the node's rows say.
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
 * every session or of one, and the asking fails.
 */

import { join } from "node:path";
import { logsBelow, sessionsFolder } from "../logs/recall-lines.ts";
import { thisMachine } from "../machine/machine.ts";
import { isId } from "../quest/creation/id.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { ARRIVALS } from "./arrival-record.ts";
import { doneNames, handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { bornAt } from "./made-at.ts";
import { messageOf } from "./message.ts";
import { namesIn, writtenAt } from "./record-reads.ts";
import { stagedIn } from "./stage.ts";
import { RecordUnread } from "./unread.ts";
import {
	type AwayAsked,
	carriedAway,
	carriesHere,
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
}

/** What was answered: a line a session, and what couldn't be read. */
export interface LeftSaid {
	readonly lines: readonly Left[];
	/** Why a session has no line, or a line may be short of the truth. */
	readonly unread: readonly string[];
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
	const listed: string[] = [];
	const handed: string[] = [];
	const shut: string[] = [];
	for (const quest of namesIn(workspaces, true)) {
		try {
			// Each folder a session's coming and going is read from.
			namesIn(join(workspaces, quest), true);
			namesIn(join(workspaces, quest, ARRIVALS), true);
			handed.push(...namesIn(handoverOf(workspaces, quest, here), true));
			listed.push(quest);
		} catch (error) {
			shut.push(`${quest}: ${unreadSaid(error)}`);
		}
	}
	const staged = new Map<string, string[]>();
	for (const { quest, owner } of stagedIn(workspaces)) {
		if (owner === undefined) {
			unread.push(`${quest}: a carry staged for it names no session`);
		} else {
			staged.set(owner, [...(staged.get(owner) ?? []), quest]);
		}
	}
	// A quest's own carry writes a done file too, named for the quest.
	const carried = doneNames(handed).filter((name) => !isId(name));
	return { listed, shut, handed, carried, staged };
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

/** What is said of `session`, whose log here is `log`, by `records`. */
function leftOf(
	session: string,
	log: string | undefined,
	records: Records,
	asked: LeftAsked,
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
		const why =
			carries.length === 0
				? NEVER_CARRIED
				: carries.every((carry) => carry.failed !== undefined)
					? CARRY_FAILED
					: CAME_BACK;
		return carrying() ?? { session, left: "no", why };
	}
	if (records.shut.length > 0 && log !== undefined && placed(log, away.at)) {
		throw new Error(
			"its log here was placed since it left, and a quest's scratch that can't be read may hold its arrival back",
		);
	}
	const where = whereItWent(away, { ...weighed, rows: undefined });
	const whole = where.kind === "there" && where.seen === "arrived";
	return {
		session,
		left: whole ? "yes" : "flight",
		quests: away.quests,
		at: new Date(away.at).toISOString(),
		...(where.kind === "there" ? { to: where.to } : {}),
	};
}

/**
 * Whether each session this machine holds left it: every session a
 * log in pi's store, a done file from here or a staged carry names,
 * in the order of their ids, or the one `asked.only` names.
 */
export function leftHere(asked: LeftAsked): LeftSaid {
	const unread: string[] = [];
	const records = read(unread, "the quests' scratch folders", () =>
		recordsOf(asked, unread),
	);
	if (records === undefined) return { lines: [], unread };
	const store =
		asked.sessions === undefined
			? { logs: new Map<string, string>(), unlisted: [] }
			: logsBelow(asked.sessions);
	for (const folder of store.unlisted) {
		unread.push(`pi's sessions: ${JSON.stringify(folder)} can't be listed`);
	}
	const sessions =
		asked.only === undefined
			? [
					...new Set([
						...store.logs.keys(),
						...records.carried,
						...[...records.staged.keys()].filter((owner) => !isId(owner)),
					]),
				].sort()
			: [asked.only];
	const lines = sessions.flatMap((session): Left[] => {
		const line = read(unread, session, () =>
			leftOf(session, store.logs.get(session), records, asked),
		);
		return line === undefined ? [] : [line];
	});
	// A listing may be short of the sessions a shut scratch names, and
	// a no of the done file one holds; a session asked of alone and
	// read as gone, or given no line, is said whole without them.
	if (asked.only === undefined || lines.some((line) => line.left === "no")) {
		unread.push(...records.shut);
	}
	return { lines, unread };
}

/** How `pi-carry left` is asked. */
const HOW = "Say it alone, or of one session: pi-carry left [--session <id>].";

/**
 * What `pi-carry left` exits with, asked by `positionals` and the
 * flags `values`, having printed a line a session on stdout and why
 * it couldn't read a record on stderr: 0, 1 where a record couldn't
 * be read, or what an asking that is wrong gets, with its line.
 */
export function leftAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): number {
	const { session, ...others } = values;
	const more = Object.values(others).some((word) => word !== undefined);
	const wrong = session !== undefined && !SESSION_ID.test(session);
	if (positionals.length > 1 || more || wrong) {
		process.stdout.write(`${JSON.stringify({ kind: "failed", why: HOW })}\n`);
		return ASKED_WRONGLY;
	}
	const said = leftHere({
		workspaces: questWorkspacesRoot(),
		sessions: sessionsFolder(process.env),
		here: thisMachine(),
		now: Date.now(),
		...(session === undefined ? {} : { only: session }),
	});
	for (const line of said.lines) {
		process.stdout.write(`${JSON.stringify(line)}\n`);
	}
	for (const why of said.unread) process.stderr.write(`pi-carry: ${why}\n`);
	return said.unread.length > 0 ? 1 : 0;
}

/**
 * `pi-carry arrive --parked` on this machine, once the arrival has
 * ended: the session it laid is parked with no pi started
 * (parked-lands.ts), from what this machine's own files and node say,
 * or it lands awake where a step of that is refused.
 *
 * It ends one of three ways. Parked: the process exits as a parking
 * pi does ({@link PARKED_EXIT}), so the hold it ran in is kept for a
 * wake. Not whole: the arrival itself failed, and it exits 1 having
 * started nothing, as it always has. Awake: a step was refused, and
 * the session's pi is started as any arrival's is, by one of two.
 *
 * Where the arrival was asked `--say`, a launcher runs it and starts
 * the pi itself: a worker machine's launcher builds that start whole
 * (its environment, its extensions, its fence), and the `pi` on a
 * session's path there starts a new session, never this one. So the
 * landing starts nothing, says the arrival's last words as any
 * arrival asked the same does (arrived-says.ts) and ends as that
 * does, 0 once they are said.
 *
 * Asked no `--say`, nothing follows it that could start a pi, so this
 * process becomes the session's pi, in place, as the shell a node
 * runs an arrival in becomes it (mycelium's carry/arrival.rs): in the
 * folder it arrived in, told the hypha to load, and under the tighter
 * of the fence its done file says and the one its hold was started in
 * ({@link fenceStarted}), so a done file, which a fenced command can
 * write, never loosens the fence its node placed it in. One whose
 * fence can't be told is not started: the landing ends 1, as the
 * shell does. Where the process can't be replaced the pi runs as its
 * child, and its end is this one's.
 *
 * Either way it says one line, `{"kind": "landed", "from", "parked"}`,
 * naming the machine it left, with the step refused and why where it
 * isn't parked, and why its cache carry wasn't laid where nothing here
 * would warm it (parked-warm.ts), so which pairs of machines wake a
 * session cold is counted from these lines; and keeps the same
 * in the scratch beside the arrival's record, as
 * `arrivals/<session>.landed.json`: what a hold's program says goes
 * with its screen, and a session found awake or resting unheard after
 * a move is read back from there. It is written as the arrival's
 * record is, never through a folder made a link.
 *
 * It runs as the arrival does, as the session's account and at the
 * level its own pi runs at, outside any fence. So it writes what a pi
 * writes as it parks, in the harness's own state: the park's marker
 * (park-workflow), the will of a timed wake (the fallow record's
 * folder), the cache carry and the warms sent while parked
 * (compaction-workflow), and its one record in the hypha's scratch.
 * It reads the handover, which a fenced command can write, only as
 * parked-said.ts and parked-warm.ts say.
 */

import { spawn } from "node:child_process";
import { accessSync, constants, realpathSync } from "node:fs";
import { constants as osConstants } from "node:os";
import { delimiter, isAbsolute, join } from "node:path";
import { flowFolder } from "../../mesh/own-flow.ts";
import { dropWill, keepWill } from "../../mesh/own-wake.ts";
import { workerSocket } from "../../mesh/worker-socket.ts";
import { onRoom } from "../away/room.ts";
import { neighbourLooks } from "../cache/neighbours.ts";
import { logOf } from "../logs/recall-lines.ts";
import { sessionsDir } from "../paths.ts";
import { replaceInPlace } from "../process/replace-in-place.ts";
import { sessionFolderOf } from "../quest/reopening/carried.ts";
import { isRecord } from "../record.ts";
import { againCommand } from "../reload/laid.ts";
import { SANDBOX_VARIABLE } from "../sandbox/sandbox.ts";
import {
	clearParked,
	PARKED_EXIT,
	readParked,
	sayParked,
} from "../session/park.ts";
import { markParked } from "../session/park-marker.ts";
import { wakeNamed } from "../session/park-wake.ts";
import { ARRIVALS, recordRead, writeWithArrivals } from "./arrival-record.ts";
import { arrivedIn } from "./arrive.ts";
import { arrivedSays } from "./arrived-says.ts";
import { doneFileOf, readHandover } from "./handover.ts";
import { messageOf } from "./message.ts";
import { type Landed, landParked, type NodeAsks } from "./parked-lands.ts";
import { nodeAsksAt } from "./parked-node.ts";
import { keptPresenceIn, presenceLanded } from "./parked-presence.ts";
import { parkedSaidIn } from "./parked-said.ts";
import { wakeStrays } from "./parked-wake.ts";
import { layWarm } from "./parked-warm.ts";

/** An arrival that has ended, and what its parked landing is given. */
export interface ArrivedParked {
	/** Whether the arrival ended whole. */
	readonly whole: boolean;
	readonly quest: string;
	/** The machine the session left. */
	readonly from: string;
	readonly session: string;
	/** The handover folder its done file lies in. */
	readonly handover: string;
	/** Its hypha's scratch here. */
	readonly scratch: string;
	readonly home: string;
	/** Whether a copy of the session here may answer its address. */
	readonly copyHere: boolean;
	/** Says one line of pi-carry's. */
	readonly say: (line: object) => void;
	/**
	 * The process the arrival runs in, which its hold holds: said by the
	 * script, a program of its own, never read here.
	 */
	readonly pid: number;
	/** This process's environment; its own unless given. */
	readonly env?: NodeJS.ProcessEnv;
	/** This machine's node; the one its worker socket names unless given. */
	readonly node?: NodeAsks;
	/**
	 * Ends an arrival that isn't parked where a launcher starts its pi:
	 * says the arrival's last words, answering what the process exits
	 * with. Given, no pi is started here.
	 */
	readonly awake?: (() => Promise<number>) | undefined;
	/** Starts the session's pi with `command`, answering what it ended with. */
	readonly starts?: (
		command: readonly string[],
		at: StartsAt,
	) => Promise<number>;
}

/** Where a session's pi is started, and under what. */
export interface StartsAt {
	/** The folder it arrived in. */
	readonly cwd: string;
	/**
	 * What its `PI_SANDBOX` is set to ({@link fenceStarted}); nothing
	 * where it starts as this process runs.
	 */
	readonly sandbox: string | undefined;
	/** The hypha it is told to load, as an arrival's shell tells it. */
	readonly quest: string;
}

/** What tells a pi the hypha to load as it starts. */
const LOADS_HYPHA = "QUEST_WORKFLOW_AUTOLOAD_ID";

/**
 * What a session's pi has `PI_SANDBOX` set to as it starts, given
 * `holds`, what the hold this process runs in was started with, and
 * `left`, the fence its done file says: the tighter of the two, as
 * the shell a node runs an arrival in sets it. Nothing where it is
 * left as the hold has it: in a strict hold whatever the done file
 * says, in a fenced one unless the done file says strict, and where
 * the done file says none.
 */
function fenceStarted(
	holds: string | undefined,
	left: string,
): string | undefined {
	if (holds === "strict") return undefined;
	if (holds === "fence") return left === "strict" ? "strict" : undefined;
	return left === "" ? undefined : left;
}

/** How a program is started in this process's place. */
export interface Starting {
	readonly env: NodeJS.ProcessEnv;
	/** The folder it is started in; this process's own where none is given. */
	readonly cwd?: string;
	/** Whether this process is replaced; false runs it as a child at once. */
	readonly replaces?: boolean;
}

/** The name a landing's own record goes by, beside the arrival's. */
const landedName = (session: string): string => `${session}.landed.json`;

/** Where a landing's own record is kept, beside the arrival's. */
export function landedRecordOf(scratch: string, session: string): string {
	return join(scratch, ARRIVALS, landedName(session));
}

/** `program` as a file this account may run, found on `path`, or nothing. */
function onPath(program: string, path: string | undefined): string | undefined {
	const runs = (file: string): boolean => {
		try {
			accessSync(file, constants.X_OK);
			return true;
		} catch {
			return false;
		}
	};
	if (program.includes("/")) return runs(program) ? program : undefined;
	return (path ?? "")
		.split(delimiter)
		.filter((dir) => isAbsolute(dir))
		.map((dir) => join(dir, program))
		.find(runs);
}

/**
 * Starts `command` in this process's place, as `starting` says: with
 * its environment, in its folder. Where this process can't be
 * replaced, it runs as its child, wired to this process's terminal,
 * each ending signal passed on. Answers what the child ended with,
 * 128 and the signal's number where a signal ended it, or 127 where
 * it never started: no such program in a folder its path names whole,
 * or a folder that can't be entered, since a pi begun in another
 * folder would not be the session's. The program is only ever run by
 * the file found so: a path's folder named loosely is read from the
 * folder the program starts in, which a fenced command can write.
 */
export function startsInPlace(
	command: readonly string[],
	starting: Starting,
): Promise<number> {
	const { env, cwd, replaces = true } = starting;
	const [program = "", ...words] = command;
	const file = onPath(program, env.PATH);
	if (file === undefined) {
		process.stderr.write(
			`pi-carry: ${program} wasn't started: no such program in a folder its path names whole\n`,
		);
		return Promise.resolve(127);
	}
	if (replaces) {
		try {
			if (cwd !== undefined) process.chdir(cwd);
		} catch (error) {
			process.stderr.write(
				`pi-carry: ${program} wasn't started, since ${cwd} can't be entered: ${messageOf(error)}\n`,
			);
			return Promise.resolve(127);
		}
		// Node calls execve experimental and would print so on the screen.
		process.removeAllListeners("warning");
		replaceInPlace(process.execve?.bind(process), [file, ...words], env);
	}
	return new Promise((resolve) => {
		const child = spawn(file, words, {
			env,
			stdio: "inherit",
			...(cwd === undefined ? {} : { cwd }),
		});
		const passed = (["SIGTERM", "SIGINT", "SIGHUP"] as const).map((signal) => {
			const pass = () => child.kill(signal);
			process.on(signal, pass);
			return [signal, pass] as const;
		});
		const ended = (code: number) => {
			for (const [signal, pass] of passed) process.off(signal, pass);
			resolve(code);
		};
		child.on("error", (error) => {
			process.stderr.write(
				`pi-carry: ${program} couldn't be started: ${error.message}\n`,
			);
			ended(127);
		});
		child.on("exit", (code, signal) =>
			ended(code ?? 128 + (signal === null ? 0 : osConstants.signals[signal])),
		);
	});
}

/** Whether the arrival's record of `session` under `scratch` says it came whole. */
function recordedWhole(scratch: string, session: string): boolean {
	try {
		const record = recordRead(scratch, session);
		return isRecord(record) && record.whole === true;
	} catch {
		// No record that reads says nothing came whole.
		return false;
	}
}

/** The session's log as an arrival placed it for the folder `cwd`. */
function logPlaced(
	home: string,
	cwd: string,
	session: string,
): string | undefined {
	try {
		// pi keeps a folder's logs by its real path, as the arrival placed it.
		return logOf(
			sessionFolderOf(sessionsDir(home), realpathSync(cwd)),
			session,
		);
	} catch {
		// A folder that isn't there holds no log.
		return undefined;
	}
}

/**
 * Lands the session `arrived` brought: parked where every step goes,
 * or awake, its pi started by its launcher or here. Answers what this
 * process exits with; it doesn't answer where the pi took this
 * process's place.
 */
export async function landedParked(arrived: ArrivedParked): Promise<number> {
	const { session, quest, from, handover, scratch, home, say, pid } = arrived;
	if (!arrived.whole) return 1;
	const env = arrived.env ?? process.env;
	const began = performance.now();
	const done: unknown = readHandover(doneFileOf(handover, session));
	const cwd = arrivedIn(handover, session, home, scratch) ?? scratch;
	const socket = workerSocket(env);
	const command = (flags: readonly string[]) => againCommand(session, flags);
	const landed: Landed = await landParked({
		session,
		quest,
		from,
		done,
		recordedWhole: () => recordedWhole(scratch, session),
		copyHere: arrived.copyHere,
		markedAt: () => readParked(session)?.parkedAt,
		cwd,
		log: logPlaced(home, cwd, session),
		warm: (parked, madeAlike) =>
			layWarm({
				handover,
				session,
				parked,
				madeAlike,
				looks: (drawsOn) => neighbourLooks(session, drawsOn),
			}),
		wakeStrays: (log) => wakeStrays({ session, log, cwd, home, env }),
		presence: (log) => {
			const kept = keptPresenceIn(log, session, from);
			return kept === undefined
				? undefined
				: presenceLanded(kept, { cwd, now: Date.now() });
		},
		node:
			arrived.node ?? (socket === undefined ? undefined : nodeAsksAt(socket)),
		command,
		mark: (marker) => markParked(marker),
		unmark: () => clearParked(session),
		keepWill: (will) => keepWill(flowFolder(), will),
		dropWill: () => dropWill(flowFolder(), session),
		wake: wakeNamed(env, pid, onRoom(env)),
		pid,
		clock: {
			now: () => Date.now(),
			sleep: (ms) => new Promise((slept) => setTimeout(slept, ms)),
		},
	});
	const line = {
		kind: "landed",
		session,
		from,
		...landed,
		ms: Math.round(performance.now() - began),
	};
	try {
		writeWithArrivals(
			scratch,
			landedName(session),
			`${JSON.stringify({ at: new Date().toISOString(), ...line })}\n`,
			"this landing",
		);
	} catch (error) {
		process.stderr.write(
			`pi-carry: couldn't keep how ${session} landed: ${messageOf(error)}\n`,
		);
	}
	say(line);
	if (landed.parked) {
		sayParked(env, pid);
		return PARKED_EXIT;
	}
	if (arrived.awake !== undefined) return arrived.awake();
	const said = parkedSaidIn(done);
	const flags = said.lands === "parked" ? said.parked.flags : [];
	const fence = arrivedSays("fence", { handover, session, home, scratch });
	if (fence === undefined) {
		process.stderr.write(
			`pi-carry: ${session} wasn't started: no done file in ${handover} says the fence it left under, and it is never started looser than it ran\n`,
		);
		return 1;
	}
	const starts =
		arrived.starts ??
		((words: readonly string[], at: StartsAt) =>
			startsInPlace(words, {
				env: {
					...env,
					...(at.sandbox === undefined
						? {}
						: { [SANDBOX_VARIABLE]: at.sandbox }),
					[LOADS_HYPHA]: at.quest,
				},
				cwd: at.cwd,
			}));
	return starts(command(flags), {
		cwd,
		sandbox: fenceStarted(env[SANDBOX_VARIABLE], fence),
		quest,
	});
}

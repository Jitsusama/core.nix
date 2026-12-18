/**
 * A session on a room asking its node to freeze it where it stands, in
 * place of quitting to park (mycelium's `FreezeOwn`, The Worker Socket).
 *
 * A parked session quits its pi to give back memory, and a word that
 * wakes it pays a cold start: 2.9 to 3.5 s on four wakes measured on
 * 18 December 2026. A node whose machine declares that its holders
 * freeze stops the hold's program instead, and its wake only lets it
 * run again. The ask is a connection's first and only one, made once
 * the park is written, the hold marked parked and every other
 * connection to the node hung up, the presence's among them.
 *
 * The node answers `{"Ok": "Frozen"}` only once the program is frozen,
 * so the asker is stopped in the middle of this read and reads the
 * answer as it runs again. Three ends follow, and only one of them is
 * a freeze:
 *
 * - **Refused**, an `{"Err": ...}` read at once: the machine declares no
 *   freeze, the hold isn't marked parked, its holder can't, the machine
 *   is short of memory, or the node is from before the ask. The session
 *   quits to park as it did before.
 * - **Unasked or unanswered**: no worker socket named, none that
 *   answers a connection, or no line within {@link FREEZE_WITHIN_MS}
 *   while this process plainly ran. The session quits to park.
 * - **Thawed**: the answer read, or the read ended any other way after
 *   the process had stood stopped.
 *
 * A stopped clock is told from a slow node by a heartbeat. The
 * machine's monotonic clock runs on while a process is frozen, so a
 * beat due every {@link BEAT_MS} that comes {@link STOPPED_FOR_MS}
 * late was not run for that long, which no busy machine does to a
 * process that is running. Timers due earlier fire first, so the beat
 * reads the gap before the bound's own timer or the socket is heard.
 * The bound's timer then gives a line already in the socket a moment
 * to be read before it judges, since a thaw finds the timer due and
 * the answer waiting at once.
 */

import { connect, type Socket } from "node:net";
import { fromBeforeAgain } from "../internal/reload/laid.ts";
import { socketName } from "../internal/socket-name.ts";
import { oneLine } from "./one-line.ts";
import { workerSocket } from "./worker-socket.ts";

/**
 * How long a node may take to answer while the asker runs: a holder
 * waits two seconds at most for the kernel to stop a program, and a
 * refusal comes at once.
 */
export const FREEZE_WITHIN_MS = 5_000;

/** How often the asker notes that it runs, while it waits. */
export const BEAT_MS = 100;

/**
 * How late a beat is before the process is read as having stood
 * stopped: twice the bound, which gives up first on a machine
 * under load, so a slow one is never read as a freeze.
 */
export const STOPPED_FOR_MS = 10_000;

/**
 * How long the bound's timer leaves a line already in the socket to
 * be read, once it fires: at a thaw both are due at once.
 */
export const LINE_GRACE_MS = 250;

/** The most of a node's answer read: a refusal is a line of words. */
const MOST_ANSWER = 16 * 1024;

/** The most of a node's why kept. */
const MOST_WHY = 300;

/** How an ask to be frozen ended. */
export type Freeze =
	/** It was frozen and runs again, `frozenMs` after it was stopped. */
	| { readonly kind: "thawed"; readonly frozenMs: number }
	/** Its node refused; `older`, a node from before the ask. */
	| { readonly kind: "refused"; readonly why: string; readonly older: boolean }
	/** Nothing was asked: no worker socket, or none to connect to. */
	| { readonly kind: "unasked"; readonly why: string }
	/** Asked, and no answer came while it plainly ran. */
	| { readonly kind: "unanswered"; readonly why: string };

/** What an ask is given beyond the environment; the machine's unless given. */
export interface FreezeAsking {
	/** How long its node may take while the asker runs. */
	readonly withinMs?: number;
	/** How often it notes that it runs. */
	readonly beatMs?: number;
	/** How late a beat says it stood stopped. */
	readonly stoppedForMs?: number;
	/** How long a line already in the socket is left to be read. */
	readonly graceMs?: number;
	/** The machine's monotonic clock, in milliseconds. */
	readonly now?: () => number;
}

/**
 * Ask the node `env` names a worker socket for to freeze the program of
 * the hold this process runs in, and answer how that ended: by then the
 * process has either run on throughout, or stood frozen and thawed.
 */
export function askFreeze(
	env: NodeJS.ProcessEnv,
	asking: FreezeAsking = {},
): Promise<Freeze> {
	const socket = workerSocket(env);
	if (socket === undefined) {
		return Promise.resolve({
			kind: "unasked",
			why: "this machine names no worker socket",
		});
	}
	const withinMs = asking.withinMs ?? FREEZE_WITHIN_MS;
	const stoppedForMs = asking.stoppedForMs ?? STOPPED_FOR_MS;
	const now = asking.now ?? (() => performance.now());
	return new Promise((resolve) => {
		let connection: Socket | undefined;
		let reached = false;
		let heard = "";
		let done = false;
		let beatAt = now();
		let longest = 0;
		const gap = () => {
			const at = now();
			longest = Math.max(longest, at - beatAt);
			beatAt = at;
			return longest;
		};
		const beat = setInterval(gap, asking.beatMs ?? BEAT_MS);
		let grace: ReturnType<typeof setTimeout> | undefined;
		const settle = (answer: Freeze) => {
			if (done) return;
			done = true;
			clearInterval(beat);
			clearTimeout(late);
			clearTimeout(grace);
			// Hung up before anything else is done: a node that froze the
			// program after its asker gave up finds its answer unwritable and
			// ends it, where a socket left open would leave it frozen mid-quit.
			connection?.destroy();
			resolve(answer);
		};
		// Any end of the read but a refusal, after it stood stopped, is a
		// thaw; where it ran throughout, its node answered nothing.
		const judge = (why: string) => {
			const stopped = gap();
			settle(
				stopped >= stoppedForMs
					? { kind: "thawed", frozenMs: stopped }
					: { kind: "unanswered", why },
			);
		};
		const late = setTimeout(() => {
			gap();
			grace = setTimeout(
				() =>
					judge(`its node didn't answer in ${Math.round(withinMs / 1000)} s`),
				asking.graceMs ?? LINE_GRACE_MS,
			);
		}, withinMs);
		let asked: Socket;
		try {
			asked = connect(socketName(socket));
		} catch (error) {
			settle({ kind: "unasked", why: unreached(error) });
			return;
		}
		connection = asked;
		asked.setEncoding("utf8");
		asked.on("connect", () => {
			reached = true;
			asked.write(`${JSON.stringify({ FreezeOwn: {} })}\n`);
		});
		asked.on("data", (chunk: string) => {
			heard += chunk;
			const end = heard.indexOf("\n");
			if (end >= 0) settle(answered(heard.slice(0, end), gap()) ?? unread());
			else if (heard.length > MOST_ANSWER) judge(UNREAD);
		});
		const unread = (): Freeze => {
			const stopped = gap();
			return stopped >= stoppedForMs
				? { kind: "thawed", frozenMs: stopped }
				: { kind: "unanswered", why: UNREAD };
		};
		asked.on("error", (error) => {
			if (reached)
				judge(`its node's answer couldn't be read: ${error.message}`);
			else settle({ kind: "unasked", why: unreached(error) });
		});
		asked.on("close", () => judge("its node hung up without an answer"));
	});
}

/** What is said of an answer that is neither a freeze nor a refusal. */
const UNREAD = "its node answered what doesn't read";

/** Why a worker socket that can't be connected to was asked nothing. */
function unreached(error: unknown): string {
	const said = error instanceof Error ? error.message : String(error);
	return `its node's worker socket couldn't be asked: ${oneLine(said).slice(0, MOST_WHY)}`;
}

/**
 * One line of the node's read as an answer to the ask, `stoppedMs`
 * after the longest the asker stood stopped; nothing where it is
 * neither a freeze nor a refusal.
 */
function answered(line: string, stoppedMs: number): Freeze | undefined {
	let said: unknown;
	try {
		said = JSON.parse(line);
	} catch {
		// Not a line that reads: judged by whether it stood stopped.
		return undefined;
	}
	if (typeof said !== "object" || said === null) return undefined;
	if (Reflect.get(said, "Ok") === "Frozen") {
		return { kind: "thawed", frozenMs: stoppedMs };
	}
	const why = Reflect.get(said, "Err");
	if (typeof why !== "string") return undefined;
	const told = oneLine(why).slice(0, MOST_WHY);
	return { kind: "refused", why: told, older: fromBeforeAgain(told) };
}

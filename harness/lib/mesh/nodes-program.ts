/**
 * The `mycelium` this package runs: the one this machine's node runs.
 *
 * A process finds `mycelium` by the search path it started with, and a
 * session lives for days. The package's code is swapped under a living
 * session; its search path never is. On 18 December fifteen sessions on
 * one machine still ran the build of the day they started, eight days
 * before, beside a node that had taken newer ones since. A build that
 * old wrote a hypha's share ledger whole, from what it had read hours
 * earlier, over what newer builds wrote, and a journal entry was lost.
 *
 * So every command of the package asks here which program to run, and
 * the answer is the node's own. A node says the build it runs when it
 * is asked how its take stood (`Stood`, which its own socket and its
 * worker socket both answer), and that build's `bin/mycelium` is run by
 * its whole path. It is asked once, and again when it restarts: a node
 * binds its socket anew as it starts, so the socket's file tells.
 *
 * The words of a command are put together where nothing can be waited
 * for, so the ask is made by a node process of its own
 * (`nodes-program-asks.mjs`), run to its end: a twentieth of a second
 * where the node answers, and {@link ASKS_WITHIN_MS} at the most.
 *
 * The program is run only where nobody but root can change it, as
 * `systemProgram` reads one: a node's socket is kept from a fenced
 * command, and this keeps what it names to a build of the store.
 *
 * Where the node names no such program (one from before the word, one
 * that doesn't answer in time, a program built by hand) the search
 * path's is run by name, as before, and the system's log says so once
 * for the process, with why. A failed ask is made again after
 * {@link ASKS_AGAIN_MS}. Where no realm names a socket, or nothing is
 * bound there, no node is here to run the program of, and nothing is
 * said.
 *
 * `PI_NODES_PROGRAM=off` asks no node anywhere and runs the search
 * path's. The tests set it: a test that stands in for a node serves
 * its socket from the process that would wait on the ask, which that
 * stand-in then can't answer, and a test's command is none of a
 * developer's node.
 *
 * What it costs: a command a session types finds `mycelium` by its
 * search path, so the agent's bash puts the node's folder first on it
 * (`nodesFolder`, lib/internal/shell/nodes-first.ts). A shell script
 * of the package's, and a command started with another environment,
 * as a session's own check is, still runs what its search path names.
 */

import { spawnSync } from "node:child_process";
import { statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { thisMachineRead } from "../internal/machine/machine.ts";
import { isRecord } from "../internal/record.ts";
import {
	systemFolders,
	systemProgram,
} from "../internal/sandbox/system-program.ts";
import { journalCommand, sayInJournal } from "../internal/session/journal.ts";
import { socketName } from "../internal/socket-name.ts";
import { nodeSocket } from "./node.ts";
import { workerSocket } from "./worker-socket.ts";

/** The node's program by name, as the search path finds it. */
const BY_NAME = "mycelium";

/** How long a node has to say what it runs. */
export const ASKS_WITHIN_MS = 2_000;

/** How long after an ask that named no program the node is asked again. */
export const ASKS_AGAIN_MS = 5 * 60_000;

/** The variable whose `off` has no node asked what it runs. */
const SWITCH = "PI_NODES_PROGRAM";

/** The most of a node's answer that is read: a take's record is a few hundred bytes. */
const MOST_ANSWER_BYTES = 64 * 1024;

/** How much of a node's refusal the log's line quotes. */
const MOST_QUOTED = 200;

/** The program that asks a node's socket one request, run by node itself. */
const ASKS = fileURLToPath(
	new URL("./nodes-program-asks.mjs", import.meta.url),
);

/** What one ask of a node came to: its line, or why it gave none. */
export type NodeAsked = { readonly line: string } | { readonly failed: string };

/** What one read of a node's program found, kept until the node restarts. */
interface Read {
	/** Which binding of the socket it was read from. */
	readonly bound: string;
	/** The program the node runs, where it named one this account may run. */
	readonly program?: string;
	/** Why it named none. */
	readonly why?: string;
	/** When it was read. */
	readonly at: number;
}

/** What a process knows of its nodes' programs, and whether its log was told. */
export interface Known {
	readonly reads: Map<string, Read>;
	told: boolean;
}

/** Nothing known yet. */
export function nothingKnown(): Known {
	return { reads: new Map(), told: false };
}

/** What this process knows. */
const KNOWN = nothingKnown();

/** What a read of the node's program looks through; each defaults to the real one. */
export interface NodeSight {
	/** Asks the node at a socket one request, and waits for its line. */
	readonly asks?: (socket: string, request: string) => NodeAsked;
	/** What tells one binding of a socket from the next, or nothing where none is bound. */
	readonly bound?: (socket: string) => string | undefined;
	/** The program in a build's `bin` that only root can change, or nothing. */
	readonly sealed?: (bin: string) => string | undefined;
	/** Says a line in the system's log. */
	readonly says?: (line: string) => void;
	readonly now?: () => number;
	/** What is known already; this process's own where none is given. */
	readonly known?: Known;
}

/**
 * The program to run as `mycelium`: the one the node of `env`'s realm
 * runs, by its whole path, or the search path's by name where the node
 * names none this account may run.
 */
export function nodesMycelium(
	env: NodeJS.ProcessEnv = process.env,
	sight: NodeSight = {},
): string {
	if (env[SWITCH] === "off") return BY_NAME;
	const socket = workerSocket(env) ?? nodeSocket(env);
	if (socket === undefined) return BY_NAME;
	const bound = (sight.bound ?? boundAs)(socket);
	if (bound === undefined) return BY_NAME;
	const known = sight.known ?? KNOWN;
	const now = (sight.now ?? Date.now)();
	const kept = known.reads.get(socket);
	const stands =
		kept !== undefined &&
		kept.bound === bound &&
		(kept.program !== undefined || now - kept.at < ASKS_AGAIN_MS);
	const read = stands
		? kept
		: { bound, at: now, ...readAt(socket, env, sight) };
	known.reads.set(socket, read);
	if (read.program !== undefined) return read.program;
	if (!known.told) {
		known.told = true;
		(sight.says ?? inTheLog)(
			unknownSaid(socket, read.why ?? "it gave no reason"),
		);
	}
	return BY_NAME;
}

/**
 * The folder holding the node's `mycelium`, for a search path that is
 * to find it first, or nothing where {@link nodesMycelium} runs the
 * search path's own.
 */
export function nodesFolder(
	env: NodeJS.ProcessEnv = process.env,
	sight: NodeSight = {},
): string | undefined {
	const program = nodesMycelium(env, sight);
	return program === BY_NAME ? undefined : dirname(program);
}

/**
 * The `mycelium` in the system's own profile, links followed, with
 * nothing on the way to it anyone's but root's, or nothing. For a
 * caller that runs it unfenced on a word a fenced command could have
 * led it to, which takes no program a socket names: the profile's link
 * moves with each switch of the machine, so it is never a session's
 * old one either.
 */
export function systemsMycelium(
	folders: readonly string[] = systemFolders(),
): string | undefined {
	return systemProgram(BY_NAME, folders);
}

/** What the log is told where a node names no program to run. */
function unknownSaid(socket: string, why: string): string {
	return `pi: this machine's node at ${socket} named no mycelium this session may run (${why}), so its commands run the one on its search path, which may be an older build than the node's and write over what a newer one wrote. They run the node's from the first command after its socket answers Stood with the build it runs.`;
}

/** The program the node at `socket` runs, or why it names none. */
function readAt(
	socket: string,
	env: NodeJS.ProcessEnv,
	sight: NodeSight,
): Pick<Read, "program" | "why"> {
	let machine: string;
	try {
		machine = thisMachineRead(env);
	} catch (error) {
		const how = error instanceof Error ? error.message : String(error);
		return { why: `this machine's name couldn't be read to ask it by: ${how}` };
	}
	const request = JSON.stringify({ Stood: { machine } });
	const asked = (sight.asks ?? asksAt)(socket, request);
	if ("failed" in asked) return { why: asked.failed };
	const build = buildSaid(asked.line);
	if ("why" in build) return build;
	const program = (sight.sealed ?? sealedIn)(join(build.path, "bin"));
	return program === undefined
		? {
				why: `the build it runs, ${build.path}, holds no bin/mycelium that root alone can change and this account can run`,
			}
		: { program };
}

/** The build a node's answer to `Stood` names, or why it names none. */
function buildSaid(
	line: string,
): { readonly path: string } | { readonly why: string } {
	let said: unknown;
	try {
		said = JSON.parse(line);
	} catch {
		// A line that is no JSON is no answer a node gives.
		return { why: "what it answered is no answer of a node's" };
	}
	if (!isRecord(said))
		return { why: "what it answered is no answer of a node's" };
	if (typeof said.Err === "string") {
		return { why: `it refused: ${said.Err.slice(0, MOST_QUOTED)}` };
	}
	const stood = isRecord(said.Ok) ? said.Ok.Stood : undefined;
	if (!isRecord(stood)) return { why: "it answered another ask" };
	const path = stood.path;
	if (typeof path !== "string" || !path.startsWith("/")) {
		return { why: "the program it runs lies in no build of its store" };
	}
	return { path };
}

/** The file bound at `socket` now, told from any bound there before or after. */
function boundAs(socket: string): string | undefined {
	try {
		const file = statSync(socket);
		return `${file.dev}:${file.ino}:${file.ctimeMs}`;
	} catch {
		// Nothing is bound there: no node serves it.
		return undefined;
	}
}

/** `bin`'s `mycelium`, where root alone can change it and this account can run it. */
function sealedIn(bin: string): string | undefined {
	return systemProgram(BY_NAME, [bin]);
}

/** Asks the node at `socket` by a node process of its own, run to its end. */
function asksAt(socket: string, request: string): NodeAsked {
	const ran = spawnSync(process.execPath, [ASKS, socketName(socket), request], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "pipe"],
		timeout: ASKS_WITHIN_MS,
		maxBuffer: MOST_ANSWER_BYTES,
	});
	const code = (ran.error as NodeJS.ErrnoException | undefined)?.code;
	if (code === "ETIMEDOUT") {
		return { failed: `it didn't answer within ${ASKS_WITHIN_MS / 1000} s` };
	}
	if (ran.error !== undefined) {
		return { failed: `the ask couldn't be run: ${code ?? ran.error.message}` };
	}
	const [line] = (ran.stdout ?? "").split("\n");
	if (ran.status === 0 && line) return { line };
	const aside = (ran.stderr ?? "").trim().slice(0, MOST_QUOTED);
	return { failed: `it gave no answer: ${aside || `exit ${ran.status}`}` };
}

/** Says `line` in the system's log, as a warning, and waits for nothing. */
function inTheLog(line: string): void {
	sayInJournal(line, journalCommand("warning"));
}

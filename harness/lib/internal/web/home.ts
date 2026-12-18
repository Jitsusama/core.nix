/**
 * The road a read takes to the person's own machine, as this machine
 * has it: its node, asked through `mycelium`, and the machine that
 * made this one, which is the one machine a worker's act reaches
 * (`lib/core/web/at-home.ts` says what is asked and what comes back).
 *
 * A machine that names no worker socket was made by none, so it has
 * no such road and a read there stays as it was. A strict session has
 * none either: it is the kind started for work that reads a stranger's
 * text, and a page read with the person's sign-in is not handed to
 * one. The fence a session declared is the one mark the harness keeps
 * of that, so a session under any other fence asks.
 */

import { execFile } from "node:child_process";
import {
	type AsksHome,
	askingHome,
	type HomeRoad,
	type Ran,
} from "../../core/web/at-home.ts";
import { workerSocket } from "../../mesh/worker-socket.ts";
import { isMachineName, thisMachine } from "../machine/machine.ts";
import { isRecord } from "../record.ts";
import { SANDBOX_VARIABLE } from "../sandbox/sandbox.ts";

/** The most a page read at home is taken as: a whole DOM and eight tiles. */
const ANSWER_MOST_BYTES = 48 * 1024 * 1024;

/** How long one ask of the person's own machine may take. */
const ASK_WALL_MS = 3 * 60_000;

/** How long the node may take to list its machines. */
const MACHINES_WALL_MS = 10_000;

/** The most a listing of machines is read as. */
const MACHINES_MOST_BYTES = 16 * 1024 * 1024;

/**
 * Run `mycelium` with `words` from the root, and say how it ended.
 * `input` is written to its standard input, which is then closed.
 */
function mycelium(
	words: readonly string[],
	limits: { wallMs: number; mostBytes: number },
	signal?: AbortSignal,
	input?: string | Uint8Array,
): Promise<Ran> {
	return new Promise((answer) => {
		const child = execFile(
			"mycelium",
			[...words],
			{
				// From the root, as lib/mesh runs it, since a session's
				// folder may be a tree a sweep has taken.
				cwd: "/",
				encoding: "utf8",
				maxBuffer: limits.mostBytes,
				timeout: limits.wallMs,
				...(signal ? { signal } : {}),
			},
			(error, stdout, stderr) => {
				if (error === null) return answer({ code: 0, stdout, stderr });
				const code = typeof error.code === "number" ? error.code : null;
				answer({
					code,
					stdout,
					stderr: code === null ? `${stderr}${error.message}` : stderr,
				});
			},
		);
		if (input === undefined) return;
		// A run that ends before it reads says why by how it ended.
		child.stdin?.on("error", () => undefined);
		child.stdin?.end(input);
	});
}

/** The machine that made `machine`, as the node's listing says it. */
export function madeBy(listing: string, machine: string): string | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(listing);
	} catch {
		// No listing this reads: no machine is named.
		return undefined;
	}
	const machines =
		isRecord(answer) && isRecord(answer.Ok) ? answer.Ok.Machines : undefined;
	if (!Array.isArray(machines)) return undefined;
	const own = machines.find(
		(one: unknown) => isRecord(one) && one.name === machine,
	);
	const maker = isRecord(own) ? own.made_by : undefined;
	return isMachineName(maker) ? maker : undefined;
}

/** This machine's road to the person's own, through its node. */
export function homeRoad(env: NodeJS.ProcessEnv = process.env): HomeRoad {
	return {
		home: async (signal) => {
			if (workerSocket(env) === undefined) return undefined;
			const listed = await mycelium(
				["machines", "-o", "json"],
				{ wallMs: MACHINES_WALL_MS, mostBytes: MACHINES_MOST_BYTES },
				signal,
			);
			if (listed.code !== 0) return undefined;
			return madeBy(listed.stdout, thisMachine(env));
		},
		acts: (words, signal, input) =>
			mycelium(
				words,
				{ wallMs: ASK_WALL_MS, mostBytes: ANSWER_MOST_BYTES },
				signal,
				input,
			),
	};
}

/**
 * How this session's reads ask the person's own machine, or nothing
 * for a strict session, whose reads never do.
 */
export function asksHome(
	env: NodeJS.ProcessEnv = process.env,
): AsksHome | undefined {
	if (env[SANDBOX_VARIABLE]?.trim() === "strict") return undefined;
	return askingHome(homeRoad(env));
}

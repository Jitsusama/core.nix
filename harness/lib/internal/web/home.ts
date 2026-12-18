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

import {
	type AsksHome,
	askingHome,
	type HomeRoad,
} from "../../core/web/at-home.ts";
import { workerSocket } from "../../mesh/worker-socket.ts";
import { isMachineName, thisMachine } from "../machine/machine.ts";
import { machinesIn, machinesListed, mycelium } from "../machine/node.ts";
import { SANDBOX_VARIABLE } from "../sandbox/sandbox.ts";

/** The most a page read at home is taken as: a whole DOM and eight tiles. */
const ANSWER_MOST_BYTES = 48 * 1024 * 1024;

/** How long one ask of the person's own machine may take. */
const ASK_WALL_MS = 3 * 60_000;

/** How long the node may take to list its machines. */
const MACHINES_WALL_MS = 10_000;

/** The machine that made `machine`, as the node's listing says it. */
export function madeBy(listing: string, machine: string): string | undefined {
	const maker = machinesIn(listing).find(
		(one) => one.name === machine,
	)?.made_by;
	return isMachineName(maker) ? maker : undefined;
}

/** This machine's road to the person's own, through its node. */
export function homeRoad(env: NodeJS.ProcessEnv = process.env): HomeRoad {
	return {
		home: async (signal) => {
			if (workerSocket(env) === undefined) return undefined;
			const listed = await machinesListed(MACHINES_WALL_MS, signal);
			return listed === undefined
				? undefined
				: madeBy(listed, thisMachine(env));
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

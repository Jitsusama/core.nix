/**
 * Whether the node of the worker machine a session stands on wakes a
 * parked session for a mesh message.
 *
 * A worker machine's node wakes a parked session's hold itself for a
 * message that gives it a turn (mycelium's `node/worker/rouse.rs`),
 * and has since the build of 13 December that judges a wake only where
 * the holds can be read. An older node wakes one for a steer alone, so
 * a session the idle clock parked there would lie unwoken under every
 * question put to it. A node says the commit time of the build it runs
 * as the `revision` of its own machine's row in `mycelium machines`,
 * and says none where it can't; a session asks through its worker
 * socket, as any `mycelium` verb does there.
 *
 * It is a time and not a commit, so a build cut from a branch that
 * left main before the wake and committed after it would pass; none is
 * cut so (VTE40Q, 16 December).
 */

import { spawnSync } from "node:child_process";
import { machineNameHere } from "../internal/carry/machine-here.ts";
import { messageOf } from "../internal/carry/message.ts";
import { isRecord } from "../internal/record.ts";

/**
 * The commit time, in seconds, of the first node build held to wake a
 * parked session for a message: 13 December 2026, 18:12:11 UTC.
 */
export const WAKES_SINCE = 1_797_185_531;

/** How long the node gets to answer before no answer is taken. */
const ANSWERS_WITHIN_MS = 10_000;

/** How a program ended, and what it printed. */
export interface Ran {
	readonly status: number | null;
	readonly stdout: string;
}

/** Runs a program by name with its words, waiting for its end. */
export type Runs = (program: string, words: readonly string[]) => Ran;

/** Runs a program found by its name, stopped where it doesn't end. */
export const byName: Runs = (program, words) => {
	const ran = spawnSync(program, [...words], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "ignore"],
		timeout: ANSWERS_WITHIN_MS,
	});
	return { status: ran.status, stdout: ran.stdout ?? "" };
};

/**
 * Why this machine's node can't be taken to wake a parked session for
 * a message, or nothing where it says a build that does. Anything
 * short of that says why: a name unread, a node that doesn't answer,
 * a row with no revision or one from before {@link WAKES_SINCE}.
 */
export function nodeWakesNot(
	env: NodeJS.ProcessEnv = process.env,
	runs: Runs = byName,
): string | undefined {
	let revision: unknown;
	try {
		const ran = runs("mycelium", [
			"machines",
			machineNameHere(env),
			"-o",
			"json",
		]);
		if (ran.status !== 0) {
			return `its node didn't say what build it runs (exit ${ran.status ?? "none"}), so nothing shows it would wake a parked session for a message`;
		}
		const said: unknown = JSON.parse(ran.stdout);
		const answer = isRecord(said) && isRecord(said.Ok) ? said.Ok : {};
		revision = isRecord(answer.Machine) ? answer.Machine.revision : undefined;
	} catch (error) {
		return `its node's build couldn't be read (${messageOf(error)}), so nothing shows it would wake a parked session for a message`;
	}
	if (typeof revision !== "number") {
		return "its node doesn't say what build it runs, so nothing shows it would wake a parked session for a message";
	}
	return revision >= WAKES_SINCE
		? undefined
		: "its worker machine's node is a build from before 13 December, which wakes a parked session for a steer alone and never for a message";
}

/**
 * What starts a command where a session's own commands run, for a
 * part of pi that runs one with no turn of the agent's: a check its
 * session wrote (mesh-workflow's own-checks.ts) and the carry's read
 * of a checkout a fenced command can write (carry/fenced-run.ts).
 *
 * Such a command starts from the session's conversation's
 * environment, with what is offered to its commands and nothing asked
 * on the person's screen, under its ssh guard, inside its sandbox and
 * placed as its shell places a command. It is not what pi's own bash
 * tool starts: that adds pi's folder of programs to `PATH`, the
 * settings' shell and their command prefix, and this adds none.
 *
 * Whoever starts it gives the text to the shell the session's
 * commands start in (`shellHere`), in the variable a fence's text
 * travels in (`FENCE_TEXT`, run by `RUN_FENCE_TEXT`), since that text
 * can hold a token and a process's arguments show to every user.
 */

import { homedir } from "node:os";
import { sessionEnv } from "../../core/session/env.ts";
import { commandWrapFor } from "../fence/fence-mac-command.ts";
import { placedCommand } from "../priority/place.ts";
import type { Sandbox } from "../sandbox/sandbox.ts";
import { offeredShellEnvironment, WITHOUT_INTERACTION } from "./environment.ts";
import { guardedEnvironment, type SshGuard } from "./ssh-guard.ts";

/** How a command of a session's is started: its shell text and its environment. */
export interface SessionCommand {
	/** The text that runs `command` in the session's folder, inside its sandbox. */
	readonly text: (command: string) => string;
	/** The environment that text is started with, and nothing more. */
	readonly env: NodeJS.ProcessEnv;
}

/**
 * How a command is started where the commands of `place`'s session
 * run, inside `drawn`, its sandbox, under the ssh guard `guard` reads;
 * nothing where that sandbox can't be laid or the guard throws, so
 * nothing is run there rather than run outside it.
 */
export async function sessionCommand(
	place: { readonly session: string; readonly cwd: string },
	drawn: Sandbox,
	guard: () => Promise<SshGuard>,
): Promise<SessionCommand | undefined> {
	if (drawn.kind === "refused") return undefined;
	const read = await guard().catch(() => undefined);
	if (!read) return undefined;
	const env = guardedEnvironment(
		{
			...sessionEnv(place.session).snapshot(),
			...offeredShellEnvironment(place.session),
			...WITHOUT_INTERACTION,
			PI_SESSION_ID: place.session,
		},
		read,
		drawn.kind === "seatbelt" ? drawn.asked : drawn.kind,
	);
	const wrap = commandWrapFor(drawn, { cwd: place.cwd, env }, homedir());
	return {
		text: (command) => placedCommand(command, place.cwd, wrap),
		env,
	};
}

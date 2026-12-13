/**
 * The fence pi's file tools are held to in one conversation, judged as
 * the sandbox-file interceptor judges each call, so code that acts on a
 * file in pi's own unfenced process for a conversation (the unread-write
 * guard's copy) asks the same rule first rather than trusting that the
 * interceptor ran before it.
 */

import { homedir } from "node:os";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionKeyOf } from "../../core/session/identity.ts";
import { FENCE } from "../fence/fence.ts";
import { type MachineHidden, machineHidden } from "../fence/fence-hidden.ts";
import { offeredShellEnvironment } from "../shell/environment.ts";
import { SANDBOX_VARIABLE } from "./sandbox.ts";
import { filesFence, fileToolRefusal } from "./sandbox-files.ts";

/**
 * The environment a conversation's file tools are judged in: pi's own,
 * what the shell offers each command, and the conversation calling as
 * the shell names it to its commands, since pi's own environment names
 * none on a host, or the one it started as after a new session or a
 * resume (on 15 November the write tool refused every tree a session
 * held).
 */
export function sessionFileEnv(ctx: ExtensionContext): NodeJS.ProcessEnv {
	return {
		...process.env,
		...offeredShellEnvironment(),
		PI_SESSION_ID: sessionKeyOf(ctx),
	};
}

/**
 * Why the conversation's fence would refuse its `tool` on `path`, or
 * nothing when it would let it through. Judged with no skill folders,
 * which only ever widen what may be read, so it refuses at least what
 * the interceptor would.
 */
export function sessionFileRefusal(
	tool: "read" | "write",
	path: string,
	ctx: ExtensionContext,
	skills: readonly string[] = [],
): string | undefined {
	return fileToolRefusal(
		{ toolName: tool, input: { path } },
		{ cwd: ctx.cwd, env: sessionFileEnv(ctx), home: homedir(), skills },
	);
}

/**
 * Why the agent fence would refuse a read of `path` in this
 * conversation, whatever sandbox the conversation itself asked, or
 * nothing. A copy pi's own process makes lands where fenced commands
 * read, so what the fence hides (a key, a registry token) must not be
 * copied there by a conversation that runs unfenced.
 *
 * Where the machine's own hidden places are refused, a conversation
 * that itself runs unfenced is judged by the package's list and by
 * whatever rows the refusal still read (one the disk contradicts, or
 * another config home naming more, was read whole), alone by the
 * package's where none could be; one that is fenced is refused as its
 * tools are. The unfenced one
 * is who mends the config, and reads any file by its shell besides: a
 * refusal here would tell each of its writes that the file is a key,
 * the write that mends the config among them. What that costs, where
 * no row could be read: a copy it makes meanwhile of a place the
 * machine hides lies where fenced commands read once the config is
 * mended.
 */
export function fenceReadRefusal(
	path: string,
	ctx: ExtensionContext,
	hidden: () => MachineHidden = () => machineHidden(homedir()),
): string | undefined {
	const env = sessionFileEnv(ctx);
	const unfenced = filesFence(env) === "none";
	return fileToolRefusal(
		{ toolName: "read", input: { path } },
		{
			cwd: ctx.cwd,
			env: { ...env, [SANDBOX_VARIABLE]: FENCE },
			home: homedir(),
			skills: [],
			hidden: () => {
				const machine = hidden();
				return unfenced && "refused" in machine
					? { places: machine.read ?? [], from: "" }
					: machine;
			},
		},
	);
}

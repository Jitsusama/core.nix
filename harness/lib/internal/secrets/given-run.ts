/**
 * A command run on this machine with a released value: what the
 * passwords daemon does on the person's own machine for an ask made
 * there, done here for an ask whose value came sealed from it
 * (sealed.ts), so a session on a cloud machine can use a secret on its
 * own tree.
 *
 * The value stands in the command's one variable and nowhere else. It
 * goes to the command's shell over its standard input, which a shell
 * line reads into the variable and exports before it starts the
 * command with an empty input: so it is on no command line, in no
 * file, and never in the environment of pi or of what wraps the
 * command, whose fence would not pass a variable named as a credential
 * is anyway. The command is its words, each quoted, never a shell
 * line, and runs inside the wrap the session's own commands run in,
 * in the folder asked for, for as long as the ask said.
 *
 * What it prints on either output comes back as one text, the value
 * masked and the whole cut at a cap (masked.ts). The buffer the value
 * came in is overwritten once it has been handed over.
 */

import { spawn } from "node:child_process";
import { quoted } from "../sandbox/sandbox-shell.ts";
import { MOST_OUTPUT_BYTES, masked } from "./masked.ts";
import { mayBeGiven } from "./secret-ask.ts";

/** What its shell exits with where the value never reached it. */
const VALUE_UNREAD = 125;

/** A command to run here with a released value. */
export interface GivenRun {
	/** The command, as words. */
	readonly argv: readonly string[];
	/** The variable the value stands in. */
	readonly given: string;
	/** The folder it runs in. */
	readonly tree: string;
	/** How long it may run, in milliseconds. */
	readonly limitMs: number;
	/** What it is started with, the value aside. */
	readonly env: NodeJS.ProcessEnv;
	/** The shell that starts it. */
	readonly shell: string;
	/** The wrap the session's commands run in; none where they run as they are. */
	readonly wrap?: (command: string) => string;
	/** Stops it, as when its ask is taken back. */
	readonly signal: AbortSignal;
}

/** How a command run here ended. */
export interface GivenRan {
	/** Its exit code; null when it was stopped or never started. */
	readonly exit: number | null;
	/** What it printed, the value masked. */
	readonly output: string;
	/** Whether the output was cut at its cap. */
	readonly cut: boolean;
	/** Whether it was stopped by its signal, not its limit. */
	readonly stopped?: true;
	/** Why it never started, where it didn't. */
	readonly refused?: string;
}

/** A run that never started, and why. */
function unstarted(refused: string): GivenRan {
	return { exit: null, output: "", cut: false, refused };
}

/**
 * The shell line that reads the value from its input into `given`,
 * exports it and becomes the command, its input emptied.
 */
function lineFor(given: string, argv: readonly string[]): string {
	return [
		`IFS= read -r -d '' ${given} || exit ${VALUE_UNREAD}`,
		`export ${given}`,
		`exec ${argv.map(quoted).join(" ")} </dev/null`,
	].join("\n");
}

/**
 * Runs `run`'s command with `value` in its one variable and says how
 * it ended. Nothing runs, and why is said, where the variable's name
 * can't carry a value, the command has no words, the value holds a
 * byte no variable holds, or the shell can't be started. `value` is
 * overwritten before this answers, however it ends.
 */
export function runGiven(run: GivenRun, value: Buffer): Promise<GivenRan> {
	const secret = value.toString("utf8");
	const refused = !mayBeGiven(run.given)
		? `${run.given} can't carry a value`
		: run.argv.length === 0
			? "the command has no words"
			: value.includes(0)
				? "the value holds a byte no variable can"
				: undefined;
	if (refused !== undefined) {
		value.fill(0);
		return Promise.resolve(unstarted(refused));
	}
	const line = lineFor(run.given, run.argv);
	return new Promise((resolve) => {
		const child = spawn(run.shell, ["-c", run.wrap ? run.wrap(line) : line], {
			cwd: run.tree,
			env: run.env,
			stdio: ["pipe", "pipe", "pipe"],
			// A group of its own, so its limit stops all it started.
			detached: true,
		});
		const kept: Buffer[] = [];
		let size = 0;
		let short = false;
		// Twice the cap is read, so masking has the text whole at the cut.
		const keep = (part: Buffer) => {
			const room = 2 * MOST_OUTPUT_BYTES - size;
			if (part.length > room) short = true;
			if (room <= 0) return;
			kept.push(part.subarray(0, room));
			size += Math.min(part.length, room);
		};
		child.stdout.on("data", keep);
		child.stderr.on("data", keep);
		let how: "limit" | "stopped" | undefined;
		const stop = (why: "limit" | "stopped") => {
			how ??= why;
			try {
				if (child.pid !== undefined) process.kill(-child.pid, "SIGKILL");
			} catch {
				// Gone already, which is what stopping it wanted.
			}
		};
		const stopped = () => stop("stopped");
		const limit = setTimeout(() => stop("limit"), run.limitMs);
		run.signal.addEventListener("abort", stopped, { once: true });
		const ended = (ran: GivenRan) => {
			clearTimeout(limit);
			run.signal.removeEventListener("abort", stopped);
			value.fill(0);
			resolve(ran);
		};
		child.on("error", (error) => {
			ended(unstarted(`its shell couldn't be started: ${error.message}`));
		});
		child.on("close", (code) => {
			const said = masked(Buffer.concat(kept).toString("utf8"), secret, short);
			if (how === undefined && code === VALUE_UNREAD && said.said === "") {
				ended(unstarted("the value never reached the command's shell"));
				return;
			}
			ended({
				exit: how === undefined ? code : null,
				output: said.said,
				cut: said.cut,
				...(how === "stopped" ? { stopped: true as const } : {}),
			});
		});
		child.stdin.on("error", () => {
			// A shell that never started takes no input: its own error says so.
		});
		// One NUL ends what the shell reads, and the value holds none. The
		// copy handed over is overwritten once it is written.
		const handed = Buffer.concat([value, Buffer.from([0])]);
		child.stdin.end(handed, () => handed.fill(0));
		if (run.signal.aborted) stopped();
	});
}

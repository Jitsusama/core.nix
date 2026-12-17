/**
 * Commands run inside one session's fence, as an arrival's `Exec`.
 *
 * A done file is what a fenced session wrote, and an arrival runs as
 * the person: an origin it names, given to git out here, is cloned
 * with the person's own keys and logins, into a tree the session
 * then reads. So where a fence is named for the arriving session,
 * the git of a tree made from that address runs inside the fence
 * ([`arrive-tree.ts`](arrive-tree.ts)), where it reaches what the
 * session's own commands reach and no more.
 *
 * All of a tree's git, never some of it: a clone made inside takes
 * its hooks from the settings git reads in there, which the session
 * writes, and a git run out here in the same tree afterwards would
 * run them as the person.
 *
 * A fenced run answers its standard output alone, and only where it
 * ended 0 ([`fenced-ran.ts`](fenced-ran.ts)), while an arrival's
 * lines are made of what git said of why it failed. So the command
 * is run by a line of shell that ends 0 whatever the command did and
 * writes three things down the one pipe: what it wrote, a NUL, then
 * what it said and how it exited. A shell drops a NUL from what it
 * captures, so the last NUL on the pipe is the line's own.
 */

import type { Exec, ExecResult } from "../../core/exec/index.ts";
import { quoted } from "../sandbox/sandbox-shell.ts";
import type { Fenced } from "./fenced-ran.ts";
import { messageOf } from "./message.ts";

/**
 * The runs of the arriving session inside its fence, standing in
 * `folder`, which is there; nothing where no fence can be laid for
 * it, and it may throw why.
 */
export type FenceAt = (folder: string) => Promise<Fenced | undefined>;

/**
 * The most a fenced command may write and say, in bytes: a listing
 * of every branch of a repository of some hundred thousand branches
 * fits, and a pipe that never ends is stopped.
 */
const SAID_MOST = 64 * 1024 * 1024;

/** The exit answered for a command that wasn't run, or whose answer wasn't whole. */
const EXIT_UNANSWERED = 126;

/**
 * How the line marks the exit it read, on a line of its own after
 * what the command said, whether or not that ended a line.
 */
const EXITED = /\nrc=(\d{1,3})\n$/;

/**
 * The shell text that runs `command` with `args`, each one word, and
 * answers as the note above says. In English, since what git says is
 * matched, as the arrival's own git is run.
 */
function lineFor(command: string, args: readonly string[]): string {
	const words = [command, ...args].map(quoted).join(" ");
	return [
		"LC_ALL=C; export LC_ALL",
		`{ said=$( { ${words} 1>&3; rc=$?; echo; echo "rc=$rc"; } 2>&1 ); } 3>&1`,
		`printf '\\0%s\\n' "$said"`,
	].join("; ");
}

/** How a command that wasn't run inside the fence opens what it says. */
const UNRUN =
	"fatal: it wasn't run, since it runs only inside this session's fence, ";

/** A command that wasn't run inside the fence, as git would say a failure of its own. */
function unanswered(why: string): ExecResult {
	return { code: EXIT_UNANSWERED, stdout: "", stderr: `${UNRUN}${why}` };
}

/**
 * Why `result` is no answer of its command's: it wasn't run inside
 * the fence, or its answer wasn't whole. Nothing where the command
 * answered, failed or not, so a caller that reads a failure as a fact
 * of the tree can tell one from a fence that ran nothing.
 */
export function unrunInFence(result: ExecResult): string | undefined {
	return result.code === EXIT_UNANSWERED && result.stderr.startsWith(UNRUN)
		? result.stderr
		: undefined;
}

/** What a run that ended 0 wrote down its pipe, taken apart; or that it wasn't whole. */
function answered(said: string): ExecResult {
	const cut = said.lastIndexOf("\0");
	const tail = cut === -1 ? "" : said.slice(cut + 1);
	const exited = EXITED.exec(tail);
	if (cut === -1 || exited === null) {
		return unanswered("and what it answered there wasn't whole.");
	}
	return {
		code: Number(exited[1]),
		stdout: said.slice(0, cut),
		stderr: tail.slice(0, exited.index),
	};
}

/**
 * An `Exec` whose every command runs inside the fence `fence` lays
 * standing in `folder`, within `seconds` each at most and stopped as
 * its call's own signal fires. The fence is laid at the first command
 * and kept, so `folder` need only be there by then. Where none can be
 * laid, or a run is stopped or refused, the command answers as one
 * that failed, saying why: it is never run out here.
 */
export function fencedExec(
	fence: FenceAt,
	folder: string,
	seconds: number,
): Exec {
	let laid: Promise<Fenced | undefined> | undefined;
	return async (command, args) => {
		laid ??= fence(folder);
		let runs: Fenced | undefined;
		try {
			runs = await laid;
		} catch (error) {
			return unanswered(`which couldn't be laid: ${messageOf(error)}`);
		}
		if (runs === undefined) {
			return unanswered("and no fence can be laid for it on this machine.");
		}
		const ran = await runs.said(lineFor(command, args), {
			size: SAID_MOST,
			clockMs: seconds * 1000,
		});
		return ran.code === 0
			? answered(ran.said)
			: unanswered(
					`and its run there ended ${ran.code} before it answered: the fence refused it, as a strict one does every command in a plain clone, or it was stopped.`,
				);
	};
}

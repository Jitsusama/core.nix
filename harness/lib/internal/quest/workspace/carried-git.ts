/**
 * The git a session runs in a carried tree as it ends its hypha:
 * inside the fence laid for its commands, or as the person where none
 * is laid.
 *
 * Git runs what a tree's settings name, and a fenced session can
 * write a clone's settings, so its git is run inside that fence, as
 * an arrival's is (../../carry/fenced-run.ts). Why that is, and what
 * is judged of a tree by this git, `./carried-here.ts` says.
 *
 * It stands apart from that file since starting a fence reads the
 * shell pi runs commands by, and the machine's sweep, which judges
 * and gives back the same trees by the same rules
 * (../../../core/work/carried-swept.ts), is a script plain node runs
 * with no pi beside it: it runs its own git, as the person, and
 * loads none of this.
 */

import { spawnExec } from "../../../core/exec/index.ts";
import type { FenceOf, SessionPlace } from "../../../core/quest/state.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { fencedFor, fenceLaid } from "../../carry/fenced-run.ts";
import { messageOf } from "../../carry/message.ts";
import { sandboxFor } from "../../sandbox/sandbox.ts";
import { quoted } from "../../sandbox/sandbox-shell.ts";
import { shellHere } from "../../shell/shell-here.ts";
import { GIVE_BACK_GIT_MS, type GiveBackGit } from "./carried-here.ts";

/**
 * The most that is taken of what one git run inside a fence writes:
 * a tree that goes has a status that says nothing, and the rest say
 * a line or a few.
 */
const GIVE_BACK_SAID_BYTES = 1_048_576;

/**
 * The git the session at `place` runs in a carried tree as it ends
 * its hypha: inside the fence `fence` lays for its commands, or as
 * the person where none is laid. Answers why no git can be run where
 * a fence is laid and can't be started, or where no session is known
 * to ask one for. Stopped as `ending` aborts.
 */
export async function gitToGiveBack(
	place: SessionPlace | undefined,
	ending?: AbortSignal,
	fence?: FenceOf,
): Promise<GiveBackGit | string> {
	const plain = (): GiveBackGit => ({
		exec: spawnExec({
			timeoutMs: GIVE_BACK_GIT_MS,
			...(ending ? { signal: ending } : {}),
		}),
		fenced: false,
	});
	if (!place) {
		return fence === undefined && !fenceLaid(sandboxFor())
			? plain()
			: "its git is run inside a session's fence, and the seal couldn't say which session ends the hypha";
	}
	let runs: Awaited<ReturnType<FenceOf>>;
	try {
		runs = await (fence ?? ((at) => fencedFor(at, sandboxFor(), shellHere)))(
			place,
		);
	} catch (error) {
		return `its git is run inside this session's fence, which couldn't be started: ${oneLine(messageOf(error))}`;
	}
	if (!runs) return plain();
	const { said } = runs;
	return {
		fenced: true,
		exec: async (command, args) => {
			const ran = await said([command, ...args].map(quoted).join(" "), {
				size: GIVE_BACK_SAID_BYTES,
				clockMs: GIVE_BACK_GIT_MS,
				...(ending ? { ending } : {}),
			});
			// Its standard error is read by nobody (fenced-run.ts).
			return { code: ran.code, stdout: ran.said, stderr: "" };
		},
	};
}

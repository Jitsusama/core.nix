/**
 * What the tests of `mesh_sprout`'s answer share: a runner that answers
 * what a case gives it, what a node answers a start, and who asks.
 */

import type { sproutFrom } from "../../../../extensions/mesh-workflow/tools/sprout.ts";
import type { Ran, RunProgram } from "../../../../lib/mesh/sprout.ts";

export { STARTED } from "../../../lib/mesh/support/sprout.ts";

/** A runner that answers `ran` and keeps the arguments it was given. */
export function answering(ran: Ran): {
	run: RunProgram;
	args: (readonly string[])[];
} {
	const args: (readonly string[])[] = [];
	return {
		args,
		run: async (_program, given) => {
			args.push(given);
			return ran;
		},
	};
}

/** A runner that answers each of `rans` in turn, keeping what it was given. */
export function inTurn(rans: readonly Ran[]): {
	run: RunProgram;
	args: (readonly string[])[];
} {
	const args: (readonly string[])[] = [];
	return {
		args,
		run: async (_program, given) => {
			args.push(given);
			return rans[args.length - 1] ?? { code: 1, stdout: "", stderr: "" };
		},
	};
}

/** What a worker's sprout answers: the lane's hold and its machine, no more. */
export const SPROUTED = JSON.stringify({
	Ok: { Sprouted: { held: "221afaaf", machine: "skiff" } },
});

/** A worker's start that began. */
export const BEGAN: Ran = { code: 0, stdout: SPROUTED, stderr: "" };

/** A node's refusal `why`, as `mycelium sprout -o json` prints one it was answered. */
export const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

/** A worker's seat, which names each start it asks as `name`. */
export const seat = (name = "sprout-17-4bca") => ({
	worker: true,
	name: () => name,
});

/** A session at its own node, which names each start it asks the same. */
export const AT_ITS_NODE = { worker: false, name: () => "sprout-17-4bca" };

/** How a mycelium whose node's own socket takes no name refuses one. */
export const TAKES_NO_NAME =
	"mycelium sprout: --once names a sprout a worker's session asks, which the node's own socket takes no name for\n";

/** The text an answer says. */
export const said = (answer: Awaited<ReturnType<typeof sproutFrom>>): string =>
	answer.content.map((part) => part.text).join("");

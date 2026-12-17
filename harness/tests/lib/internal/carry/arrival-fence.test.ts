/**
 * The fence an arrival lays for the session it brings: the stricter
 * of what its environment and its done file name, none where both
 * say none, and, where this machine lays one, a tree cloned through
 * it by real git with nothing run outside.
 */

import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	arrivalFence,
	arrivalFenceKind,
} from "../../../../lib/internal/carry/arrival-fence.ts";
import { arriveTree } from "../../../../lib/internal/carry/arrive-tree.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import { sandboxFor } from "../../../../lib/internal/sandbox/sandbox.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAhead,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** An environment naming `sandbox`, or none. */
const naming = (sandbox?: string): NodeJS.ProcessEnv =>
	sandbox === undefined ? {} : { PI_SANDBOX: sandbox };

describe("the fence an arrival lays for the session it brings", () => {
	it.each([
		["none", undefined, "none"],
		["none", "none", "none"],
		["none", "fence", "fence"],
		["none", "strict", "strict"],
		["fence", undefined, "fence"],
		["fence", "none", "fence"],
		["fence", "strict", "strict"],
		["strict", "none", "strict"],
		["strict", "fence", "strict"],
	] as const)(
		"is the stricter of %s, set for the arrival, and %s, named by its done file",
		(set, named, laid) => {
			expect(arrivalFenceKind(set, named)).toBe(laid);
		},
	);

	it("is none where neither names one, so the arrival runs as it does", () => {
		expect(
			[
				arrivalFence("s-arriving", undefined, naming()),
				arrivalFence("s-arriving", "none", naming("off")),
			],
			"no word, both saying none",
		).toEqual([undefined, undefined]);
	});

	it("is one where the done file names none and the arrival's own word names a fence", () => {
		expect(
			arrivalFence("s-arriving", "none", naming("fence")),
			"a done file saying none loosened it",
		).toBeTypeOf("function");
	});

	it("is one where only the done file names a fence", () => {
		expect(arrivalFence("s-arriving", "strict", naming())).toBeTypeOf(
			"function",
		);
	});
});

/** Whether this machine lays the agent fence: Linux, with both programs, and landrun runs. */
function laysHere(): boolean {
	const drawn = sandboxFor({ ...process.env, PI_SANDBOX: "fence" });
	if (drawn.kind !== "fence") return false;
	return spawnSync(drawn.landrun, ["--rwx", "/", "--", "true"]).status === 0;
}

// The road a fenced session's arrival takes on Linux: the fence's own
// wrap around the system's shell, and git started inside it. What is
// proven is that a clone, a bundle read from the handover's folder and
// a checkout all run there, in folders the arrival made out here.
describe.skipIf(!laysHere())(
	"a tree arriving through the fence this machine lays",
	() => {
		it("is cloned and stands at its head, with no git run outside", async () => {
			const origin = await bareOrigin(made);
			const leaving = await cloneAhead(
				origin,
				join(folder(made, "leaving"), "app"),
				"app",
			);
			const head = await git(leaving, "rev-parse", "HEAD");
			const from = folder(made, "handover");
			await git(
				leaving,
				"bundle",
				"create",
				"-q",
				join(from, "app.bundle"),
				"origin/main..topic-app",
			);
			const home = folder(made, "arriving");
			const tree: HandedTree = {
				// Deep in its home, so no repository lies beside it to read.
				path: "~/state/work/pi/trees/app-topic",
				origin,
				branch: "topic-app",
				head,
				needs: [],
				bundle: "app.bundle",
				own: true,
			};
			const outside: string[] = [];
			const asItself: Exec = (command, args) => {
				outside.push([command, ...args].join(" "));
				return exec(command, args);
			};

			const came = await arriveTree(asItself, tree, from, {
				home,
				trees: join(home, "state", "work", "pi", "trees"),
				left: () => 600,
				inFence: arrivalFence("s-arriving", "fence", process.env),
			});

			expect(came.did, came.why).toBe("cloned");
			expect(
				await git(
					join(home, "state", "work", "pi", "trees", "app-topic"),
					"rev-parse",
					"HEAD",
				),
			).toBe(head);
			expect(outside, "what the arrival ran as itself").toEqual([]);
		}, 180_000);
	},
);

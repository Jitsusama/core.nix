/**
 * The fence an arrival lays for the session it brings: the stricter
 * of what its environment and its done file name, none where both
 * say none, and, where this machine lays one, a tree cloned through
 * it by real git with nothing run outside.
 */

import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalFence,
	arrivalFenceKind,
} from "../../../../lib/internal/carry/arrival-fence.ts";
import {
	arriveTree,
	treesHere,
} from "../../../../lib/internal/carry/arrive-tree.ts";
import { oneAfterAnother } from "../../../../lib/internal/carry/several-at-once.ts";
import { sandboxFor } from "../../../../lib/internal/sandbox/sandbox.ts";
import { git } from "../../../support/git-fixture.ts";
import { handedAhead, ranAsItself, removeAll } from "./support/machines.ts";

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
		).toMatchObject({ strict: false });
	});

	it("is a strict one where only the done file names one", () => {
		expect(arrivalFence("s-arriving", "strict", naming())).toMatchObject({
			strict: true,
		});
	});
});

describe("what an arrival's trees are made with", () => {
	it("is the fence of the session asked to arrive, as its done file names it, and the arrival's own stop", () => {
		const at = async () => undefined;
		const asked: unknown[] = [];
		const stop = new AbortController();

		const here = treesHere(
			{
				session: "s-arriving",
				signal: stop.signal,
				fenceFor: (session, named) => {
					asked.push([session, named]);
					return { at, strict: true };
				},
			},
			"strict",
			undefined,
			oneAfterAnother(),
		);

		expect(asked).toEqual([["s-arriving", "strict"]]);
		expect(here).toMatchObject({ inFence: at, strict: true });
		expect(here.stopped).toBe(stop.signal);
		expect(here.grants, "with no session to write down").toBeUndefined();
	});

	it("is no fence where none is named for its session", () => {
		const here = treesHere(
			{ session: "s-arriving", fenceFor: () => undefined },
			undefined,
			undefined,
			oneAfterAnother(),
		);

		expect([here.inFence, here.strict]).toEqual([undefined, undefined]);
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
			// Deep in its home, so no repository lies beside it to read.
			const { head, from, home, tree } = await handedAhead(
				made,
				"~/state/work/pi/trees/app-topic",
			);
			const { outside, asItself } = ranAsItself();

			const came = await arriveTree(asItself, tree, from, {
				home,
				trees: join(home, "state", "work", "pi", "trees"),
				left: () => 600,
				inFence: arrivalFence("s-arriving", "fence", process.env)?.at,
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

/**
 * A change a queue lands has its branch ended as it lands.
 *
 * A merge through the tool ends the branch it merged, but one a queue
 * only accepted merges minutes or hours after the call that asked,
 * and nothing came back for its branch: on 16 December 2026 one
 * repository's forty newest ended changes left twenty-two branches
 * standing. These queue a change through the tool against real git
 * and a remote beside the checkout, land it as its queue would, and
 * read what the look that finds it landed leaves on each.
 */

import { rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { rememberSession } from "../../../../extensions/review-integration/engine.ts";
import { queuedHere } from "../../../../extensions/review-integration/queued.ts";
import {
	endsLandedBranch,
	LANDED_BRANCH,
} from "../../../../extensions/review-integration/queued-ending.ts";
import {
	type AuthoringCapabilities,
	type Change,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import {
	MERGES_ONLY,
	signedInAs,
	stubProvider,
	unused,
} from "../../../support/stub-provider.ts";
import {
	BRANCH,
	git,
	offer,
	PLAIN_FORGE,
	proposedHere,
	remoteBesideCheckout,
	stands,
	tidyChange,
	withRealCommands,
} from "../../support/forge-beside-checkout.ts";

// Each case runs some twenty real git commands, more than the default
// five seconds allow on a busy machine.
vi.setConfig({ testTimeout: 20_000 });

const QUEUES: AuthoringCapabilities = {
	...MERGES_ONLY,
	refusesWhileEnqueued: true,
	endsMergedBranch: true,
};

let root: string;
let origin: string;
let checkout: string;
let head: string;

beforeEach(() => {
	({ root, origin, checkout, head } = remoteBesideCheckout("queued-ends-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	rememberSession("01a1b240-2928-74b2-80e2-553612fecd1a");
	proposedHere();
});

afterEach(() => {
	rememberSession(undefined);
	vi.unstubAllEnvs();
	clearReviewProviders();
	clearTargetBindings();
	rmSync(root, { recursive: true, force: true });
});

/**
 * A forge whose merges a queue lands later: asked to merge it only
 * accepts, and `lands` is its queue moving the remote's trunk to the
 * change's head. It says a merged branch is the merge's to end unless
 * `ends` is false.
 */
function forge(ends = true) {
	let state: Change["state"] = "open";
	const proposal = (): Change => tidyChange(head, state);
	registerReviewProvider(
		stubProvider({
			...PLAIN_FORGE,
			capabilities: {
				authoring: ends ? QUEUES : { ...QUEUES, endsMergedBranch: false },
			},
			facets: {
				conversation: signedInAs("somebody"),
				changes: {
					fetch: async () => proposal(),
					diff: unused("diff a change"),
					list: async (_repo, filter) =>
						filter.state === "merged" && filter.head ? [proposal()] : [],
				},
				authoring: {
					propose: unused("propose a change"),
					edit: unused("edit a change"),
					close: unused("close a change"),
					merge: async () => ({ kind: "enqueued" as const }),
				},
			},
		}),
	);
	return {
		lands: () => {
			git("--git-dir", origin, "update-ref", "refs/heads/main", head);
			state = "merged";
		},
	};
}

/**
 * Ask the merge through the tool, from the checkout, with real git,
 * then run `after` and what a look does for each change it finds
 * landed. What the session was told of a landed change's branch.
 */
function queuedThen(after: () => void): Promise<unknown[]> {
	return withRealCommands(async (stub) => {
		await offer(stub, {
			action: "merge",
			person: "The bar keeps its branch.",
			wrong: "none",
			expectedHead: head,
			repo: checkout,
		});
		after();
		const ends = endsLandedBranch(stub.pi as never);
		for (const one of queuedHere()) await ends(one);
		return stub.sent
			.filter((message) => message.customType === LANDED_BRANCH)
			.map((message) => message.content);
	});
}

describe("a change a queue landed after its merge was asked through the tool", () => {
	it("loses its branch on origin and in the checkout its merge was asked from, and the session is told in one line", async () => {
		const queue = forge();

		const told = await queuedThen(queue.lands);

		expect(told).toEqual([
			`acme/tern#7 landed. Its branch ${BRANCH} (${head.slice(0, 12)}) went from origin and from this checkout.`,
		]);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(false);
		expect(stands(checkout, `refs/heads/${BRANCH}`), "local").toBe(false);
	});

	it("keeps a branch that moved on origin since it landed, and says so", async () => {
		const queue = forge();
		let moved = "";

		const told = await queuedThen(() => {
			queue.lands();
			moved = git("--git-dir", origin, "rev-parse", "refs/heads/main~1");
			git("--git-dir", origin, "update-ref", `refs/heads/${BRANCH}`, moved);
		});

		expect(told).toEqual([
			`acme/tern#7 landed. Its branch ${BRANCH} stays on origin, which has it at ${moved.slice(0, 12)} now and not the head that merged, and went from this checkout.`,
		]);
		expect(git("--git-dir", origin, "rev-parse", `refs/heads/${BRANCH}`)).toBe(
			moved,
		);
	});

	it("keeps its branch, and is told nothing, while it has not landed", async () => {
		forge();

		const told = await queuedThen(() => {});

		expect(told).toEqual([]);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
		expect(stands(checkout, `refs/heads/${BRANCH}`), "local").toBe(true);
	});

	it("keeps its branch, and is told nothing, where its forge says a branch is not a merge's to end", async () => {
		const queue = forge(false);

		const told = await queuedThen(queue.lands);

		expect(told).toEqual([]);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});
});

/**
 * A merge that fails in the tool opens the shell to that one merge,
 * and nothing else does.
 *
 * A merge typed in the shell is refused on github.com, so where
 * `review_offer merge` itself broke, a session's finished change
 * waited on the person typing a guard off (Joel, 10 December: "we
 * can't have things waiting on me that i can't interact with"). A
 * merge that failed as its host was asked, after everything the tool
 * holds a merge to had passed, is now said on the bus, and its answer
 * gives the one command the shell then lets through. A refusal opens
 * nothing, however it is worded: not the tool's, not the host's.
 */

import { rmSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import {
	type FaultedMerge,
	faultRoadCommand,
} from "../../../../lib/core/github-cli/index.ts";
import {
	type Change,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { onMergeFaulted } from "../../../../lib/internal/session/merge-faults.ts";
import {
	MERGES_ONLY,
	signedInAs,
	stubProvider,
	unused,
} from "../../../support/stub-provider.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const HEAD = "b8210c7420448a5390ca3b2d8bc65c5ceab2af0f";

/** A merge held to its head, with its line for the person. */
const MERGE = {
	action: "merge",
	change: "438",
	expectedHead: HEAD,
	person: "The bar keeps its branch.",
	wrong: "none",
} as const;

const FAULT: FaultedMerge = {
	owner: "acme",
	repo: "widgets",
	number: 438,
	head: HEAD,
};

/**
 * A backend for the repository `key` names whose merge throws `why`,
 * and whose read of the change throws where `unread` says so.
 */
function backend(why: string, key = "github:acme/widgets", unread = false) {
	const proposal: Change = {
		ref: {
			provider: "hub-stub",
			repo: { key },
			id: "438",
			label: "acme/widgets#438",
		},
		title: "Count the Widgets Twice",
		body: "",
		state: "open",
		draft: false,
		author: { id: "Jitsusama" },
		base: "main",
		head: "someone/a-change",
		headCommit: HEAD,
		url: "https://github.com/acme/widgets/pull/438",
	};
	return stubProvider({
		id: "hub-stub",
		priority: 50,
		claimRepo: () => ({ key }),
		claimReference: (input) => ({ ...proposal.ref, id: input }),
		capabilities: { authoring: MERGES_ONLY },
		facets: {
			conversation: signedInAs("Jitsusama"),
			changes: {
				fetch: async () => {
					if (unread) throw new Error("reading the change failed");
					return proposal;
				},
				diff: unused("diff a change"),
			},
			authoring: {
				propose: unused("propose a change"),
				edit: unused("edit a change"),
				close: unused("close a change"),
				merge: async () => {
					throw new Error(why);
				},
			},
		},
	});
}

/**
 * Ask the merge `params` say; answers what the tool said, which a
 * call it refuses throws, and the faults said on the bus.
 */
async function merging(
	params: Record<string, unknown> = MERGE,
): Promise<{ text: string; faults: FaultedMerge[] }> {
	const stub = activate();
	const faults: FaultedMerge[] = [];
	onMergeFaulted(stub.pi.events as never, (fault) => faults.push(fault));
	const text = await toolNamed(stub, "review_offer")
		.execute("1", params, undefined, undefined, HEADLESS)
		.then(
			(answer) =>
				(answer as { content: { text: string }[] }).content
					.map((part) => part.text)
					.join(""),
			(refused: unknown) => String(refused),
		);
	return { text, faults };
}

afterEach(() => {
	rmSync(stateDir("review"), { recursive: true, force: true });
	clearReviewProviders();
	clearTargetBindings();
});

/** What a merge says where the way to its host broke before any answer. */
const NO_ANSWER =
	"merging pull request 438 failed: error connecting to api.github.com";

describe("a merge that failed as its host was asked for it", () => {
	it("is said a fault, and its answer gives the shell's one command", async () => {
		registerReviewProvider(backend(NO_ANSWER));

		const { text, faults } = await merging();

		expect(faults).toEqual([FAULT]);
		expect(text).toContain(
			`${NO_ANSWER} Not merged: the merge failed in the tool, a fault and not a refusal, after its head, its line for the person and the repository's gate had passed. It goes through in the shell once, within 5 minutes, typed exactly so and alone: ${faultRoadCommand(FAULT)} The person is then told of it as a merge that told them nothing, so say in the reply that ends the run what it changes for them and that you revert it at their word.`,
		);
	});

	it("names the way of merging the tool was asked for", async () => {
		registerReviewProvider(backend(NO_ANSWER));

		const { text } = await merging({ ...MERGE, method: "squash" });

		expect(text).toContain(faultRoadCommand(FAULT, "squash"));
	});

	it.each([
		[
			"its host's answer was cut short",
			"merging pull request 438 failed: unexpected end of JSON input",
		],
		[
			"its host broke as it answered",
			"merging pull request 438 failed: gh: Server Error (HTTP 502)",
		],
		[
			"the merge queue's host broke, saying no more than that",
			"adding pull request 438 to the merge queue failed: gh: HTTP 503",
		],
		[
			"the tool itself threw",
			"pull request 438 must go through the merge queue, and GitHub did not say its id",
		],
	])("is said a fault where %s", async (_, why) => {
		registerReviewProvider(backend(why));

		const { text, faults } = await merging();

		expect(faults).toEqual([FAULT]);
		expect(text).toContain(faultRoadCommand(FAULT));
	});
});

// The road is the tool's own record of a failure, never a session's
// word for one, so nothing a session can bring about by how it asks
// opens it.
describe("a merge that was refused, however the refusal reads", () => {
	it.each([
		[
			"by its host, which a merge in the shell would be too",
			() => backend("gh: Pull Request is not mergeable (HTTP 405)"),
			MERGE,
		],
		[
			"by its host, for a head that moved",
			() => backend("gh: Head branch was modified (HTTP 409)"),
			MERGE,
		],
		[
			// A queue is asked by GraphQL, whose no comes with no status:
			// read as a fault, the road would open on most of a queue's
			// refusals and each be counted against the tool.
			"by its host's merge queue, whose no carries no status",
			() =>
				backend(
					'adding pull request 438 to the merge queue failed: gh: Pull request is not ready to be queued\n{"data":{"enqueuePullRequest":null},"errors":[{"type":"UNPROCESSABLE"}]}',
				),
			MERGE,
		],
		[
			"by its host, in an answer that held a status and no words",
			() => backend("merging pull request 438 failed: gh: HTTP 404"),
			MERGE,
		],
		[
			"for want of a line for the person",
			() => backend("the merge failed"),
			{ action: "merge", change: "438", expectedHead: HEAD },
		],
		[
			"for a head that isn't the one named",
			() => backend("the merge failed"),
			{ ...MERGE, expectedHead: "0".repeat(40) },
		],
		[
			"held to no head, so the shell's could be held to none",
			() => backend("the merge failed"),
			{
				action: "merge",
				change: "438",
				person: MERGE.person,
				wrong: MERGE.wrong,
			},
		],
		[
			"before its host was asked to merge, the change unread",
			() => backend("the merge failed", "github:acme/widgets", true),
			MERGE,
		],
		[
			"on a host the shell's rule doesn't hold",
			() => backend("the merge failed", "delta:acme/widgets"),
			MERGE,
		],
	] as const)("opens nothing: %s", async (_, provider, params) => {
		registerReviewProvider(provider());

		const { text, faults } = await merging(params);

		expect(faults).toEqual([]);
		expect(text).not.toContain("goes through in the shell");
	});
});

/**
 * Every door that puts a change in front of people waits for our own
 * council: a proposal for review, a draft proposed with reviewers, a
 * stack proposed for review, a move to ready and a request for
 * reviewers. Driven through the tool, with councils judged by a stand-in
 * that records what it was asked about.
 */

import { rmSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { runDir } from "../../../../extensions/review-integration/engine.ts";
import { witnessCouncilsWith } from "../../../../extensions/review-integration/reviewed-first.ts";
import {
	type CouncilRange,
	startCouncilsWith,
} from "../../../../extensions/review-integration/tools/offer-council.ts";
import {
	refuse,
	say,
} from "../../../../extensions/review-integration/tools/shared.ts";
import {
	type AuthoringCapabilities,
	type Change,
	type ChangeRef,
	clearReviewProviders,
	clearTargetBindings,
	createRunStore,
	type RepoLocator,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { composePrBody } from "../../../../lib/core/sections/index.ts";
import { signedInAs, stubProvider } from "../../../support/stub-provider.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const world: RepoLocator = { key: "elsewhere:quay/world" };

const BODY = composePrBody({
	tldr: "A change waits for our own council before anyone is asked.",
	problem: "People were asked first.",
	solution: "The tool asks the ledger first.",
	validation: "This test.",
});

const CAN_DO_IT_ALL: AuthoringCapabilities = {
	propose: true,
	proposeStack: true,
	reviewersAt: "any-time",
	retarget: "never",
	setDraft: true,
	close: false,
	reopen: false,
	merge: false,
	labels: false,
	assignees: false,
	identifies: "login",
	rerunChecks: false,
	refusesWhileEnqueued: false,
};

const unused = (method: string) => async (): Promise<never> => {
	throw new Error(`this test never asks a provider to ${method}`);
};

function changeAt(id: string, head: string, draft: boolean): Change {
	return {
		ref: { provider: "elsewhere", repo: world, id, label: `quay/world#${id}` },
		title: "Wait for Our Own Council",
		body: BODY,
		state: "open",
		draft,
		author: { id: "joel" },
		base: "main",
		head,
		headCommit: "c".repeat(40),
		url: `https://example.invalid/${id}`,
	};
}

/** A backend that can do every gated thing, and records each it did. */
function recordingProvider(
	options: { fetches?: boolean; commits?: readonly string[] } = {},
) {
	const did: string[] = [];
	/** The changes whose commits the host was asked for. */
	const listed: string[] = [];
	const provider = stubProvider({
		id: "elsewhere",
		priority: 50,
		claimRepo: () => world,
		claimReference: (input): ChangeRef => ({
			provider: "elsewhere",
			repo: world,
			id: input,
			label: `quay/world#${input}`,
		}),
		capabilities: { authoring: CAN_DO_IT_ALL },
		facets: {
			conversation: signedInAs("joel"),
			...(options.fetches === false
				? {}
				: {
						changes: {
							fetch: async (ref: ChangeRef) => changeAt(ref.id, "topic", true),
							diff: unused("diff a change"),
							...(options.commits
								? {
										commits: async (ref: ChangeRef) => {
											listed.push(ref.label);
											return [...(options.commits ?? [])];
										},
									}
								: {}),
						},
					}),
			authoring: {
				edit: unused("edit a change"),
				close: unused("close a change"),
				merge: unused("merge a change"),
				propose: async (request: { head: string; draft: boolean }) => {
					did.push(`propose ${request.head}${request.draft ? " draft" : ""}`);
					return changeAt("1", request.head, request.draft);
				},
				proposeStack: async (requests: { head: string }[]) => {
					did.push(`stack ${requests.map((one) => one.head).join(",")}`);
					return requests.map((one, at) =>
						changeAt(String(at + 1), one.head, true),
					);
				},
				setDraft: async (_change: ChangeRef, draft: boolean) => {
					did.push(draft ? "draft" : "ready");
				},
				requestReviewers: async (_change: ChangeRef, people: string[]) => {
					did.push(`ask ${people.join(",")}`);
				},
			},
		},
	});
	return { provider, did, listed };
}

/**
 * What the stand-in judge was asked. It answers `read` when that is a
 * yes or no, and otherwise whether a council read one of the commits.
 */
function judging(read: boolean | ReadonlySet<string>) {
	const asked: { repo: string; commits: string[] }[] = [];
	witnessCouncilsWith(async (repo, commits) => {
		asked.push({ repo, commits: [...commits] });
		return typeof read === "boolean"
			? read
			: [...commits].some((sha) => read.has(sha));
	});
	return asked;
}

/** Each of a two-change stack's own commits, as the checkout lists them. */
const ONE = "1".repeat(40);
const TWO = "2".repeat(40);
const STACK_COMMITS = {
	"origin/main..origin/one": { stdout: `${ONE}\n` },
	"origin/one..origin/two": { stdout: `${TWO}\n` },
};

async function offer(
	params: Record<string, unknown>,
	read: boolean | ReadonlySet<string>,
	starting?: () => void,
) {
	const stub = activate({
		"log -1 --format=%s": { stdout: "A Tip Subject" },
		...STACK_COMMITS,
	});
	starting?.();
	const asked = judging(read);
	const tool = toolNamed(stub, "review_offer");
	const answer = await tool.execute(
		"1",
		params,
		undefined,
		undefined,
		HEADLESS,
	);
	return { text: JSON.stringify(answer), asked };
}

const proposal = {
	action: "propose",
	base: "main",
	head: "topic",
	title: "Wait for Our Own Council",
	body: BODY,
};

afterEach(() => {
	clearReviewProviders();
	clearTargetBindings();
	// A case that read the real ledgers leaves the stand-in for the next.
	witnessCouncilsWith(async () => true);
});

describe("a proposal for review that no council of ours has read", () => {
	/** A start that records its range and, once begun, counts as a read. */
	function startingOne(counts: boolean) {
		const started: CouncilRange[] = [];
		const starting = () =>
			startCouncilsWith(async (range) => {
				started.push(range);
				if (counts) witnessCouncilsWith(async () => true);
				return say("Started council-1 in the background.");
			});
		return { started, starting };
	}

	it("starts one over the range as the checkout reads it, then proposes", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(true);

		const { text } = await offer(
			{ ...proposal, draft: false },
			false,
			starting,
		);

		expect(started).toEqual([
			{ checkout: process.cwd(), base: "origin/main", head: "origin/topic" },
		]);
		expect(did).toEqual(["propose topic"]);
		expect(text).toContain(
			"No council of ours had read origin/main..origin/topic, so one was started over it first: Started council-1 in the background.",
		);
	});

	it("starts none where a council has read it", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(true);

		const { text } = await offer({ ...proposal, draft: false }, true, starting);

		expect(started).toEqual([]);
		expect(did).toEqual(["propose topic"]);
		expect(text).not.toContain("was started over it");
	});

	it("starts none for a draft that asks nobody", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(true);

		await offer({ ...proposal, draft: true }, false, starting);

		expect(started).toEqual([]);
		expect(did).toEqual(["propose topic draft"]);
	});

	it("proposes nothing where the start is refused, and says why", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text } = await offer({ ...proposal, draft: false }, false, () =>
			startCouncilsWith(async () => refuse("The roster names nobody.")),
		);

		expect(did).toEqual([]);
		expect(text).toContain("No council of ours has read main..topic");
		expect(text).toContain(
			"This proposal started that council itself, over origin/main..origin/topic, and the start was refused, so nothing was proposed: The roster names nobody.",
		);
	});

	it("says the round it started where the backend then refuses the proposal", async () => {
		const { provider } = recordingProvider();
		provider.authoring = {
			...provider.authoring,
			propose: async () => {
				throw new Error("the host is down");
			},
		} as typeof provider.authoring;
		registerReviewProvider(provider);
		const { starting } = startingOne(true);

		const failing = offer({ ...proposal, draft: false }, false, starting);

		await expect(failing).rejects.toThrow(
			"the host is down\n   No council of ours had read origin/main..origin/topic, so one was started over it first: Started council-1 in the background.",
		);
	});

	it("proposes nothing where the council it started doesn't count", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(false);

		const { text } = await offer(
			{ ...proposal, draft: false },
			false,
			starting,
		);

		expect(started).toHaveLength(1);
		expect(did).toEqual([]);
		expect(text).toContain("it still doesn't count for this change");
		expect(text).toContain("No council of ours has read main..topic");
	});
});

describe("waiting for our own council", () => {
	it("asks about the change's own repo", async () => {
		const { provider } = recordingProvider();
		registerReviewProvider(provider);

		const { asked } = await offer({ ...proposal, draft: false }, true);

		expect(asked.map((one) => one.repo)).toEqual([world.key]);
	});

	it("holds a draft proposed with reviewers, who would be asked to look", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text } = await offer(
			{ ...proposal, draft: true, reviewers: ["someone"] },
			false,
		);

		expect(did).toEqual([]);
		expect(text).toContain("No council of ours has read main..topic");
		// Quoted on, the rule carries its words and when he said them
		// (5HJZ8Z's finding, 3 December).
		expect(text).toContain(
			'Joel, 17 November: \\"we must run our own reviews on everything before asking for reviews from others\\"',
		);
	});

	it("holds a stack proposed for review", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text } = await offer(
			{
				action: "propose-stack",
				draft: false,
				base: "main",
				heads: ["one", "two"],
			},
			false,
		);

		expect(did).toEqual([]);
		expect(text).toContain("No council of ours has read main..one");
	});

	it("holds a stack whose council read only its top change", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text, asked } = await offer(
			{
				action: "propose-stack",
				draft: false,
				base: "main",
				heads: ["one", "two"],
			},
			new Set([TWO]),
		);

		expect(did).toEqual([]);
		expect(asked.map((one) => one.commits)).toEqual([[ONE]]);
		expect(text).toContain("No council of ours has read main..one");
	});

	it("puts a stack up once each change's own commits were read", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { asked } = await offer(
			{
				action: "propose-stack",
				draft: false,
				base: "main",
				heads: ["one", "two"],
			},
			new Set([ONE, TWO]),
		);

		expect(asked.map((one) => one.commits)).toEqual([[ONE], [TWO]]);
		expect(did).toEqual(["stack one,two"]);
	});

	it("lets a stack up as drafts", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		await offer(
			{
				action: "propose-stack",
				draft: true,
				base: "main",
				heads: ["one", "two"],
			},
			false,
		);

		expect(did).toEqual(["stack one,two"]);
	});

	it("holds a move to ready, and asks about the head its backend names", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text, asked } = await offer(
			{ action: "ready", change: "7" },
			false,
		);

		expect(did).toEqual([]);
		expect(text).toContain("isn't marked ready");
		expect(asked[0]?.commits).toContain("c".repeat(40));
	});

	it("lets a move back to draft through, which asks nobody", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		await offer({ action: "unready", change: "7" }, false);

		expect(did).toEqual(["draft"]);
	});

	it("holds a request for reviewers", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text } = await offer(
			{ action: "reviewers", change: "7", reviewers: ["someone"] },
			false,
		);

		expect(did).toEqual([]);
		expect(text).toContain("isn't put to reviewers");
	});

	it("asks them once a council has read it", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		await offer(
			{ action: "reviewers", change: "7", reviewers: ["someone"] },
			true,
		);

		expect(did).toEqual(["ask someone"]);
	});

	// 8 December: a move to ready he had asked for was refused because the
	// folder the session stood in held none of the change's commits.
	it.each([
		["marks ready", { action: "ready" }, ["ready"]],
		[
			"asks reviewers of",
			{ action: "reviewers", reviewers: ["someone"] },
			["ask someone"],
		],
	])(
		"%s a change whose commits only its host holds, once a council held on it read one",
		async (_, asking, done) => {
			const { provider, did, listed } = recordingProvider({
				commits: ["c".repeat(40), ONE],
			});
			registerReviewProvider(provider);
			const stub = activate({ "rev-list": { code: 128 } });
			rmSync(runDir(), { recursive: true, force: true });
			witnessCouncilsWith(undefined);
			await createRunStore(runDir()).record(
				{ provider: "elsewhere", repo: world, id: "7", label: "quay/world#7" },
				{
					id: "council-on-seven",
					round: "council",
					startedAt: new Date().toISOString(),
					participants: [{ id: "hawk", role: "reviewer" }],
					outcomes: [{ participantId: "hawk", findingIds: [] }],
					witness: ONE,
				},
			);

			await toolNamed(stub, "review_offer").execute(
				"1",
				{ ...asking, change: "7" },
				undefined,
				undefined,
				HEADLESS,
			);

			expect(did).toEqual(done);
			expect(listed, "the change its host was asked about").toEqual([
				"quay/world#7",
			]);
		},
	);

	// Refused a step sooner than the council's hold since whose change
	// it is can't be read either: nothing is done to it in his name.
	it("holds it when the backend can't read the change at all", async () => {
		const { provider, did } = recordingProvider({ fetches: false });
		registerReviewProvider(provider);

		const { text, asked } = await offer({ action: "ready", change: "7" }, true);

		expect(did).toEqual([]);
		expect(asked).toEqual([]);
		expect(text).toContain("This change couldn't be read");
	});
});

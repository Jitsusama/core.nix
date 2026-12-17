/**
 * Every door that puts a change in front of people waits for our own
 * council: a proposal for review, a draft proposed with reviewers, a
 * stack proposed for review, a move to ready and a request for
 * reviewers. Driven through the tool, with councils judged by a stand-in
 * that records what it was asked about.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runDir } from "../../../../extensions/review-integration/engine.ts";
import {
	type CouncilRange,
	startCouncilsWith,
	witnessCouncilsWith,
} from "../../../../extensions/review-integration/reviewed-first.ts";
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
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../../lib/guardian/policy.ts";
import { GUARDS } from "../../../../lib/internal/guardian/guards.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { signedInAs, stubProvider } from "../../../support/stub-provider.ts";
import {
	activate,
	type ExecAnswers,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

// review_ask's own work, so the one case that lets a proposal reach it
// starts no reviewer; every other case here starts councils by a stand-in.
const runAsk = vi.hoisted(() => vi.fn());
vi.mock("../../../../extensions/review-integration/tools/ask.ts", () => ({
	runAsk,
}));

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
	call: {
		more?: ExecAnswers;
		ctx?: typeof HEADLESS;
		signal?: AbortSignal;
	} = {},
) {
	const stub = activate({
		"log -1 --format=%s": { stdout: "A Tip Subject" },
		...STACK_COMMITS,
		...call.more,
	});
	starting?.();
	const asked = judging(read);
	const tool = toolNamed(stub, "review_offer");
	const answer = await tool.execute(
		"1",
		params,
		call.signal,
		undefined,
		call.ctx ?? HEADLESS,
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
	runAsk.mockReset();
	restoreSessionModes({});
});

describe("a proposal for review that no council of ours has read", () => {
	/** A start that records its range and, once begun, counts as a read. */
	function startingOne(counts: boolean) {
		const started: CouncilRange[] = [];
		const starting = () =>
			startCouncilsWith(async (range) => {
				started.push(range);
				if (counts) witnessCouncilsWith(async () => true);
				return { said: "Started council-1 in the background." };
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
			"No council of ours had read origin/main..origin/topic, so one was started over it first",
		);
		expect(text).toContain("Started council-1 in the background.");
	});

	it("starts one for a draft that names reviewers, who would be asked to look", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(true);

		await offer(
			{ ...proposal, draft: true, reviewers: ["someone"] },
			false,
			starting,
		);

		expect(started).toHaveLength(1);
		expect(did).toEqual(["propose topic draft", "ask someone"]);
	});

	it("starts it by review_ask's own start, in place and under the call's signal", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		runAsk.mockImplementation(async () => {
			witnessCouncilsWith(async () => true);
			return { content: [{ type: "text", text: "Started council-9." }] };
		});

		const { signal } = new AbortController();

		const { text } = await offer(
			{ ...proposal, draft: false },
			false,
			() => startCouncilsWith(undefined),
			{ signal },
		);

		expect(runAsk.mock.calls.map((call) => call.slice(1))).toEqual([
			[
				"review_offer-council",
				{
					action: "start",
					repo: process.cwd(),
					base: "origin/main",
					head: "origin/topic",
				},
				signal,
				HEADLESS,
				true,
			],
		]);
		expect(did).toEqual(["propose topic"]);
		expect(text).toContain("Started council-9.");
	});

	it("starts none where the gate that shows it is turned down", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(true);
		setSessionMode(GUARDS.reviewOffer.name, "block");
		const shown: string[] = [];
		const turningDown = {
			...HEADLESS,
			hasUI: true,
			ui: {
				setStatus: () => {},
				notify: () => {},
				custom: async () => {
					shown.push("gate");
					return { type: "action", key: "r" };
				},
			},
		} as unknown as typeof HEADLESS;

		const { text } = await offer(
			{ ...proposal, draft: false },
			false,
			starting,
			{ ctx: turningDown },
		);

		expect(shown).toEqual(["gate"]);
		expect(started).toEqual([]);
		expect(did).toEqual([]);
		expect(text).toContain("Not proposed.");
	});

	it("starts none where the wait is for what no round mends", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const { started, starting } = startingOne(true);

		const { text } = await offer(
			{ ...proposal, draft: false },
			false,
			starting,
			{ more: { "rev-list": { code: 128 } } },
		);

		expect(started).toEqual([]);
		expect(did).toEqual([]);
		expect(text).toContain("can't be read in");
	});

	it("proposes nothing where the call is stopped while its council starts, and says the round", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);
		const stopping = new AbortController();
		const handed: (AbortSignal | undefined)[] = [];

		const { text } = await offer(
			{ ...proposal, draft: false },
			false,
			() =>
				startCouncilsWith(async (_range, signal) => {
					handed.push(signal);
					witnessCouncilsWith(async () => true);
					stopping.abort();
					return { said: "Started council-1 in the background." };
				}),
			{ signal: stopping.signal },
		);

		expect(handed).toEqual([stopping.signal]);
		expect(did).toEqual([]);
		expect(text).toContain("Stopped, so nothing was proposed.");
		expect(text).toContain("Started council-1 in the background.");
	});

	describe("where the person lists repositories as their own", () => {
		const listing = (own: unknown) => {
			mkdirSync(dirname(packageConfigPath()), { recursive: true });
			writeFileSync(
				packageConfigPath(),
				JSON.stringify({ sections: { review: { own } } }),
			);
		};

		afterEach(() => rmSync(packageConfigPath(), { force: true }));

		it("starts none where that list didn't read, and says so", async () => {
			const { provider, did } = recordingProvider();
			registerReviewProvider(provider);
			const { started, starting } = startingOne(true);
			listing("quay/world");

			const { text } = await offer(
				{ ...proposal, draft: false },
				false,
				starting,
			);

			expect(started).toEqual([]);
			expect(did).toEqual([]);
			expect(text).toContain("No council of ours has read main..topic");
			expect(text).toContain(
				"so nothing it lists is read as the person's own.",
			);
		});

		it("starts none where the whole section didn't read, which took that list with it", async () => {
			const { provider, did } = recordingProvider();
			registerReviewProvider(provider);
			const { started, starting } = startingOne(true);
			mkdirSync(dirname(packageConfigPath()), { recursive: true });
			writeFileSync(
				packageConfigPath(),
				JSON.stringify({ sections: { review: "quay/world" } }),
			);

			const { text } = await offer(
				{ ...proposal, draft: false },
				false,
				starting,
			);

			expect(started).toEqual([]);
			expect(did).toEqual([]);
			expect(text).toContain(
				"so nothing it lists is read as the person's own.",
			);
		});

		it("starts none where it keeps this repository to folders, and says the way that needs none", async () => {
			const { provider, did } = recordingProvider();
			registerReviewProvider(provider);
			const { started, starting } = startingOne(true);
			listing([{ repo: "quay/world", paths: ["home/their-corner/"] }]);

			const { text } = await offer(
				{ ...proposal, draft: false },
				false,
				starting,
			);

			expect(started).toEqual([]);
			expect(did).toEqual([]);
			expect(text).toContain(
				"No council was started for it: home/their-corner/ of this repository is listed as the person's own, and a change wholly under that goes up with draft true and is marked ready with no council.",
			);
		});

		it("starts one there all the same for a proposal that names reviewers", async () => {
			const { provider } = recordingProvider();
			registerReviewProvider(provider);
			const { started, starting } = startingOne(true);
			listing([{ repo: "quay/world", paths: ["home/their-corner/"] }]);

			await offer(
				{ ...proposal, draft: true, reviewers: ["someone"] },
				false,
				starting,
			);

			expect(started).toHaveLength(1);
		});
	});

	it("proposes where the start is refused and a council has read it meanwhile", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text } = await offer({ ...proposal, draft: false }, false, () =>
			startCouncilsWith(async () => {
				witnessCouncilsWith(async () => true);
				return { refused: "A council already reads this commit." };
			}),
		);

		expect(did).toEqual(["propose topic"]);
		expect(text).not.toContain("was started over it");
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
			startCouncilsWith(async () => ({ refused: "The roster names nobody." })),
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
			"the host is down\n   No council of ours had read origin/main..origin/topic, so one was started over it first",
		);
		await expect(failing).rejects.toThrow(
			"Started council-1 in the background.",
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
		expect(text).toContain("It still doesn't count for this change");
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

	it("holds a draft proposed with reviewers where its council can't be started", async () => {
		const { provider, did } = recordingProvider();
		registerReviewProvider(provider);

		const { text } = await offer(
			{ ...proposal, draft: true, reviewers: ["someone"] },
			false,
		);

		expect(did).toEqual([]);
		expect(text).toContain("No council of ours has read main..topic");
		expect(text).toContain("the start was refused, so nothing was proposed");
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

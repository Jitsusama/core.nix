/**
 * What the propose path actually hands the provider.
 *
 * A unit test over the binding proves a resolution reports the right
 * repo. It cannot prove the tool passes that repo to the backend, and
 * the session this came from failed in the gap between the two: the
 * first propose worked, a convention gate refused the second for its
 * title, and every attempt after that was refused by the provider
 * instead, because it was being handed a `local:` key it does not serve.
 * Four refusals in, the changes were cut by hand.
 *
 * So the assertion here is the one that matters: the repo the provider
 * receives, on the first call and on the retry. No backend is involved.
 * The stub provider records what it was asked for, and the gate approves
 * itself because a headless context has nothing to draw on.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { witnessCouncilsWith } from "../../../../extensions/review-integration/reviewed-first.ts";
import {
	type AuthoringCapabilities,
	type Change,
	clearReviewProviders,
	clearTargetBindings,
	type RepoLocator,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { composePrBody } from "../../../../lib/core/sections/index.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { SESSION_PROPOSED_CHANGES } from "../../../../lib/internal/session/landings.ts";
import { signedInAs, stubProvider } from "../../../support/stub-provider.ts";
import {
	activate,
	type ExecAnswers,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

/** The hosted repo the checkout maps onto, as a provider would claim it. */
const world: RepoLocator = { key: "elsewhere:quay/wharf" };

/** A body that satisfies the PR section conventions. */
const BODY = composePrBody({
	tldr: "A bound target now keeps everything it was bound to.",
	problem: "The binding remembered too little.",
	solution: "It remembers the whole resolution now, so a retry finds it.",
	validation: "This test.",
});

/**
 * A backend that can only open a change. Declared in full rather than
 * cast, because the tool asks these before it asks anything of the
 * facet, and a stub that overstates them would be answering a question
 * a real provider answers differently.
 */
const CAN_ONLY_PROPOSE: AuthoringCapabilities = {
	propose: true,
	proposeStack: false,
	reviewersAt: "never",
	retarget: "never",
	setDraft: false,
	close: false,
	reopen: false,
	merge: false,
	labels: false,
	assignees: false,
	identifies: "email",
	rerunChecks: false,
	refusesWhileEnqueued: false,
};

/**
 * The facet's other required members. They throw rather than no-op: if
 * the propose path ever reaches one of these, that is a finding, and a
 * silent no-op would hide it.
 */
const unused = (method: string) => async (): Promise<never> => {
	throw new Error(`this test never asks a provider to ${method}`);
};

/** What the tool asks a provider to open. */
type ProposeRequest = {
	repo: RepoLocator;
	base: string;
	head: string;
	title: string;
	body: string;
	draft: boolean;
};

/**
 * A provider that maps any checkout onto one hosted repo and records
 * every propose it is asked for.
 */
function recordingProvider(
	can: Partial<AuthoringCapabilities> = {},
	diff?: string,
	headCommit?: string,
) {
	const asked: ProposeRequest[] = [];
	const provider = stubProvider({
		id: "elsewhere",
		priority: 50,
		claimRepo: () => world,
		capabilities: { authoring: { ...CAN_ONLY_PROPOSE, ...can } },
		facets: {
			...(diff === undefined
				? {}
				: {
						changes: {
							fetch: unused("fetch a change"),
							diff: async () => diff,
						},
					}),
			authoring: {
				edit: unused("edit a change"),
				close: unused("close a change"),
				merge: unused("merge a change"),
				propose: async (request: ProposeRequest): Promise<Change> => {
					asked.push(request);
					return {
						ref: {
							provider: "elsewhere",
							repo: request.repo,
							id: "1",
							label: "quay/wharf#1",
						},
						title: request.title,
						body: request.body,
						state: "open",
						draft: request.draft,
						author: { id: "dana.okafor" },
						base: request.base,
						head: request.head,
						...(headCommit === undefined ? {} : { headCommit }),
						url: "https://example.invalid/1",
					};
				},
			},
		},
	});
	return { provider, asked };
}

/** Drive the registered tool the way pi would, with no UI to draw on. */
async function offer(params: Record<string, unknown>) {
	const stub = activate();
	const tool = toolNamed(stub, "review_offer");
	const answer = await tool.execute(
		"1",
		params,
		undefined,
		undefined,
		HEADLESS,
	);
	return answer;
}

/** The same, for the reading tool. */
async function review(params: Record<string, unknown>) {
	const stub = activate();
	const tool = toolNamed(stub, "review");
	return await tool.execute("1", params, undefined, undefined, HEADLESS);
}

const proposal = {
	action: "propose",
	draft: true,
	base: "main",
	head: "topic",
	// Title Case, because a PR title here is not a commit subject: the
	// gate refuses a conventional-commit prefix on one.
	title: "Remember the Whole Resolution a Target Was Bound To",
	body: BODY,
};

afterEach(() => {
	clearReviewProviders();
	clearTargetBindings();
});

describe("asking what can be done here", () => {
	it("answers for a checkout with no change, base or head named", async () => {
		// This used to be refused with "Name a change, or a base and head, or
		// a list of refs", which answers a question nobody asked: what can be
		// done here is about the repo, and it is asked before there is a
		// change to ask it about.
		const { provider } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await review({ action: "capabilities" });
		const text = JSON.stringify(answer);

		expect(text).toContain("elsewhere");
		expect(text).toContain("serves");
		expect(text).not.toContain("Name a change");
	});
});

describe("proposing through the tool", () => {
	it("hands the provider the repo it claimed, not the local checkout", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		await offer(proposal);

		expect(asked).toHaveLength(1);
		expect(asked[0]?.repo.key).toBe(world.key);
	});

	it("still hands over the hosted repo on a call after the first", async () => {
		// The exact sequence from the session. The target resolves once and
		// is remembered; every later call replays what was remembered, and
		// what was remembered used to be rebuilt from the target, so it
		// arrived as `local:` and the provider refused it.
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		await offer(proposal);
		await offer(proposal);

		expect(asked).toHaveLength(2);
		expect(asked[1]?.repo.key).toBe(world.key);
	});

	// show_person keeps a session's own changes off the person's look list
	// by these (lib/mesh/looks/own-changes.ts): the answer's url for this
	// session's log, and the bus for its quest's record.
	it("answers with the change's URL and says it on the bus", async () => {
		const { provider } = recordingProvider();
		registerReviewProvider(provider);
		const stub = activate();

		const answer = await toolNamed(stub, "review_offer").execute(
			"1",
			proposal,
			undefined,
			undefined,
			HEADLESS,
		);

		expect(answer).toMatchObject({
			details: { url: "https://example.invalid/1" },
		});
		expect(
			stub.emitted.filter((one) => one.event === SESSION_PROPOSED_CHANGES),
		).toEqual([
			{
				event: SESSION_PROPOSED_CHANGES,
				data: { urls: ["https://example.invalid/1"] },
			},
		]);
	});

	it("says how big what it put up is, by what its lines are", async () => {
		const { provider } = recordingProvider(
			{},
			[
				"diff --git a/lib/a.ts b/lib/a.ts",
				"--- a/lib/a.ts",
				"+++ b/lib/a.ts",
				"@@ -1 +1,2 @@",
				"-const a = 0;",
				"+// why",
				"+const a = 1;",
			].join("\n"),
		);
		registerReviewProvider(provider);

		expect(JSON.stringify(await offer(proposal))).toContain(
			"\\n   size: 1 program, 0 test, 1 comment and 0 document lines added, 1 removed, in 1 file of 1 zone (lib); 1.0 lines of test, comment and document to each of program",
		);
	});

	describe("a draft whose other lines outweigh its program", () => {
		/** A diff of 20 lines of program and 100 of test. */
		const HEAVY = [
			"diff --git a/lib/a.ts b/lib/a.ts",
			"--- a/lib/a.ts",
			"+++ b/lib/a.ts",
			"@@ -0,0 +1,20 @@",
			...Array.from({ length: 20 }, (_, at) => `+const a${at} = ${at};`),
			"diff --git a/tests/a.test.ts b/tests/a.test.ts",
			"--- a/tests/a.test.ts",
			"+++ b/tests/a.test.ts",
			"@@ -0,0 +1,100 @@",
			...Array.from({ length: 100 }, (_, at) => `+it(${at});`),
			"",
		].join("\n");
		const ASKED = "Marking it ready is refused at this size";

		/**
		 * A host that keeps remarks, none said yet, whose change says its
		 * head when `head` names one.
		 */
		function keepingRemarks(diff: string, head?: string) {
			const { provider } = recordingProvider({}, diff, head);
			return {
				...provider,
				conversation: { ...signedInAs("robin"), messages: async () => [] },
			};
		}

		// Five refusals in three sessions in a day on one machine: ready
		// asked for the remark, which nothing had said was wanted.
		it("is told the remark ready will ask for, by its head", async () => {
			registerReviewProvider(keepingRemarks(HEAVY, `abc1234${"0".repeat(33)}`));

			expect(JSON.stringify(await offer(proposal))).toContain(
				'\\n   Marking it ready is refused at this size until a remark on the change (review_say comment) opens \\"Size at abc1234: \\" and says in one line why its tests, comments and documents need to outweigh its program; or cut them down first. The commit named is its head now, and a later head wants the remark at its own.',
			);
		});

		it("is told nothing of it where its lines don't outweigh its program", async () => {
			const light = [
				"diff --git a/lib/a.ts b/lib/a.ts",
				"--- a/lib/a.ts",
				"+++ b/lib/a.ts",
				"@@ -1 +1 @@",
				"-const a = 0;",
				"+const a = 1;",
			].join("\n");
			registerReviewProvider(keepingRemarks(light, `abc1234${"0".repeat(33)}`));

			expect(JSON.stringify(await offer(proposal))).not.toContain(ASKED);
		});

		it("is told nothing of it where it goes up for review, which marks nothing ready after", async () => {
			registerReviewProvider(keepingRemarks(HEAVY, `abc1234${"0".repeat(33)}`));
			const stub = activate();
			witnessCouncilsWith(async () => true);

			const answer = await toolNamed(stub, "review_offer").execute(
				"1",
				{ ...proposal, draft: false },
				undefined,
				undefined,
				HEADLESS,
			);

			expect(JSON.stringify(answer)).toContain("size: 20 program, 100 test");
			expect(JSON.stringify(answer)).not.toContain(ASKED);
		});

		// The change is up by then, so a head its host can't say must not
		// read as the proposal failing.
		it("still says the change went up, with its size, where its host can't say its head", async () => {
			registerReviewProvider(keepingRemarks(HEAVY));

			const answer = JSON.stringify(await offer(proposal));

			expect(answer).toContain("quay/wharf#1");
			expect(answer).toContain("size: 20 program, 100 test");
			expect(answer).not.toContain(ASKED);
		});
	});

	it("says its size went unread where the backend gives no diff", async () => {
		const { provider } = recordingProvider();
		registerReviewProvider(provider);

		expect(JSON.stringify(await offer(proposal))).toContain(
			"\\n   size not read: the elsewhere provider gives no diff of a change",
		);
	});

	it("refuses a login where the backend names people by email", async () => {
		// Before anything is sent, because this backend refuses an assignee on
		// the request that creates the change: finding out afterwards means
		// finding out with the change already up. Nothing is translated, since
		// a login cannot become an email without asking somebody.
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await offer({ ...proposal, assignees: ["Jitsusama"] });

		expect(asked).toHaveLength(0);
		expect(JSON.stringify(answer)).toContain("Jitsusama");
		expect(JSON.stringify(answer)).toMatch(/email/i);
	});

	it("lets an email through to a backend that wants one", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		await offer({ ...proposal, assignees: ["dana.okafor@example.test"] });

		expect(asked).toHaveLength(1);
	});

	it("refuses on the provider's own terms when it cannot author", async () => {
		// Pins the decision not to compare the checkout against a `local:`
		// key. `repoElsewhere` stays silent on one, so this propose reaches
		// the capability check and is refused for the reason that is actually
		// true. A checkout-versus-repo complaint here would name one place
		// twice and say a branch cannot be proposed where it already is.
		registerReviewProvider(
			stubProvider({
				id: "plain-vcs",
				priority: 900,
				claimRepo: () => ({ key: "local:/src/app", localPath: "/src/app" }),
			}),
		);

		const answer = await offer(proposal);

		expect(JSON.stringify(answer)).toContain("does not author changes");
	});

	it("refuses on the words before it asks any provider anything", async () => {
		// A convention refusal should leave nothing behind. Binding remembers
		// what it resolved for the rest of the session, and a call that was
		// never going to be sent has no business recording a decision. It also
		// costs no backend round trip this way.
		let claims = 0;
		registerReviewProvider(
			stubProvider({
				id: "elsewhere",
				priority: 50,
				claimRepo: () => {
					claims += 1;
					return world;
				},
			}),
		);

		await offer({ ...proposal, title: "fix(review): a commit subject" });

		expect(claims).toBe(0);
	});

	it("takes the head and base from a named checkout when the call leaves them out", async () => {
		// The head and base are documented as defaulting to the branch checked
		// out and the trunk. A propose naming only its repo used to be refused
		// with "Name a change, or a base and head" before either default was
		// read, because binding wanted both ends or an attachment.
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);
		const stub = activate({
			"rev-parse --abbrev-ref HEAD": { stdout: "topic\n" },
			"symbolic-ref --short refs/remotes/origin/HEAD": {
				stdout: "origin/main\n",
			},
		});
		const { base: _base, head: _head, ...unnamed } = proposal;

		const answer = await toolNamed(stub, "review_offer").execute(
			"1",
			{ ...unnamed, repo: "/src/app" },
			undefined,
			undefined,
			HEADLESS,
		);

		expect(JSON.stringify(answer)).not.toContain("Name a change");
		expect(asked).toHaveLength(1);
		expect(asked[0]?.head).toBe("topic");
		expect(asked[0]?.base).toBe("main");
	});

	/** A propose naming its checkout and neither end, with git answering `answers`. */
	async function proposeFromCheckout(answers: ExecAnswers) {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);
		const { base: _base, head: _head, ...unnamed } = proposal;
		const answer = await toolNamed(activate(answers), "review_offer").execute(
			"1",
			{ ...unnamed, repo: "/src/app" },
			undefined,
			undefined,
			HEADLESS,
		);
		return { asked, said: JSON.stringify(answer) };
	}

	// A tree fetched by name and never cloned keeps no HEAD of origin's,
	// and its remote may not be named origin at all. Such a propose was
	// refused with a review's words five times in five sessions in a day.
	it("takes the base from a remote's main where no HEAD of origin's names a trunk", async () => {
		const { asked, said } = await proposeFromCheckout({
			"rev-parse --abbrev-ref HEAD": { stdout: "topic\n" },
			"refs/remotes/*/main": {
				stdout: "refs/remotes/upstream/main\nrefs/remotes/upstream/master\n",
			},
		});

		expect(said).not.toContain("Name a change");
		expect(asked.map(({ head, base }) => ({ head, base }))).toEqual([
			{ head: "topic", base: "main" },
		]);
	});

	it("takes master where no remote has a main, and no branch that only ends in one", async () => {
		const { asked } = await proposeFromCheckout({
			"rev-parse --abbrev-ref HEAD": { stdout: "topic\n" },
			"refs/remotes/*/main": {
				stdout: "refs/remotes/origin/theirs/main\nrefs/remotes/origin/master\n",
			},
		});

		expect(asked.map(({ base }) => base)).toEqual(["master"]);
	});

	it("is refused as a propose, naming head and base, where the checkout gives no base", async () => {
		const { asked, said } = await proposeFromCheckout({
			"rev-parse --abbrev-ref HEAD": { stdout: "topic\n" },
		});

		expect(asked).toHaveLength(0);
		expect(said).not.toContain("Name a change");
		expect(said).toContain(
			"Nothing was proposed: no remote of the checkout at /src/app names a trunk or has a main or master, so it gives no base. Name `head`, the branch holding the work, and `base`, the branch it merges into.",
		);
	});

	it("is refused as a propose where no branch is checked out", async () => {
		const { asked, said } = await proposeFromCheckout({
			"rev-parse --abbrev-ref HEAD": { stdout: "HEAD\n" },
			"symbolic-ref --short refs/remotes/origin/HEAD": {
				stdout: "origin/main\n",
			},
		});

		expect(asked).toHaveLength(0);
		expect(said).not.toContain("Name a change");
		expect(said).toContain(
			"Nothing was proposed: /src/app is no checkout with a branch checked out, so it gives no head. Name `head`, the branch holding the work, and `base`, the branch it merges into.",
		);
	});

	it("survives a refusal in between, which is when a retry happens", async () => {
		// Nobody proposes the same change twice for fun. The retry that
		// exposed this followed a convention gate refusing the title, so the
		// refusal has to leave the binding fit to use rather than poisoned.
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const refused = await offer({
			...proposal,
			title: "fix(review): remember the whole resolution",
		});
		expect(asked).toHaveLength(0);
		expect(JSON.stringify(refused)).toMatch(/title/i);

		await offer(proposal);

		expect(asked).toHaveLength(1);
		expect(asked[0]?.repo.key).toBe(world.key);
	});
});

describe("a description whose only fault is a character with one plain spelling", () => {
	/** The standing body with `problem` in place of its own. */
	const bodyWith = (problem: string) =>
		composePrBody({
			tldr: "A bound target now keeps everything it was bound to.",
			problem,
			solution: "It remembers the whole resolution now, so a retry finds it.",
			validation: "This test.",
		});

	// One Unicode ellipsis in a quoted line refused a whole description,
	// which passed once reworded, at the cost of a second call.
	it("goes up mended, and the answer says what was changed", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await offer({
			...proposal,
			body: bodyWith("The binding remembered too little\u2026"),
		});

		expect(asked.map((request) => request.body)).toEqual([
			bodyWith("The binding remembered too little..."),
		]);
		expect(JSON.stringify(answer)).toContain(
			"Mended in its description as sent: 1 Unicode ellipsis character to three periods.",
		);
	});

	it("is refused whole, and mended nowhere, beside a fault its writer must judge", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await offer({
			...proposal,
			body: bodyWith("The binding \u2014 remembered too little\u2026"),
		});

		expect(asked).toHaveLength(0);
		expect(JSON.stringify(answer)).toContain("1 Unicode ellipsis character");
		expect(JSON.stringify(answer)).not.toContain("Mended in its description");
	});
});

describe("proposing before our own council has read it", () => {
	/** Offer as `offer` does, with councils judged by `read` instead. */
	async function offerJudged(params: Record<string, unknown>, read: boolean) {
		const stub = activate();
		witnessCouncilsWith(async () => read);
		const tool = toolNamed(stub, "review_offer");
		return await tool.execute("1", params, undefined, undefined, HEADLESS);
	}

	it("holds a change for review until a council has read it", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const held = await offerJudged({ ...proposal, draft: false }, false);

		expect(asked).toHaveLength(0);
		expect(JSON.stringify(held)).toContain("No council of ours has read");
	});

	// Five sessions in a day on one machine put a draft up, which asks no
	// council, and first heard of the wait as a refusal at ready.
	it("tells a draft that marking it ready waits on a council, and how to start one", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await offerJudged(proposal, false);

		expect(asked.map((request) => request.draft)).toEqual([true]);
		expect(JSON.stringify(answer)).toContain(
			"Marking it ready waits on a council of ours over main..topic: run review_ask start on it at its head before you mark it ready.",
		);
	});

	// Five more put a draft up, ran its checks, and only then asked ready:
	// the council could have run while the checks did.
	it("tells a draft to start the council beside its checks, not after them", async () => {
		const { provider } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await offerJudged(proposal, false);

		expect(JSON.stringify(answer)).toContain(
			"It counts once started, so start it beside the head's checks rather than after them.",
		);
	});

	it("says nothing of a council to a draft in a repository the person lists as their own", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({ sections: { review: { own: ["quay/wharf"] } } }),
		);
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		let answer: unknown;
		try {
			answer = await offerJudged(proposal, false);
		} finally {
			rmSync(packageConfigPath(), { force: true });
		}

		expect(asked.map((request) => request.draft)).toEqual([true]);
		expect(JSON.stringify(answer)).not.toContain("council");
	});

	it("says nothing of a council to a change that went up for review, a council having read it", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		const answer = await offerJudged({ ...proposal, draft: false }, true);

		expect(asked.map((request) => request.draft)).toEqual([false]);
		expect(JSON.stringify(answer)).not.toContain("council");
	});

	it("opens it unread in a repository the person lists as their own", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({ sections: { review: { own: ["quay/wharf"] } } }),
		);
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		try {
			await offerJudged({ ...proposal, draft: false }, false);
		} finally {
			rmSync(packageConfigPath(), { force: true });
		}

		expect(asked.map((request) => request.draft)).toEqual([false]);
	});

	// A session of ours, 8 December: its proposal with no reviewers, in a
	// repository whose owner was the account signed in, waited for a
	// council. Who is signed in was asked of the change's conversation,
	// and a proposal has no change yet, so the host was never asked.
	it("opens it unread in a repository whose owner the host says is signed in", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider({ ...provider, conversation: signedInAs("Quay") });

		await offerJudged({ ...proposal, draft: false }, false);

		expect(asked.map((request) => request.draft)).toEqual([false]);
	});

	it("holds it where the host says another account is signed in", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider({ ...provider, conversation: signedInAs("robin") });

		const held = await offerJudged({ ...proposal, draft: false }, false);

		expect(asked).toHaveLength(0);
		expect(JSON.stringify(held)).toContain("No council of ours has read");
	});

	it("holds it where the list keeps the repository to some paths, which only a change put up can be read against", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				sections: {
					review: { own: [{ repo: "quay/wharf", paths: ["home/corner"] }] },
				},
			}),
		);
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		let held: unknown;
		try {
			held = await offerJudged({ ...proposal, draft: false }, false);
		} finally {
			rmSync(packageConfigPath(), { force: true });
		}

		expect(asked).toHaveLength(0);
		expect(JSON.stringify(held)).toContain("No council of ours has read");
	});

	it("holds it there too where it names reviewers, which asks other people", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({ sections: { review: { own: ["quay/wharf"] } } }),
		);
		const { provider, asked } = recordingProvider({
			reviewersAt: "creation",
		});
		registerReviewProvider(provider);

		let held: unknown;
		try {
			held = await offerJudged(
				{ ...proposal, draft: false, reviewers: ["robin@example.com"] },
				false,
			);
		} finally {
			rmSync(packageConfigPath(), { force: true });
		}

		expect(asked).toHaveLength(0);
		expect(JSON.stringify(held)).toContain("No council of ours has read");
	});

	it("opens it once one has", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		await offerJudged({ ...proposal, draft: false }, true);

		expect(asked.map((request) => request.draft)).toEqual([false]);
	});

	it("lets a draft up first, which nobody is asked to look at", async () => {
		const { provider, asked } = recordingProvider();
		registerReviewProvider(provider);

		await offerJudged(proposal, false);

		expect(asked.map((request) => request.draft)).toEqual([true]);
	});
});

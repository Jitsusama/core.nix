/**
 * Merging is the moment a change stops being in play.
 *
 * Nothing said so, so an attachment outlived the change it named and
 * every later call still preferred it. A session that had shipped
 * eight changes was carrying eight of them, and each one hijacked the
 * calls whose subject is a repo: naming a checkout was answered with
 * "the change in play is on ..." eight times over, once per pop.
 *
 * Enqueuing is deliberately not the same event. A queued change has
 * been accepted for a batch that may still fail, which is precisely
 * the state in which it is still yours to watch.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CHANGED_PATHS_MS } from "../../../../extensions/review-integration/changed-paths.ts";
import { queuedHere } from "../../../../extensions/review-integration/queued.ts";
import {
	LINE_THAT_PASSES,
	lineOpensOnStatus,
	MERGE_NEEDS_PERSON,
} from "../../../../extensions/review-integration/tools/offer-merge.ts";
import {
	type AuthoringCapabilities,
	type Change,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { SESSION_LANDED } from "../../../../lib/internal/session/landings.ts";
import { signedInAs, stubProvider } from "../../../support/stub-provider.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const AT = "b8210c7420448a5390ca3b2d8bc65c5ceab2af0f";

const CAN_MERGE: AuthoringCapabilities = {
	propose: false,
	proposeStack: false,
	reviewersAt: "never",
	retarget: "never",
	setDraft: false,
	close: false,
	reopen: false,
	merge: true,
	labels: false,
	assignees: false,
	identifies: "login",
	rerunChecks: false,
	refusesWhileEnqueued: false,
};

const unused = (method: string) => async (): Promise<never> => {
	throw new Error(`this test never asks a provider to ${method}`);
};

const proposal: Change = {
	ref: {
		provider: "elsewhere",
		repo: { key: "elsewhere:quay/wharf" },
		id: "438",
		label: "quay/wharf#438",
	},
	title: "Make a Panel Cover What It Is Drawn Over",
	body: "### 🌐 Situation\n\nIt did not.\n",
	state: "open",
	draft: false,
	author: { id: "Jitsusama" },
	base: "main",
	head: "jitsusama/validate-pr-arc",
	headCommit: AT,
	url: "https://example.invalid/438",
};

/** The changes a backend was asked to fetch into a checkout, to diff them there. */
const fetchedAsRef: string[] = [];

/** Whether a backend's diff that never answers has been asked. */
let diffHangs = false;

/** The descriptions a backend was asked to give the change, in order. */
const describedAs: (string | undefined)[] = [];

/**
 * A backend whose merge lands, or is taken into a queue. Its merge
 * names the commit it landed as unless `commit` says otherwise, and
 * `readBack` is the change it reads back afterwards. Its diff is
 * `diff` when given, one that never answers when that is "hangs",
 * else one it can't read. Its changes are checked out at `checkout`
 * when given, so a diff it refuses could be read there instead.
 */
function backend(outcome: {
	kind: "merged" | "enqueued";
	commit?: string | null;
	how?: "merge" | "squash" | "rebase";
	readBack?: Partial<Change>;
	diff?: string;
	checkout?: string;
}) {
	return stubProvider({
		id: "elsewhere",
		priority: 50,
		claimRepo: () => ({ key: "elsewhere:quay/wharf" }),
		claimReference: (input) => ({
			provider: "elsewhere",
			repo: {
				key: "elsewhere:quay/wharf",
				...(outcome.checkout ? { localPath: outcome.checkout } : {}),
			},
			id: input,
			label: `quay/wharf#${input}`,
		}),
		capabilities: { authoring: CAN_MERGE },
		facets: {
			conversation: signedInAs("Jitsusama"),
			changes: {
				fetch: async () => ({ ...proposal, ...outcome.readBack }),
				diff:
					outcome.diff === undefined
						? async () => {
								throw new Error("this backend can't read a diff");
							}
						: outcome.diff === "hangs"
							? () => {
									diffHangs = true;
									return new Promise<string>(() => {});
								}
							: async () => outcome.diff ?? "",
				fetchAsRef: async (ref) => {
					fetchedAsRef.push(ref.id);
					return "refs/fetched";
				},
			},
			authoring: {
				propose: unused("propose a change"),
				edit: async (_ref, { body }) => {
					describedAs.push(body?.action === "set" ? body.value : undefined);
					return proposal;
				},
				close: unused("close a change"),
				merge: async () =>
					outcome.kind === "merged"
						? {
								kind: "merged" as const,
								...(outcome.commit === null
									? {}
									: { commit: outcome.commit ?? "deadbeefcafe" }),
								...(outcome.how ? { how: outcome.how } : {}),
							}
						: { kind: "enqueued" as const },
			},
		},
	});
}

/** The line for the person a merge is asked with, where a case says none of its own. */
const A_LINE = { person: "Panels cover what they're drawn over." };

/** What every merge here says is known wrong: nothing, in the one word for it. */
const NONE_WRONG = { wrong: "none" };

/**
 * Attach 438, then merge it, and report what is left attached. The
 * merge says `asked`, which is a line for the person and nothing
 * more unless a case gives its own: no merge goes through without one.
 */
async function attachThenMerge(
	outcome: Parameters<typeof backend>[0],
	asked: {
		person?: string;
		noticeKind?: string;
		undo?: string;
		handed?: boolean;
	} = A_LINE,
) {
	registerReviewProvider(backend(outcome));
	const stub = activate();
	const review = toolNamed(stub, "review");
	const offer = toolNamed(stub, "review_offer");

	await review.execute(
		"attach",
		{ action: "attach", change: "438" },
		undefined,
		undefined,
		HEADLESS,
	);
	const merged = await offer.execute(
		"merge",
		{ action: "merge", change: "438", ...NONE_WRONG, ...asked },
		undefined,
		undefined,
		HEADLESS,
	);
	const listed = await review.execute(
		"list",
		{},
		undefined,
		undefined,
		HEADLESS,
	);
	return {
		merged: JSON.stringify(merged),
		listed: JSON.stringify(listed),
		landed: stub.emitted
			.filter((one) => one.event === SESSION_LANDED)
			.map((one) => one.data),
	};
}

afterEach(() => {
	clearReviewProviders();
	clearTargetBindings();
	describedAs.length = 0;
});

describe("what merging does to the attachment", () => {
	it("lets the change go once it has landed", async () => {
		const { listed } = await attachThenMerge({ kind: "merged" });

		expect(listed).not.toContain("quay/wharf#438");
	});

	it("says so, rather than letting it be discovered", async () => {
		// A registry cleared in silence is the thing that makes the next
		// refusal unreadable.
		const { merged } = await attachThenMerge({ kind: "merged" });

		expect(merged).toContain("etached");
	});

	it("keeps a change the queue has only accepted", async () => {
		// It lands when the queue reaches it, and not at all if its checks
		// fail, so it is still the thing being watched.
		const { listed } = await attachThenMerge({ kind: "enqueued" });

		expect(listed).toContain("quay/wharf#438");
	});
});

describe("what merging says it landed", () => {
	// So the mesh keeps it in the session's presence, where an
	// orchestrator reads it rather than being told.
	it("names the change without its owner, and its title", async () => {
		const { landed } = await attachThenMerge({ kind: "merged" });

		expect(landed).toEqual([
			expect.objectContaining({
				ref: "wharf#438",
				what: "Make a Panel Cover What It Is Drawn Over",
			}),
		]);
	});

	it("carries the change's web page, since its ref drops the owner", async () => {
		const { landed } = await attachThenMerge({ kind: "merged" });

		expect(landed).toEqual([
			expect.objectContaining({ url: "https://example.invalid/438" }),
		]);
	});

	it("carries the commit it landed as, so the launcher can tell when it reaches the machine", async () => {
		const { landed } = await attachThenMerge({ kind: "merged" });

		expect(landed).toEqual([
			expect.objectContaining({ commit: "deadbeefcafe" }),
		]);
	});

	it("takes the commit from the change read back when the merge didn't say", async () => {
		const { landed } = await attachThenMerge({
			kind: "merged",
			commit: null,
			readBack: { state: "merged", mergeCommit: "c0ffee00" },
		});

		expect(landed).toEqual([expect.objectContaining({ commit: "c0ffee00" })]);
	});

	it("takes the merge's own commit over the one read back", async () => {
		const { landed } = await attachThenMerge({
			kind: "merged",
			commit: "a11ce000",
			readBack: { state: "merged", mergeCommit: "c0ffee00" },
		});

		expect(landed).toEqual([expect.objectContaining({ commit: "a11ce000" })]);
	});

	it("reads back past a merge that answered with a blank commit", async () => {
		const { landed } = await attachThenMerge({
			kind: "merged",
			commit: " ",
			readBack: { state: "merged", mergeCommit: "c0ffee00" },
		});

		expect(landed).toEqual([expect.objectContaining({ commit: "c0ffee00" })]);
	});

	it("names no commit when neither the merge nor the change read back says one", async () => {
		const { landed } = await attachThenMerge({ kind: "merged", commit: null });

		expect(landed[0]).not.toHaveProperty("commit");
	});

	it("says the areas its files are in, so the mesh can say what its quest works on", async () => {
		const file = (path: string) =>
			`diff --git a/${path} b/${path}\n--- a/${path}\n+++ b/${path}\n@@ -1 +1 @@\n-a\n+b\n`;
		const { landed } = await attachThenMerge({
			kind: "merged",
			diff: [
				file("extensions/review-integration/queued.ts"),
				file("tests/extensions/review-integration/queued.test.ts"),
			].join(""),
		});

		expect(landed).toEqual([
			expect.objectContaining({ areas: ["extensions/review-integration"] }),
		]);
	});

	it("says no areas when its diff can't be read, and still says it landed", async () => {
		const { landed } = await attachThenMerge({ kind: "merged" });

		expect(landed).toHaveLength(1);
		expect(landed[0]).not.toHaveProperty("areas");
	});

	// The council, 25 November: the engine's fallback for a diff its
	// backend refuses fetches into the checkout and diffs against a local
	// base that may be stale, taking in other people's commits.
	it("says it landed without areas, fetching nothing, when its backend refuses the diff", async () => {
		fetchedAsRef.length = 0;
		const { landed } = await attachThenMerge({
			kind: "merged",
			checkout: tmpdir(),
		});

		expect(landed).toHaveLength(1);
		expect(landed[0]).not.toHaveProperty("areas");
		expect(fetchedAsRef).toEqual([]);
	});

	it("says it landed without areas when its diff doesn't answer in time", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
		try {
			let done = false;
			diffHangs = false;
			const merging = attachThenMerge({
				kind: "merged",
				diff: "hangs",
			}).finally(() => {
				done = true;
			});
			// The bound's timer is set only once the merge's real file work
			// is done, so each step lets a real turn pass before moving the
			// clock, and the clock moves only once the diff is asked: what
			// the merge reads before then, as its checkout for the
			// repository's gate, is bounded by timers of its own. The test's
			// own timeout ends a merge that never answers.
			while (!done) {
				await new Promise((next) => setImmediate(next));
				if (diffHangs) await vi.advanceTimersByTimeAsync(CHANGED_PATHS_MS);
			}
			const { landed } = await merging;

			expect(landed).toHaveLength(1);
			expect(landed[0]).not.toHaveProperty("areas");
		} finally {
			vi.useRealTimers();
		}
	});

	it("names the branch it landed on, so a stacked parent's is told from trunk", async () => {
		const { landed } = await attachThenMerge({ kind: "merged" });

		expect(landed).toEqual([expect.objectContaining({ onto: "main" })]);
	});

	it("carries the person's line the merge was asked to", async () => {
		const { landed } = await attachThenMerge(
			{ kind: "merged" },
			{ person: "Panels now cover\nwhat they're drawn over." },
		);

		expect(landed).toEqual([
			expect.objectContaining({
				person: "Panels now cover what they're drawn over.",
			}),
		]);
	});

	// Joel, 15 December, of the page whose rule is that a session says
	// which of his kinds of notice each of its things is: "let's build
	// it and iterate as we go along". The landing carries what the
	// merge said, under `noticeKind`.
	it("carries the kind of notice the merge said its landing is", async () => {
		const { landed } = await attachThenMerge(
			{ kind: "merged" },
			{ person: "A new bar to try when you like.", noticeKind: "interest" },
		);

		expect(landed).toEqual([
			expect.objectContaining({ noticeKind: "interest" }),
		]);
	});

	it("says no kind for a merge that said none", async () => {
		const { landed } = await attachThenMerge({ kind: "merged" });

		expect(landed).toHaveLength(1);
		expect(landed[0]).not.toHaveProperty("noticeKind");
	});

	// The page's one unknown is whether sessions call too much of
	// their own news important, so the kind costs one sentence of what
	// changes for him, and without it nothing merges.
	it("refuses a landing said as important with no line for the person, and merges nothing", async () => {
		const { merged, landed, listed } = await attachThenMerge(
			{ kind: "merged" },
			{ noticeKind: "important" },
		);

		expect(merged).toContain(MERGE_NEEDS_PERSON);
		expect(landed).toEqual([]);
		expect(listed).toContain("quay/wharf#438");
	});

	// Joel, 8 December, to a session holding a merge for his word:
	// "stop blocking on me". Sessions now merge what they can undo
	// without asking, so whether he is told after can't rest on a
	// session remembering to: a merge that gives no line for him is
	// refused before anything merges, his own asks included.
	it.each([
		["none", {}],
		["a blank one", { person: "  \n" }],
	])(
		"refuses a merge that gives %s as its line for the person, and merges nothing",
		async (_name, asked) => {
			const { merged, landed, listed } = await attachThenMerge(
				{ kind: "merged" },
				asked,
			);

			expect(merged).toContain(MERGE_NEEDS_PERSON);
			expect(landed).toEqual([]);
			expect(listed).toContain("quay/wharf#438");
		},
	);

	// WCJQSG, the person's steward, 16 December: "he came back to
	// dozens of landing lines that open «Nothing to see or try» or
	// «Merged only»". Of 110 lines in the three days before, 88
	// opened so. The line is read in a list of what landed, so it
	// opens with what they see or do, and the refusal names the line
	// that passes.
	it.each([
		[
			"Merged",
			"Merged only, not on your laptop yet: once an update carries it, panels cover what they're drawn over.",
		],
		["Nothing", "Nothing to see or try: a test's name changed."],
		["landed", "landed: panels cover what they're drawn over."],
	])(
		"refuses a line that opens with %s, naming the line that passes, and merges nothing",
		async (word, person) => {
			const { merged, landed, listed } = await attachThenMerge(
				{ kind: "merged" },
				{ person },
			);

			expect(merged).toContain(lineOpensOnStatus(word));
			expect(lineOpensOnStatus(word)).toContain(LINE_THAT_PASSES);
			expect(landed).toEqual([]);
			expect(listed).toContain("quay/wharf#438");
		},
	);

	it("names the line that passes where a merge gives none", () => {
		expect(MERGE_NEEDS_PERSON).toContain(LINE_THAT_PASSES);
	});

	// A line that only says there is nothing to read is one more to
	// read, so a change that alters nothing they meet says one word,
	// and its landing is kept with no line for them.
	it("keeps no line for a merge that says the one word nothing, and says so", async () => {
		const { merged, landed, listed } = await attachThenMerge(
			{ kind: "merged" },
			{ person: "nothing" },
		);

		expect(landed).toHaveLength(1);
		expect(landed[0]).not.toHaveProperty("person");
		expect(listed).not.toContain("quay/wharf#438");
		expect(merged).toContain(
			"No line is kept for the person, since the change alters nothing they meet.",
		);
		expect(merged).not.toContain("Whether their machine runs it yet");
	});

	// A session can't know what the person's machines are built from,
	// so 20 lines in those three days guessed "not on your laptop
	// yet". The merge works it out and says it, and says what it can't
	// know as not known.
	it("says beside a line it kept whether their machine runs it yet", async () => {
		const { merged } = await attachThenMerge({ kind: "merged" });

		expect(merged).toContain(
			"Whether their machine runs it yet, to tell them beside anything they could type or press: not known here, since quay/wharf is on a host that is never asked what their machines hold of it.",
		);
	});

	// The commit to revert doesn't exist until the merge is made, so
	// no session can be asked for it: the merge works it out, keeps it
	// with the landing and answers it for the closing reply to tell.
	it.each([
		["a merge commit", "merge", "git revert -m 1 deadbeefcafe"],
		["a squash", "squash", "git revert deadbeefcafe"],
		[
			"a rebase",
			"rebase",
			"revert the commits it brought onto main, the last of them deadbeefcafe",
		],
		[
			"a way its host doesn't tell",
			undefined,
			"revert deadbeefcafe on main, with -m 1 where it is a merge commit",
		],
	] as const)(
		"says what undoes a change landed as %s, with the landing and in its answer",
		async (_name, how, undo) => {
			const { merged, landed } = await attachThenMerge({
				kind: "merged",
				...(how ? { how } : {}),
			});

			expect(landed).toEqual([expect.objectContaining({ undo })]);
			expect(merged).toContain(
				`What undoes it, to tell the person with what changed: ${undo}.`,
			);
		},
	);

	it("keeps the session's own words of what undoes it, where a revert is not the whole of it", async () => {
		const { landed } = await attachThenMerge(
			{ kind: "merged", how: "merge" },
			{
				person: "Panels cover what they're drawn over.",
				undo: "run the migration back,\nthen git revert -m 1 the merge",
			},
		);

		expect(landed).toEqual([
			expect.objectContaining({
				undo: "run the migration back, then git revert -m 1 the merge",
			}),
		]);
	});

	it("says what undoes it is the reply's to tell, where its host named no commit", async () => {
		const { merged, landed } = await attachThenMerge({
			kind: "merged",
			commit: null,
		});

		expect(landed).toHaveLength(1);
		expect(landed[0]).not.toHaveProperty("undo");
		expect(merged).toContain(
			"What undoes it couldn't be worked out, since its host named no commit: work it out from the landed commit and say it in the reply that ends the run.",
		);
	});

	it("lets a landing said as important through with its line", async () => {
		const { landed } = await attachThenMerge(
			{ kind: "merged" },
			{
				person: "Replies that only end on a question no longer ring.",
				noticeKind: "important",
			},
		);

		expect(landed).toEqual([
			expect.objectContaining({
				person: "Replies that only end on a question no longer ring.",
				noticeKind: "important",
			}),
		]);
	});

	it("lands nothing the queue has only accepted, and watches it until it merges", async () => {
		const root = mkdtempSync(join(tmpdir(), "enqueued-"));
		vi.stubEnv("XDG_STATE_HOME", root);
		try {
			const { merged, landed } = await attachThenMerge(
				{ kind: "enqueued" },
				{ person: "nothing", undo: "put the setting back" },
			);

			expect(landed).toEqual([]);
			expect(queuedHere()).toEqual([
				expect.objectContaining({
					change: expect.objectContaining({ label: "quay/wharf#438" }),
					person: "nothing",
					undo: "put the setting back",
				}),
			]);
			// The telling comes when the queue lands it, not when it is asked.
			expect(merged).toContain(
				"The person is told when it lands, with your line and what undoes it.",
			);
		} finally {
			vi.unstubAllEnvs();
			rmSync(root, { recursive: true, force: true });
		}
	});
});

// A keeper's loop merges a head the second its gate passes, so its
// writer's own merge never runs: without this its line was never
// given, and the person read the landing as one that told them nothing.
describe("a merge handed to whoever merges the change", () => {
	const LINE = "Panels now cover what they're drawn over.";

	/**
	 * Hand 438 over with `asked`, the session's state kept under a
	 * folder of its own; then merge it too where `thenMerged` says so.
	 */
	async function handedOver(
		asked: Parameters<typeof attachThenMerge>[1],
		{ readBack = {} as Partial<Change>, thenMerged = false } = {},
	) {
		const root = mkdtempSync(join(tmpdir(), "handed-"));
		vi.stubEnv("XDG_STATE_HOME", root);
		try {
			const said = await attachThenMerge(
				{ kind: "merged", readBack },
				{ ...asked, handed: true },
			);
			const noted = queuedHere();
			if (thenMerged) await attachThenMerge({ kind: "merged" }, asked);
			return { ...said, noted, queued: queuedHere() };
		} finally {
			vi.unstubAllEnvs();
			rmSync(root, { recursive: true, force: true });
		}
	}

	it("merges nothing and lets nothing go, and says the person is told when it lands", async () => {
		const { merged, landed, listed } = await handedOver({ person: LINE });

		expect(landed, "no landing is said").toEqual([]);
		expect(listed, "still the change in play").toContain("quay/wharf#438");
		expect(merged).toContain(
			"quay/wharf#438 handed to whoever merges it, with your line under its description. Nothing was merged. The person is told when it lands, with your line and what undoes it.",
		);
		expect(merged).toContain(
			'"details":{"ok":true,"merged":false,"handed":true}',
		);
	});

	it("writes the line, its kind and the undoing under the description", async () => {
		await handedOver({
			person: LINE,
			noticeKind: "interest",
			undo: "put the setting back",
		});

		expect(describedAs).toEqual([
			`### 🌐 Situation\n\nIt did not.\n\n> Landing line: ${LINE}\n>\n> Landing kind: interest\n>\n> Landing undo: put the setting back\n`,
		]);
	});

	it("keeps the line with the session, as a queued change's is kept", async () => {
		const { queued } = await handedOver({ person: LINE, undo: "put it back" });

		expect(queued).toEqual([
			expect.objectContaining({
				change: expect.objectContaining({ label: "quay/wharf#438" }),
				person: LINE,
				undo: "put it back",
			}),
		]);
	});

	it("is refused without a line for the person, as a merge is", async () => {
		const { merged, queued } = await handedOver({});

		expect(merged).toContain(MERGE_NEEDS_PERSON);
		expect(describedAs, "the description is as it was").toEqual([]);
		expect(queued, "nothing is kept").toEqual([]);
	});

	// A note of a change already merged would say its landing a second
	// time, after the net under a merge nobody said had said it.
	it.each(["merged", "closed"] as const)(
		"is refused of a change already %s, keeping nothing",
		async (state) => {
			const { merged, queued } = await handedOver(
				{ person: LINE },
				{ readBack: { state } },
			);

			expect(merged).toContain(
				`quay/wharf#438 is ${state} already, so there is nobody left to hand its line to. Nothing was kept.`,
			);
			expect(describedAs, "the description is as it was").toEqual([]);
			expect(queued).toEqual([]);
		},
	);

	it("is forgotten once its writer merges the change itself, which says the landing", async () => {
		const { noted, queued } = await handedOver(
			{ person: LINE },
			{ thenMerged: true },
		);

		expect(noted, "noted while another was to merge it").toHaveLength(1);
		expect(queued, "no note left to say it again").toEqual([]);
	});
});

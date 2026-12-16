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

import { execFile, execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runCommandsWith } from "../../../../extensions/review-integration/commands.ts";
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
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import { signedInAs, stubProvider } from "../../../support/stub-provider.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

// Each case runs some twenty real git commands, more than the default
// five seconds allow on a busy machine.
vi.setConfig({ testTimeout: 20_000 });

const BRANCH = "lane/tidy-the-shelf";
const URL = "https://forge.example/acme/tern/pull/7";
const KEY = "plain-forge:acme/tern";

const QUEUES: AuthoringCapabilities = {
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
	refusesWhileEnqueued: true,
	endsMergedBranch: true,
};

const unused = (method: string) => async (): Promise<never> => {
	throw new Error(`this test never asks a provider to ${method}`);
};

let root: string;
let origin: string;
let checkout: string;
let head: string;

const git = (...args: string[]): string =>
	execFileSync("git", args, { encoding: "utf8" }).trim();

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "queued-ends-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	rememberSession("01a1b240-2928-74b2-80e2-553612fecd1a");
	// Named as a host names a repository, which is how the checkout's
	// origin is told to be the change's own.
	mkdirSync(join(root, "acme"));
	origin = join(root, "acme", "tern");
	checkout = join(root, "checkout");
	execFileSync("git", ["init", "-q", "--bare", origin]);
	const stamp = "committer Test <test@example.com> 1700000000 +0000";
	execFileSync("git", ["--git-dir", origin, "fast-import", "--quiet"], {
		input: [
			"commit refs/heads/main",
			stamp,
			"data 5",
			"main",
			"",
			`commit refs/heads/${BRANCH}`,
			stamp,
			"data 5",
			"tidy",
			"from refs/heads/main",
			"",
		].join("\n"),
	});
	git("--git-dir", origin, "symbolic-ref", "HEAD", "refs/heads/main");
	git("clone", "-q", origin, checkout);
	git("-C", checkout, "branch", "-q", BRANCH, `origin/${BRANCH}`);
	head = git("-C", checkout, "rev-parse", BRANCH);
	keepProposed(ownChangesBeside(stateDir("looks")), "0193-session", [URL]);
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
	const proposal = (): Change => ({
		ref: {
			provider: "plain-forge",
			repo: { key: KEY },
			id: "7",
			label: "acme/tern#7",
		},
		title: "Tidy the Shelf",
		body: "It was untidy.\n",
		state,
		draft: false,
		author: { id: "somebody" },
		base: "main",
		head: BRANCH,
		headCommit: head,
		url: URL,
	});
	registerReviewProvider(
		stubProvider({
			id: "plain-forge",
			priority: 50,
			claimRepo: () => ({ key: KEY }),
			claimReference: (input) => ({
				provider: "plain-forge",
				repo: { key: KEY },
				id: input,
				label: `acme/tern#${input}`,
			}),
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

/** Real commands, in place of the stub's empty answers. */
const REAL = {
	exec: async (command: string, args: string[] = []) => {
		try {
			const { stdout, stderr } = await promisify(execFile)(command, args);
			return { code: 0, stdout, stderr, killed: false };
		} catch (error) {
			const e = error as { code?: number; stdout?: string; stderr?: string };
			return {
				code: typeof e.code === "number" ? e.code : 1,
				stdout: e.stdout ?? "",
				stderr: e.stderr ?? "",
				killed: false,
			};
		}
	},
};

/**
 * Ask the merge through the tool, from the checkout, with real git,
 * then run `after` and what a look does for each change it finds
 * landed. What the session was told of a landed change's branch.
 */
async function queuedThen(after: () => void): Promise<unknown[]> {
	const stub = activate();
	runCommandsWith(REAL as never);
	try {
		await toolNamed(stub, "review_offer").execute(
			"1",
			{
				action: "merge",
				person: "The bar keeps its branch.",
				change: "7",
				expectedHead: head,
				repo: checkout,
			},
			undefined,
			undefined,
			HEADLESS,
		);
		after();
		const ends = endsLandedBranch(stub.pi as never);
		for (const one of queuedHere()) await ends(one);
		return stub.sent
			.filter((message) => message.customType === LANDED_BRANCH)
			.map((message) => message.content);
	} finally {
		runCommandsWith(undefined);
	}
}

/** Whether `ref` stands in the repository at `at`. */
function stands(at: string, ref: string): boolean {
	try {
		git("-C", at, "rev-parse", "--verify", "--quiet", ref);
		return true;
	} catch {
		// Git exits non-zero for a ref that is not there.
		return false;
	}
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

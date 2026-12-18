/**
 * What the cases of a merge share: one open change of the session's
 * own person, and a backend that does nothing but fetch it and merge
 * it, ending each merge as the case says.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import type {
	Change,
	CommitStatus,
	ReviewProvider,
} from "../../../lib/core/review/index.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
import {
	MERGES_ONLY,
	signedInAs,
	stubProvider,
	unused,
} from "../../support/stub-provider.ts";
import { activate, HEADLESS, toolNamed } from "./review-extension.ts";

/** The repo the change is of, as its backend keys it. */
const KEY = "delta:quay/world";

/**
 * What a merge asks with where its test is of something else: no
 * merge goes through without a line for its person and what is known
 * wrong with what it lands.
 */
export const A_MERGE = {
	action: "merge",
	person: "The bar keeps its branch.",
	wrong: "none",
} as const;

/** How a stubbed merge ends: merged, taken by a queue, or refused in the host's words. */
export type MergeEnding = "merged" | "enqueued" | { readonly refused: string };

/**
 * How each merge a backend is asked for ends: the one way for all of
 * them, or what says how the first, the second and so on end, by
 * their number from 1.
 */
export type MergeEndings = MergeEnding | ((asked: number) => MergeEnding);

/** quay/world#438, open and ready, standing at `headCommit` and bound for main. */
export function panelChange(headCommit: string, body = ""): Change {
	return {
		ref: {
			provider: "delta",
			repo: { key: KEY },
			id: "438",
			label: "quay/world#438",
		},
		title: "Make a Panel Cover What It Is Drawn Over",
		body,
		state: "open",
		draft: false,
		author: { id: "Jitsusama" },
		base: "main",
		head: "jitsusama/validate-pr-arc",
		headCommit,
		url: "https://example.invalid/438",
	};
}

/**
 * A backend of quay/world whose every change reads as `change` and
 * whose merges end as `endings` says. `merges` keeps what each merge
 * that went through was asked with, its trailer left out, and `edits`
 * what each edit of the change was asked with. Given `statuses`, it
 * answers for a commit's statuses as that says; given none, it is a
 * host that reads no commit's statuses.
 */
export function mergingBackend(
	change: Change,
	endings: MergeEndings,
	statuses?: (commit: string) => Promise<CommitStatus[]>,
): { provider: ReviewProvider; merges: unknown[]; edits: unknown[] } {
	const merges: unknown[] = [];
	const edits: unknown[] = [];
	let asked = 0;
	const provider = stubProvider({
		id: "delta",
		priority: 50,
		claimRepo: () => ({ key: KEY }),
		claimReference: (input) => ({
			provider: "delta",
			repo: { key: KEY },
			id: input,
			label: `quay/world#${input}`,
		}),
		capabilities: { authoring: MERGES_ONLY },
		facets: {
			conversation: signedInAs("Jitsusama"),
			changes: {
				fetch: async () => change,
				diff: unused("diff a change"),
				...(statuses === undefined
					? {}
					: {
							statuses: (_ref: unknown, commit: string) => statuses(commit),
						}),
			},
			authoring: {
				propose: unused("propose a change"),
				edit: async (_change: unknown, edit: unknown) => {
					edits.push(edit);
					return change;
				},
				close: unused("close a change"),
				merge: async (
					_change: unknown,
					{ trailer: _trailer, ...request }: { trailer?: string },
				) => {
					asked++;
					const ending =
						typeof endings === "function" ? endings(asked) : endings;
					if (typeof ending === "object") throw new Error(ending.refused);
					merges.push(request);
					return ending === "merged"
						? { kind: "merged" as const, commit: "deadbeefcafe" }
						: { kind: "enqueued" as const };
				},
			},
		},
	});
	return { provider, merges, edits };
}

/**
 * Keep `review` as the review section of this machine's package
 * config. The suite that keeps one removes the file after each case.
 */
export function reviewIs(review: unknown): void {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ version: 1, sections: { review } }),
	);
}

/**
 * Merge 438 from `checkout` with nobody watching, answering what the
 * tool said, or what it threw where the host's merge failed, and the
 * details beside it.
 */
export async function mergeAsked(
	checkout: string,
): Promise<{ text: string; details: unknown }> {
	const stub = activate();
	try {
		const answer = (await toolNamed(stub, "review_offer").execute(
			"1",
			{ ...A_MERGE, change: "438", repo: checkout },
			undefined,
			undefined,
			HEADLESS,
		)) as { content: { text: string }[]; details?: unknown };
		return {
			text: answer.content.map((part) => part.text).join(""),
			details: answer.details,
		};
	} catch (error) {
		return {
			text: error instanceof Error ? error.message : String(error),
			details: undefined,
		};
	}
}
